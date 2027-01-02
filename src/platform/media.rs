//! Prefer playing Windows media sessions, then active render audio, then paused media.
//!
//! Media controls are optional and only connect while Control Center is open.

use crate::core::audio_identity::Window;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
};

use windows::core::{Interface, Result, HSTRING};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as WindowsSession,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Foundation::E_INVALIDARG;
use windows_future::IAsyncOperation;

use super::icons::{decode_square, IconImage};
use super::worker::{Board, Outbox, Requests, Signal, Wake, Worker};
use crate::core::events::WindowId;

mod audio;

#[derive(Debug, Clone, PartialEq)]
pub enum MediaTarget {
    Session(String),
    Audio {
        window: Option<(WindowId, u32)>,
        key: String,
    },
}

impl MediaTarget {
    pub fn window(&self, items: &[crate::core::dock_state::DockItem]) -> Option<WindowId> {
        let windows = super::audio_mixer::snapshot(items);
        let candidate = match self {
            Self::Audio {
                window: Some((hwnd, pid)),
                key,
            } => windows
                .iter()
                .find(|w| w.hwnd == *hwnd && w.pid == *pid && w.icon.key == *key),
            Self::Audio { window: None, .. } => None,
            Self::Session(id) => windows
                .iter()
                .filter(|w| matches_source(id, w))
                .max_by_key(|w| {
                    w.icon
                        .aumid
                        .as_ref()
                        .is_some_and(|a| a.eq_ignore_ascii_case(id))
                }),
        }?;
        (candidate.pid != 0
            && super::window_process_id(super::hwnd(candidate.hwnd)) == candidate.pid)
            .then_some(candidate.hwnd)
    }
}

fn matches_source(id: &str, w: &Window) -> bool {
    if id.is_empty() {
        return false;
    }
    let name = app_name(id);
    w.icon
        .aumid
        .as_ref()
        .is_some_and(|a| a.eq_ignore_ascii_case(id))
        || w.icon.key.eq_ignore_ascii_case(id)
        || w.name.eq_ignore_ascii_case(&name)
        || (!w.guest && app_name(&w.exe).eq_ignore_ascii_case(&name))
}

/// Send a single tagged media key. Windows decides which player receives it.
fn media_key(command: MediaCommand) -> VIRTUAL_KEY {
    match command {
        MediaCommand::Previous => VK_MEDIA_PREV_TRACK,
        MediaCommand::PlayPause => VK_MEDIA_PLAY_PAUSE,
        MediaCommand::Next => VK_MEDIA_NEXT_TRACK,
    }
}

fn parse_title(raw: &str, app: &str) -> (String, String) {
    let split = |v: &str| {
        [" - ", " — ", " – ", " | "]
            .into_iter()
            .filter_map(|sep| v.find(sep).map(|i| (i, sep.len())))
            .min()
    };
    let mut title = raw.trim();
    while let Some((i, n)) = split(title) {
        if title[..i].trim().eq_ignore_ascii_case(app) {
            title = title[i + n..].trim();
            continue;
        }
        if let Some(end) = title.get(..title.len().saturating_sub(app.len())) {
            if title[end.len()..].eq_ignore_ascii_case(app) {
                if let Some(prefix) = [" - ", " — ", " – ", " | "]
                    .iter()
                    .find_map(|sep| end.strip_suffix(sep))
                {
                    title = prefix.trim();
                    continue;
                }
            }
        }
        break;
    }
    if title.is_empty() || title.eq_ignore_ascii_case(app) {
        return (app.into(), "Playing audio".into());
    }
    let cut = split(title)
        .or_else(|| (title.matches(',').count() == 1).then(|| (title.find(',').unwrap(), 1)));
    if let Some((i, n)) = cut {
        let (left, right) = (title[..i].trim(), title[i + n..].trim());
        if !left.is_empty() && !right.is_empty() && !left.eq_ignore_ascii_case(app) {
            return (left.into(), right.into());
        }
    }
    (title.into(), app.into())
}

/// Compare readable sessions in descending order. Stable ties retain manager order.
fn rank(current: bool, playing: bool, title: bool) -> (bool, bool, bool) {
    (playing, current, title)
}
fn audio_score(peak: f32, visible: bool, paused: bool) -> Option<(bool, bool, u32)> {
    let loud = peak > 0.;
    (loud || visible && !paused).then_some((loud, visible, peak.max(0.).to_bits()))
}

