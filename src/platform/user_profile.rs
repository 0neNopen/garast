//! Read the local account once, off the UI thread. Neither names nor pictures go to disk.
use std::ffi::OsString;
use std::io::Read;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::Arc;

use windows::core::{s, w, HSTRING};
use windows::Win32::Foundation::{FreeLibrary, HANDLE};
use windows::Win32::Security::{
    GetLengthSid, GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use super::icons::{decode_square, IconImage};
use super::worker::{Board, Worker};
use super::OwnedHandle;
use crate::core::events::WindowId;

#[derive(PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub picture: Option<IconImage>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: display_name(None, None),
            picture: None,
        }
    }
}

fn display_name(full: Option<&str>, login: Option<&str>) -> String {
    [full, login]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|name| !name.is_empty())
        .unwrap_or("User")
        .to_owned()
}

pub fn initial(name: &str) -> String {
    name.trim()
        .chars()
        .next()
        .unwrap_or('U')
        .to_uppercase()
        .take(1)
        .collect()
}

fn account_name() -> Option<String> {
    const NAME_DISPLAY: i32 = 3;
    type GetName = unsafe extern "system" fn(i32, *mut u16, *mut u32) -> u8;
    let mut buf = [0u16; 1024];
    let mut n = buf.len() as u32;
    // SAFETY: resolve only the system copy. GetUserNameExW takes an EXTENDED_NAME_FORMAT,
    // a UTF-16 buffer and its capacity in characters, and returns BOOLEAN.
    unsafe {
        let module = LoadLibraryExW(w!("secur32.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let ok = GetProcAddress(module, s!("GetUserNameExW")).is_some_and(|proc| {
            let get: GetName = std::mem::transmute(proc);
            get(NAME_DISPLAY, buf.as_mut_ptr(), &mut n) != 0
        });
        let _ = FreeLibrary(module);
        if !ok {
            return None;
        }
    }
    Some(String::from_utf16_lossy(buf.get(..n as usize)?))
}

fn format_sid(bytes: &[u8]) -> Option<String> {
    let (&rev, &count) = (bytes.first()?, bytes.get(1)?);
    if rev != 1 || count > 15 {
        return None;
    }
    let authority = bytes
        .get(2..8)?
        .iter()
        .fold(0u64, |v, &b| (v << 8) | u64::from(b));
    let mut sid = format!("S-{rev}-{authority}");
    for part in bytes.get(8..8 + 4 * usize::from(count))?.chunks_exact(4) {
        sid.push('-');
        sid.push_str(&u32::from_le_bytes(part.try_into().ok()?).to_string());
    }
    Some(sid)
}

fn user_sid() -> Option<String> {
    let mut token = HANDLE::default();
    // SAFETY: an aligned buffer holds TOKEN_USER and the entire SID (at most 68 bytes).
    // On success the system supplies a valid SID pointing into this live buffer.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let token = OwnedHandle(token);
        let mut buf = [0usize; 32];
        let mut len = 0;
        GetTokenInformation(
            token.0,
            TokenUser,
            Some(buf.as_mut_ptr().cast()),
            std::mem::size_of_val(&buf) as u32,
            &mut len,
        )
        .ok()?;
        let sid = (*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        format_sid(std::slice::from_raw_parts(
            sid.0.cast(),
            GetLengthSid(sid) as usize,
        ))
    }
}

fn picture_path(key: &HSTRING, size: u32) -> Option<PathBuf> {
    let mut buf = [0u16; 32768];
    let mut len = std::mem::size_of_val(&buf) as u32;
    // SAFETY: size is in bytes. Only accept a terminated string.
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key,
            &HSTRING::from(format!("Image{size}")),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut len),
        )
        .ok()
        .ok()?;
    }
    let end = buf.iter().position(|&v| v == 0)?;
    Some(OsString::from_wide(&buf[..end]).into())
}

fn circle(image: &mut IconImage) {
    let side = image.width as usize;
    let r = side as f32 * 0.5;
    for (i, pixel) in image.bgra.chunks_exact_mut(4).enumerate() {
        let x = (i % side) as f32 + 0.5 - r;
        let y = (i / side) as f32 + 0.5 - r;
        let coverage = (r + 0.5 - x.hypot(y)).clamp(0., 1.);
        for channel in pixel {
            *channel = (f32::from(*channel) * coverage).round() as u8;
        }
    }
}

fn first_picture(paths: impl IntoIterator<Item = PathBuf>) -> Option<IconImage> {
    const LIMIT: u64 = 8 * 1024 * 1024;
    paths.into_iter().find_map(|path| {
        // Account pictures are local files. Avoid network shares and device paths.
        if !path.is_absolute() || path.to_string_lossy().starts_with(['\\', '/']) {
            return None;
        }
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .ok()?
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() as u64 > LIMIT {
            return None;
        }
        // A single 64 KiB CPU copy covers all supported DPIs and device recreation.
        let mut image = decode_square(&bytes, |_| 128).ok()?;
        circle(&mut image);
        Some(image)
    })
}

