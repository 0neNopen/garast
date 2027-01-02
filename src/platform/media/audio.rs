//! Render endpoints and their session subscriptions live only while the panel is open.
use super::*;
use crate::platform::{
    audio_events::AudioWatch,
    end_task::processes,
    hwnd,
    icons::{extract_icon, IconRequest},
    win_tracker, window_process_id,
};
use windows::Win32::{
    Foundation::S_OK,
    Media::Audio::{Endpoints::IAudioMeterInformation, *},
    System::Com::{CoCreateInstance, CLSCTX_ALL},
};

pub(super) struct Watch {
    devices: IMMDeviceEnumerator,
    events: IMMNotificationClient,
    managers: Vec<IAudioSessionManager2>,
    sessions: Vec<IAudioSessionControl2>,
    added: IAudioSessionNotification,
    changed: IAudioSessionEvents,
    icon: Option<(String, Option<Artwork>)>,
}
impl Drop for Watch {
    fn drop(&mut self) {
        // SAFETY: release subscriptions on the owning worker before the COM references.
        unsafe {
            for s in &self.sessions {
                let _ = s.UnregisterAudioSessionNotification(&self.changed);
            }
            for m in &self.managers {
                let _ = m.UnregisterSessionNotification(&self.added);
            }
            let _ = self
                .devices
                .UnregisterEndpointNotificationCallback(&self.events);
        }
    }
}
impl Watch {
    pub(super) fn new(out: Outbox<Message>) -> Result<Self> {
        let listener = || AudioWatch::new(out.clone(), Message::Audio);
        // SAFETY: the media worker owns the MTA and every interface below.
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let events = listener().into();
            devices.RegisterEndpointNotificationCallback(&events)?;
            let mut w = Self {
                devices,
                events,
                managers: vec![],
                sessions: vec![],
                added: listener().into(),
                changed: listener().into(),
                icon: None,
            };
            let mut ids = Vec::new();
            for role in [eMultimedia, eConsole] {
                let Ok(d) = w.devices.GetDefaultAudioEndpoint(eRender, role) else {
                    continue;
                };
                if let Ok(id) = d.GetId() {
                    let id = win_tracker::take_shell_string(id);
                    if ids.contains(&id) {
                        continue;
                    }
                    ids.push(id);
                }
                let Ok(m) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                    continue;
                };
                let _ = m.RegisterSessionNotification(&w.added);
                let list = m.GetSessionEnumerator();
                w.managers.push(m);
                let Ok(list) = list else {
                    continue;
                };
                for i in 0..list.GetCount().unwrap_or(0) {
                    if let Ok(s) = list
                        .GetSession(i)
                        .and_then(|s| s.cast::<IAudioSessionControl2>())
                    {
                        let _ = s.RegisterAudioSessionNotification(&w.changed);
                        w.sessions.push(s);
                    }
                }
            }
            Ok(w)
        }
    }
    pub(super) fn refresh(&mut self, out: Outbox<Message>) {
        if let Ok(mut next) = Self::new(out) {
            next.icon = self.icon.take();
            *self = next;
        }
    }

    pub(super) fn active(&mut self, windows: &[Window], paused: &[String]) -> Option<Track> {
        let mut tree = None;
        let mut best = None;
        let mut highest = None;
        for s in &self.sessions {
            // SAFETY: the references stay alive for this worker iteration.
            let (pid, peak) = unsafe {
                if s.IsSystemSoundsSession() == S_OK
                    || s.GetState().ok() != Some(AudioSessionStateActive)
                {
                    continue;
                }
                let Ok(pid) = s.GetProcessId() else {
                    continue;
                };
                if pid == 0 || pid == std::process::id() {
                    continue;
                }
                (
                    pid,
                    s.cast::<IAudioMeterInformation>()
                        .and_then(|m| m.GetPeakValue())
                        .unwrap_or_default(),
                )
            };
            let host = crate::core::audio_identity::host_of(
                pid,
                tree.get_or_insert_with(processes),
                windows,
            );
            let win = windows.iter().find(|w| {
                (w.pid == host || w.app_pid == host) && window_process_id(hwnd(w.hwnd)) == w.pid
            });
            let same = win.is_some_and(|w| paused.iter().any(|id| matches_source(id, w)));
            let Some(score) = audio_score(peak, win.is_some(), same) else {
                continue;
            };
            if Some(score) > highest {
                highest = Some(score);
                best = Some((host, win));
            }
        }
        let (host, win) = best?;
        let (name, title, window, source) = if let Some(w) = win {
            (
                w.name.clone(),
                win_tracker::window_title(hwnd(w.hwnd)),
                Some((w.hwnd, w.pid)),
                w.icon.clone(),
            )
        } else {
            let (path, aumid) = win_tracker::app_of_process(host)?;
            (
                win_tracker::lookup_app_name(&path, aumid.as_deref()),
                String::new(),
                None,
                crate::core::mixer_state::IconSource {
                    key: crate::dock_store::app_key(&path, aumid.as_deref()),
                    path,
                    aumid,
                    icon: None,
                },
            )
        };
        let (title, subtitle) = parse_title(&title, &name);
        let key = source.key;
        if !self.icon.as_ref().is_some_and(|(k, _)| k == &key) {
            let image = extract_icon(&IconRequest {
                key: key.clone(),
                path: source.path,
                aumid: source.aumid,
                icon: source.icon,
                window: window.map(|v| v.0),
                size: ARTWORK_PX,
            });
            self.icon = Some((
                key.clone(),
                image.map(|mut image| {
                    round_corners(&mut image, ARTWORK_RADIUS);
                    Artwork {
                        hash: fnv1a(&image.bgra),
                        image: Arc::new(image),
                    }
                }),
            ));
        }
        Some(Track {
            title,
            subtitle,
            is_playing: true,
            target: Some(MediaTarget::Audio { window, key }),
            artwork: self.icon.as_ref()?.1.clone(),
        })
    }
}