const TIMEOUT: Duration = Duration::from_secs(2);
/// A new track causes several events in a row.
const SETTLE: Duration = Duration::from_millis(20);
/// Side of the artwork: 48 DIPs on a display with 200 %.
const ARTWORK_PX: u32 = 96;
const ARTWORK_RADIUS: f32 = 20.0;
const MAX_ARTWORK_BYTES: u64 = 16 << 20;

/// A small square picture. Two are equal if they were made from the same file.
#[derive(Debug, Clone)]
pub struct Artwork {
    pub hash: u64,
    pub image: Arc<IconImage>,
}

impl PartialEq for Artwork {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub target: Option<MediaTarget>,
    pub title: String,
    /// The artist, or the app if there is none.
    pub subtitle: String,
    pub is_playing: bool,
    pub artwork: Option<Artwork>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Media {
    /// Windows has not answered yet.
    #[default]
    Unknown,
    Nothing,
    Track(Track),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaCommand {
    Previous,
    PlayPause,
    Next,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Message {
    Wake,
    Windows(Arc<[Window]>),
    Audio(super::audio_events::AudioEvent),
    Rest,
    /// Another app plays now.
    SessionChanged,
    /// The app plays something else, or was paused.
    TrackChanged,
    Command(MediaCommand),
}

/// The thread behind the media card. It ends when this is dropped.
pub struct MediaWatch {
    worker: Worker<Message>,
    board: Arc<Board<Media>>,
}

impl MediaWatch {
    /// `window` receives `WM_SYSTEM_CHANGED` when there is something to `read`.
    pub fn start(window: Option<WindowId>) -> Self {
        let board = Arc::new(Board::new(Media::Unknown, window));
        let copy = board.clone();
        Self {
            worker: Worker::start("media", move |requests| serve(&requests, &copy)),
            board,
        }
    }

    /// Refresh the set of eligible window owners without querying the UI thread.
    pub fn update(&self, items: &[crate::core::dock_state::DockItem]) {
        self.worker
            .send(Message::Windows(super::audio_mixer::snapshot(items)));
    }

    /// Follows the media until `rest`.
    pub fn wake(&self) {
        self.worker.send(Message::Wake);
    }

    /// Lets go of everything from Windows.
    pub fn rest(&self) {
        self.worker.send(Message::Rest);
    }

    pub fn send(&self, command: MediaCommand) {
        self.worker.send(Message::Command(command));
    }

    pub fn read(&self) -> Media {
        self.board.read()
    }
}

fn serve(requests: &Requests<Message>, board: &Board<Media>) {
    let mut player: Option<Player> = None;
    let mut windows: Arc<[Window]> = Arc::default();
    loop {
        let deadline = player
            .as_ref()
            .filter(|p| p.fallback)
            .map(|_| Instant::now() + Duration::from_millis(750));
        let batch = match requests.batch_until(deadline) {
            Wake::End => break,
            Wake::Request(b) => b,
            Wake::Overdue => vec![],
        };
        let mut refresh = false;
        let mut audio_changed = false;
        for message in batch {
            match message {
                Message::Rest => {
                    player = None;
                    windows = Arc::default();
                    board.write(|v| *v = Media::Unknown);
                }
                Message::Wake if player.is_none() => {
                    player = Some(Player::connect(requests));
                    refresh = true;
                }
                Message::Windows(w) => windows = w,
                Message::SessionChanged => {
                    if let Some(p) = &mut player {
                        p.follow(requests.outbox());
                        refresh = true;
                    }
                }
                Message::TrackChanged => refresh = true,
                Message::Audio(event) => {
                    audio_changed |= event != super::audio_events::AudioEvent::Volumes;
                }
                Message::Command(cmd) => {
                    if let Some(p) = &player {
                        let _ = p.command(cmd, &requests.signal);
                        refresh = true;
                    }
                }
                _ => {}
            }
        }
        if let Some(p) = &mut player {
            if audio_changed {
                if let Some(watch) = &mut p.audio {
                    watch.refresh(requests.outbox());
                } else {
                    p.audio = audio::Watch::new(requests.outbox()).ok();
                }
            }
            if refresh {
                requests.signal.sleep(SETTLE);
                p.select(&requests.signal);
            }
            let mut track = p.best.clone();
            p.fallback = false;
            if !track.as_ref().is_some_and(|t| t.is_playing) {
                if let Some(t) = p
                    .audio
                    .as_mut()
                    .and_then(|a| a.active(&windows, &p.sources))
                {
                    track = Some(t);
                    p.fallback = true;
                }
            }
            board.write(|v| *v = track.map_or(Media::Nothing, Media::Track));
        }
    }
}

/// One session and its event subscriptions.
struct Session {
    session: WindowsSession,
    track_watch: Option<i64>,
    playback_watch: Option<i64>,
}

impl Session {
    fn new(session: WindowsSession, outbox: Outbox<Message>) -> Self {
        let copy = outbox.clone();
        let on_track = TypedEventHandler::new(move |_, _| {
            copy.send(Message::TrackChanged);
            Ok(())
        });
        let on_playback = TypedEventHandler::new(move |_, _| {
            outbox.send(Message::TrackChanged);
            Ok(())
        });
        Self {
            track_watch: session.MediaPropertiesChanged(&on_track).ok(),
            playback_watch: session.PlaybackInfoChanged(&on_playback).ok(),
            session,
        }
    }

    fn track(&self, signal: &Arc<Signal>, known: Option<&Artwork>) -> Result<(Track, bool)> {
        let text = |text: Result<HSTRING>| {
            let text = text.map(|text| text.to_string()).unwrap_or_default();
            text.trim().to_owned()
        };
        let properties = signal.wait(&self.session.TryGetMediaPropertiesAsync()?, TIMEOUT)?;
        let (mut title, mut subtitle) = (text(properties.Title()), text(properties.Artist()));
        let valid = !title.is_empty();
        if title.is_empty() || subtitle.is_empty() {
            let app = app_name(&text(self.session.SourceAppUserModelId()));
            let empty = if title.is_empty() {
                &mut title
            } else {
                &mut subtitle
            };
            *empty = app;
        }
        let picture = properties
            .Thumbnail()
            .and_then(|picture| read_picture(&picture, signal));
        let artwork = picture.ok().and_then(|picture| {
            let hash = fnv1a(&picture);
            if let Some(known) = known.filter(|known| known.hash == hash) {
                return Some(known.clone());
            }
            let mut image = decode_square(&picture, |_| ARTWORK_PX)
                .map_err(|error| tracing::debug!(%error, "cannot decode the artwork"))
                .ok()?;
            round_corners(&mut image, ARTWORK_RADIUS);
            Some(Artwork {
                hash,
                image: Arc::new(image),
            })
        });
        let status = self.session.GetPlaybackInfo()?.PlaybackStatus()?;
        Ok((
            Track {
                target: Some(MediaTarget::Session(text(
                    self.session.SourceAppUserModelId(),
                ))),
                title,
                subtitle,
                is_playing: status == PlaybackStatus::Playing,
                artwork,
            },
            valid,
        ))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(watch) = self.track_watch {
            let _ = self.session.RemoveMediaPropertiesChanged(watch);
        }
        if let Some(watch) = self.playback_watch {
            let _ = self.session.RemovePlaybackInfoChanged(watch);
        }
    }
}

struct Player {
    manager: Option<Manager>,
    watch: Option<i64>,
    list_watch: Option<i64>,
    sessions: Vec<(Session, bool)>,
    sources: Vec<String>,
    selected: Option<usize>,
    best: Option<Track>,
    fallback: bool,
    audio: Option<audio::Watch>,
}
impl Player {
    fn connect(requests: &Requests<Message>) -> Self {
        let manager = Manager::RequestAsync()
            .and_then(|op| requests.signal.wait(&op, TIMEOUT))
            .ok();
        let out = requests.outbox();
        let watch = manager.as_ref().and_then(|m| {
            m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
                out.send(Message::SessionChanged);
                Ok(())
            }))
            .ok()
        });
        let out = requests.outbox();
        let list_watch = manager.as_ref().and_then(|m| {
            m.SessionsChanged(&TypedEventHandler::new(move |_, _| {
                out.send(Message::SessionChanged);
                Ok(())
            }))
            .ok()
        });
        let mut p = Self {
            manager,
            watch,
            list_watch,
            sessions: vec![],
            sources: vec![],
            selected: None,
            best: None,
            fallback: false,
            audio: audio::Watch::new(requests.outbox()).ok(),
        };
        p.follow(requests.outbox());
        p
    }
    fn follow(&mut self, out: Outbox<Message>) {
        let Some(m) = &self.manager else {
            return;
        };
        self.sessions.clear();
        self.selected = None;
        if let Ok(s) = m.GetCurrentSession() {
            self.sessions.push((Session::new(s, out.clone()), true));
        }
        if let Ok(list) = m.GetSessions() {
            for i in 0..list.Size().unwrap_or(0) {
                if let Ok(s) = list.GetAt(i) {
                    if !self.sessions.iter().any(|(v, _)| v.session == s) {
                        self.sessions.push((Session::new(s, out.clone()), false));
                    }
                }
            }
        }
    }
    fn select(&mut self, signal: &Arc<Signal>) {
        let old = self.best.take();
        self.selected = None;
        self.sources = self
            .sessions
            .iter()
            .filter_map(|(s, _)| s.session.SourceAppUserModelId().ok().map(|v| v.to_string()))
            .collect();
        let mut highest = None;
        for playing in [true, false] {
            for (i, (s, current)) in self.sessions.iter().enumerate() {
                if signal.is_stopped() {
                    return;
                }
                if s.session
                    .GetPlaybackInfo()
                    .and_then(|info| info.PlaybackStatus())
                    .is_ok_and(|v| v == PlaybackStatus::Playing)
                    != playing
                {
                    continue;
                }
                let Ok((track, valid)) =
                    s.track(signal, old.as_ref().and_then(|t| t.artwork.as_ref()))
                else {
                    continue;
                };
                let score = rank(*current, track.is_playing, valid);
                if Some(score) > highest {
                    highest = Some(score);
                    self.selected = Some(i);
                    self.best = Some(track);
                }
                if *current || valid {
                    return;
                }
            }
            if highest.is_some() {
                return;
            }
        }
    }
    fn command(&self, command: MediaCommand, signal: &Arc<Signal>) -> Result<()> {
        if self.fallback {
            super::system_controls::press(&[media_key(command)]);
            return Ok(());
        }
        let Some((Session { session, .. }, _)) = self.selected.and_then(|i| self.sessions.get(i))
        else {
            return Ok(());
        };
        let done = match command {
            MediaCommand::Previous => session.TrySkipPreviousAsync()?,
            MediaCommand::PlayPause => session.TryTogglePlayPauseAsync()?,
            MediaCommand::Next => session.TrySkipNextAsync()?,
        };
        signal.wait(&done, TIMEOUT).map(|_| ())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let Some(m) = &self.manager else {
            return;
        };
        if let Some(token) = self.list_watch {
            let _ = m.RemoveSessionsChanged(token);
        }
        if let Some(watch) = self.watch {
            let _ = m.RemoveCurrentSessionChanged(watch);
        }
    }
}