fn load() -> Profile {
    let name = display_name(
        account_name().as_deref(),
        std::env::var("USERNAME").ok().as_deref(),
    );
    let key = user_sid().map(|sid| {
        HSTRING::from(format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\{sid}"
        ))
    });
    let paths = [192, 96, 208, 240, 64, 48, 448]
        .into_iter()
        .filter_map(|size| picture_path(key.as_ref()?, size));
    let fallback = std::env::var_os("PROGRAMDATA")
        .map(|dir| PathBuf::from(dir).join(r"Microsoft\User Account Pictures\user-192.png"));
    Profile {
        name,
        picture: first_picture(paths.chain(fallback)),
    }
}

pub struct ProfileRequest {
    result: Arc<Board<Option<Arc<Profile>>>>,
    _worker: Worker<()>,
}

impl ProfileRequest {
    pub fn start(window: WindowId) -> Self {
        let result = Arc::new(Board::new(None, Some(window)));
        let output = result.clone();
        let worker = Worker::start("launcher-profile", move |requests| {
            let profile = Arc::new(load());
            if !requests.signal.is_stopped() {
                output.write(|slot| *slot = Some(profile));
            }
        });
        Self {
            result,
            _worker: worker,
        }
    }

    pub fn take(&self) -> Option<Arc<Profile>> {
        self.result.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn account_name_prefers_trimmed_display_text_and_has_a_unicode_initial() {
        assert_eq!(
            display_name(Some("  Élise 林  "), Some("login")),
            "Élise 林"
        );
        assert_eq!(initial("Élise 林"), "É");
        assert_eq!(initial("李 明"), "李");
        assert_eq!(display_name(Some("  "), Some(" sam ")), "sam");
        assert_eq!(display_name(None, None), "User");
        assert_eq!(initial(""), "U");
    }

    #[test]
    fn string_sid_checks_bounds_and_handles_mixed_endianness() {
        let sid = [
            1, 3, 0, 0, 0, 0, 0, 5, 21, 0, 0, 0, 4, 3, 2, 1, 255, 255, 255, 255,
        ];
        assert_eq!(
            format_sid(&sid).as_deref(),
            Some("S-1-5-21-16909060-4294967295")
        );
        assert_eq!(
            format_sid(&[1, 1, 0, 0, 0, 0, 1, 2, 1, 0, 0, 0]).as_deref(),
            Some("S-1-258-1")
        );
        for n in 0..sid.len() {
            assert!(format_sid(&sid[..n]).is_none());
        }
        assert!(format_sid(&[1, 16, 0, 0, 0, 0, 0, 5]).is_none());
    }

    #[test]
    fn circular_avatar_antialiases_all_premultiplied_channels() {
        let mut image = IconImage {
            width: 32,
            height: 32,
            bgra: [52, 85, 100, 128].repeat(32 * 32),
        };
        circle(&mut image);
        assert_eq!(image.bgra[..4], [0; 4]);
        let center = 4 * (16 * 32 + 16);
        assert_eq!(&image.bgra[center..center + 4], &[52, 85, 100, 128]);
        assert!(image.bgra.chunks_exact(4).any(|p| p[3] > 0 && p[3] < 128));
        assert!(image
            .bgra
            .chunks_exact(4)
            .all(|p| p[0] <= p[1] && p[1] <= p[2] && p[2] <= p[3]));
    }

    #[test]
    fn account_picture_falls_through_bad_files_and_crops_the_middle() {
        let _live = crate::platform::live_test_lock();
        let _ole = crate::platform::OleGuard::new().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let bad = tmp.path().join("bad.jpg");
        std::fs::write(&bad, [0, 1, 2]).unwrap();
        let missing = tmp.path().join("missing");
        assert!(first_picture([missing.clone(), bad.clone()]).is_none());
        let path = tmp.path().join("photo.png");
        let mut rows = Vec::new();
        for _ in 0..128 {
            rows.extend([255, 0, 0].repeat(64));
            rows.extend([0, 255, 0].repeat(128));
            rows.extend([255, 0, 0].repeat(64));
        }
        let dib = crate::core::dib::from_rows((256, 128), false, &rows).unwrap();
        let bytes =
            crate::platform::png::encode(&crate::core::dib::Dib::parse(&dib).unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        let image = first_picture([missing, bad, path]).unwrap();
        assert_eq!((image.width, image.height), (128, 128));
        assert!(image
            .bgra
            .chunks_exact(4)
            .all(|p| p[0] == 0 && p[1] == p[3] && p[2] == 0));
        assert!(image.bgra.contains(&255));
    }
}