/// The name of an app for people, from its application ID or its file.
///
/// `Brave.UserData.Profile8` becomes `Brave`.
fn app_name(id: &str) -> String {
    // "Publisher.Product_hash!App" is an app from a package.
    let packaged = id.split_once('!');
    let name = match packaged {
        Some((family, app)) if app.is_empty() || app.eq_ignore_ascii_case("app") => {
            family.split('_').next().unwrap_or_default()
        }
        Some((_, app)) => app,
        None => id,
    };
    let name = name.rsplit(['\\', '/']).next().unwrap_or_default();
    let before = |end: &str| {
        let position = name.to_ascii_lowercase().find(end);
        position.unwrap_or(name.len())
    };
    // Browsers append the folder of the profile.
    let name = &name[..before(".userdata").min(before(".exe"))];
    let name = match packaged {
        Some(_) => name.rsplit('.').next().unwrap_or_default(),
        None => name,
    };
    match name.to_ascii_lowercase().as_str() {
        "msedge" => "Edge".to_owned(),
        "zunemusic" => "Media Player".to_owned(),
        "vlc" => "VLC".to_owned(),
        "308046b0af4a39cb" => "Firefox".to_owned(),
        _ => {
            let mut letters = name.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            first.chain(letters).collect()
        }
    }
}

/// The 64-bit FNV-1a hash.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn read_picture(picture: &IRandomAccessStreamReference, signal: &Arc<Signal>) -> Result<Vec<u8>> {
    let stream = signal.wait(&picture.OpenReadAsync()?, TIMEOUT)?;
    let size = stream.Size()?;
    if size == 0 || size > MAX_ARTWORK_BYTES {
        return Err(E_INVALIDARG.into());
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let load: IAsyncOperation<u32> = reader.LoadAsync(size as u32)?.cast()?;
    let mut bytes = vec![0; signal.wait(&load, TIMEOUT)? as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}

/// Fades the corners out along a circle, with premultiplied alpha.
fn round_corners(image: &mut IconImage, radius: f32) {
    let (width, height) = (image.width as f32, image.height as f32);
    for (index, pixel) in image.bgra.chunks_exact_mut(4).enumerate() {
        let index = index as u32;
        let x = (index % image.width) as f32 + 0.5;
        let y = (index / image.width) as f32 + 0.5;
        // How far the pixel is inside the corner square, from the circle's center.
        let dx = (radius - x.min(width - x)).max(0.0);
        let dy = (radius - y.min(height - y)).max(0.0);
        let coverage = (radius + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0);
        if coverage < 1.0 {
            for channel in pixel {
                *channel = (f32::from(*channel) * coverage).round() as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::{live_test_lock, OleGuard};
    use std::time::{Duration, Instant};

    #[test]
    fn app_names_carry_no_technical_parts() {
        for (id, name) in [
            ("Brave.UserData.Profile8", "Brave"),
            ("Brave", "Brave"),
            ("Chrome.UserData.Default", "Chrome"),
            ("MSEdge.UserData.Profile1", "Edge"),
            ("MSEdge", "Edge"),
            ("chrome.exe", "Chrome"),
            ("Player.exe", "Player"),
            ("C:\\Program Files\\VideoLAN\\VLC\\vlc.exe", "VLC"),
            ("Example.Player_abc!Player", "Player"),
            (
                "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic",
                "Media Player",
            ),
            ("Contoso.TinyPlayer_8wekyb3d8bbwe!App", "TinyPlayer"),
            ("308046B0AF4A39CB", "Firefox"),
            ("firefox.exe", "Firefox"),
            ("", ""),
            ("!", ""),
        ] {
            assert_eq!(app_name(id), name, "{id}");
        }
        for id in [
            "Brave.UserData.Profile8",
            "x.UserData.y.exe",
            "a.EXE",
            "b_1234567890123!App",
        ] {
            let name = app_name(id);
            let lower = name.to_lowercase();
            assert!(!lower.contains("userdata") && !lower.contains("profile"));
            assert!(!lower.ends_with(".exe") && !name.contains(['!', '_', '\\']));
        }
    }

    #[test]
    fn hashes_follow_the_fnv_1a_reference() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
        assert_ne!(fnv1a(&[1, 2]), fnv1a(&[2, 1]));
    }

    /// A 24-bit bitmap file of one color, except for its outer columns.
    fn bitmap(width: i32, height: i32) -> Vec<u8> {
        let stride = ((width * 3 + 3) / 4 * 4) as usize;
        let size = stride * height as usize;
        let mut file = b"BM".to_vec();
        for value in [54 + size as u32, 0, 54, 40, width as u32, height as u32] {
            file.extend(value.to_le_bytes());
        }
        file.extend([1, 0, 24, 0]);
        file.extend([0; 24]);
        for _ in 0..height {
            let row = (0..width).flat_map(|x| {
                let is_outside = x < (width - height) / 2 || x >= (width + height) / 2;
                [if is_outside { 0 } else { 200 }, 100, 50]
            });
            let row: Vec<u8> = row.collect();
            file.extend(&row);
            file.extend(vec![0; stride - row.len()]);
        }
        file
    }

    #[test]
    fn artwork_becomes_a_small_square_from_the_middle() {
        let _ole = OleGuard::new().unwrap();
        for (width, height) in [(320, 180), (100, 100)] {
            let image = decode_square(&bitmap(width, height), |_| ARTWORK_PX).unwrap();
            assert_eq!((image.width, image.height), (ARTWORK_PX, ARTWORK_PX));
            assert_eq!(image.bgra.len(), (ARTWORK_PX * ARTWORK_PX * 4) as usize);
            let middle = (ARTWORK_PX * ARTWORK_PX / 2 + ARTWORK_PX / 2) as usize * 4;
            assert_eq!(image.bgra[middle..middle + 4], [200, 100, 50, 255]);
            let near_the_edge = 4 * 4;
            assert_eq!(image.bgra[near_the_edge], 200, "the sides are cut off");
        }
        for garbage in [b"this is no picture".as_slice(), b""] {
            assert!(decode_square(garbage, |_| ARTWORK_PX).is_err());
        }
    }

    #[test]
    fn the_corners_of_artwork_are_cut_smoothly() {
        let mut image = IconImage {
            width: 40,
            height: 40,
            bgra: vec![200; 40 * 40 * 4],
        };
        round_corners(&mut image, 10.0);
        let at = |x: usize, y: usize| image.bgra[(y * 40 + x) * 4 + 3];
        for (x, y) in [(0, 0), (39, 0), (0, 39), (39, 39)] {
            assert_eq!(at(x, y), 0);
        }
        for (x, y) in [(20, 0), (0, 20), (39, 20), (20, 39), (5, 5), (20, 20)] {
            assert_eq!(at(x, y), 200, "{x},{y}");
        }
        let edge: Vec<_> = (0..10).map(|x| at(x, 0)).collect();
        assert!(
            edge.iter().any(|alpha| (1..200).contains(alpha)),
            "{edge:?}"
        );
        assert_eq!(edge, (30..40).rev().map(|x| at(x, 39)).collect::<Vec<_>>());
        assert_eq!(edge, (0..10).map(|y| at(0, y)).collect::<Vec<_>>());
    }

    /// Reads what is playing on this PC, if anything, and controls nothing.
    #[test]
    fn the_watch_answers_rests_and_ends_promptly() {
        let _live = live_test_lock();
        let watch = MediaWatch::start(None);
        for _ in 0..2 {
            watch.wake();
            let start = Instant::now();
            while watch.read() == Media::Unknown {
                assert!(start.elapsed() < Duration::from_secs(8), "no answer");
                std::thread::sleep(Duration::from_millis(5));
            }
            watch.rest();
        }
        watch.wake();
        let start = Instant::now();
        drop(watch);
        assert!(
            start.elapsed() < Duration::from_secs(1),
            "{:?}",
            start.elapsed()
        );
    }
}

#[cfg(test)]
mod universal_tests {
    use super::*;
    #[test]
    fn title_formats() {
        for sep in [" - ", " — ", " – ", " | ", ", "] {
            assert_eq!(
                parse_title(&format!("Player | Song{sep}Artist — Player"), "Player"),
                ("Song".into(), "Artist".into())
            );
        }
        for title in ["", "Player"] {
            assert_eq!(parse_title(title, "Player").1, "Playing audio");
        }
        for title in ["Track", "A, B, C", "Player, Artist"] {
            assert_eq!(
                parse_title(title, "Player"),
                (title.into(), "Player".into())
            );
        }
    }
    #[test]
    fn ranking() {
        assert!(rank(true, true, false) > rank(false, true, true));
        assert!(rank(false, true, true) > rank(false, true, false));
        assert!(rank(false, true, false) > rank(true, false, true));
        assert!(rank(true, false, true) > rank(false, false, true));
    }
    #[test]
    fn audio_selection() {
        assert!(audio_score(0., true, true).is_none());
        assert!(audio_score(0., false, false).is_none());
        assert!(audio_score(0., true, false).is_some());
        assert!(audio_score(0.01, false, true) > audio_score(0., true, false));
    }
    #[test]
    fn a_host_name_does_not_identify_a_guest_window() {
        let mut w = Window {
            hwnd: 1,
            pid: 2,
            app_pid: 3,
            exe: "host.exe".into(),
            guest: true,
            title: "Audio".into(),
            name: "Player".into(),
            icon: crate::core::mixer_state::IconSource {
                key: "music".into(),
                path: "app.exe".into(),
                aumid: Some("Example.Package!Music".into()),
                icon: None,
            },
        };
        assert!(matches_source("example.package!music", &w));
        assert!(matches_source("music", &w));
        assert!(matches_source("player.exe", &w));
        assert!(!matches_source("", &w));
        assert!(!matches_source("host.exe", &w));
        w.guest = false;
        assert!(matches_source("host.exe", &w));
    }

    #[test]
    fn transport() {
        assert_eq!(
            [
                MediaCommand::Previous,
                MediaCommand::PlayPause,
                MediaCommand::Next
            ]
            .map(|c| media_key(c).0),
            [0xb1, 0xb3, 0xb0]
        );
    }
}
