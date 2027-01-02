//! Relate WASAPI process IDs to the same apps and icon keys as the dock.
use super::mixer_state::IconSource;
use crate::dock_store::app_key;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub hwnd: crate::core::events::WindowId,
    pub pid: u32,
    pub app_pid: u32,
    pub exe: String,
    pub guest: bool,
    pub title: String,
    pub name: String,
    pub icon: IconSource,
}

impl Window {
    fn owns(&self, pid: u32) -> bool {
        self.pid == pid || self.app_pid == pid
    }
}

/// Only traverse an embedded helper or a windowless child of the same program.
/// The snapshot can contain stale or recycled IDs. Fail closed on cycles.
pub fn host_of(pid: u32, tree: &HashMap<u32, (u32, String)>, windows: &[Window]) -> u32 {
    let mut host = pid;
    for _ in 0..8 {
        let Some((parent, name)) = tree.get(&host) else {
            return pid;
        };
        if windows.iter().any(|w| w.owns(host)) {
            return host;
        }
        let embedded = matches!(
            name.as_str(),
            "msedgewebview2.exe"
                | "steamwebhelper.exe"
                | "qtwebengineprocess.exe"
                | "cefsubproc.exe"
        );
        if !embedded && !tree.get(parent).is_some_and(|(_, p)| p == name) {
            return host;
        }
        host = *parent;
    }
    pid
}

pub fn session_name(raw: &str, indirect: impl FnOnce(&str) -> String) -> String {
    let raw = raw.trim();
    let name = if raw.starts_with('@') {
        indirect(raw)
    } else {
        raw.to_owned()
    };
    let name = name.trim();
    if name.starts_with(['@', '{'])
        || name.contains(['\\', '/'])
        || name.to_ascii_lowercase().ends_with(".exe")
    {
        String::new()
    } else {
        name.into()
    }
}

fn runtime(exe: &str) -> bool {
    let file = exe
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(file.as_str(), "java.exe" | "javaw.exe" | "node.exe") {
        return true;
    }
    // Store installations expose a versioned executable, e.g. python3.11.exe.
    file.strip_suffix(".exe")
        .and_then(|stem| {
            stem.strip_prefix("pythonw")
                .or_else(|| stem.strip_prefix("python"))
        })
        .is_some_and(|version| {
            version.is_empty()
                || version
                    .split('.')
                    .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
}

pub struct Resolved {
    pub key: String,
    pub name: String,
    pub icon: IconSource,
}

/// A single OS session can have many windows but only one volume control.
/// SMTC is evidence only for exact app IDs in this process.
pub fn resolve(
    pid: u32,
    windows: &[Window],
    playing: &[String],
    session: &str,
) -> Option<Resolved> {
    let mut apps: Vec<&Window> = Vec::new();
    for w in windows.iter().filter(|w| w.owns(pid)) {
        if !apps.iter().any(|a| a.icon.key == w.icon.key) {
            apps.push(w);
        }
    }
    apps.sort_by_key(|a| !a.guest);
    let mut best = *apps.first()?;
    let mut name = best.name.clone();
    if apps.len() > 1 {
        let mut active = apps.iter().copied().filter(|w| {
            playing.iter().any(|id| {
                w.icon
                    .aumid
                    .as_ref()
                    .is_some_and(|a| a.eq_ignore_ascii_case(id))
                    || w.icon.key == app_key("", Some(id))
            })
        });
        if let (Some(only), None) = (active.next(), active.next()) {
            best = only;
            name = best.name.clone();
        } else {
            name = apps
                .iter()
                .map(|w| w.name.as_str())
                .collect::<Vec<_>>()
                .join(" · ");
            best = *apps.last()?;
        }
    } else if runtime(&best.exe) {
        if !session.is_empty()
            && !session.to_ascii_lowercase().ends_with(".exe")
            && !session.eq_ignore_ascii_case(&name)
            && !session.to_ascii_lowercase().contains("platform se binary")
        {
            name = session.to_owned();
        } else if !best.title.trim().is_empty() {
            name = best.title.clone();
        }
    } else if !best.guest && best.pid == best.app_pid && !session.is_empty() {
        name = session.to_owned();
    }
    Some(Resolved {
        // A shared session can use the regular browser icon without taking
        // over the slider of an unrelated browser process.
        key: if apps.len() > 1 || runtime(&best.exe) {
            format!("{}#{pid}", best.icon.key)
        } else {
            best.icon.key.clone()
        },
        name,
        icon: best.icon.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(exe: &str, id: &str, name: &str, guest: bool) -> Window {
        Window {
            hwnd: 1,
            pid: 10,
            app_pid: 10,
            exe: exe.into(),
            guest,
            title: "Player".into(),
            name: name.into(),
            icon: IconSource {
                key: app_key("", Some(id)),
                path: "player.lnk".into(),
                aumid: Some(id.into()),
                icon: Some("player.ico".into()),
            },
        }
    }

    #[test]
    fn one_web_app_keeps_the_dock_icon_even_with_several_windows() {
        for (exe, id) in [
            ("msedge.exe", "Media_abc!App"),
            ("brave.exe", "Brave._crx_a"),
            ("chrome.exe", "Chrome._crx_b"),
        ] {
            let app = window(exe, id, "Media", true);
            let result = resolve(10, &[app.clone(), app.clone()], &[], "Browser").unwrap();
            assert_eq!(result.icon, app.icon);
            assert_eq!(result.name, "Media");
        }
    }
    #[test]
    fn shared_session_needs_exactly_one_playing_identity() {
        let mut browser = window("msedge.exe", "MSEdge", "Edge", false);
        let app = window("msedge.exe", "Media_abc!App", "Media", true);
        let windows = [browser.clone(), app.clone()];
        for sources in [
            vec![],
            vec!["unrelated".into()],
            vec!["msedge".into(), "Media_abc!App".into()],
        ] {
            assert_eq!(
                resolve(10, &windows, &sources, "").unwrap().name,
                "Media · Edge"
            );
        }
        assert_eq!(
            resolve(10, &windows, &["media_ABC!app".into()], "")
                .unwrap()
                .icon,
            app.icon
        );
        browser.pid = 15;
        browser.app_pid = 15;
        assert_eq!(resolve(10, &[browser, app], &[], "").unwrap().name, "Media");
    }
    #[test]
    fn a_shared_label_is_distinct_from_a_different_browser_session() {
        let windows = [
            window("msedge.exe", "MSEdge", "Edge", false),
            window("msedge.exe", "Player!App", "Radio", true),
        ];
        let shared = resolve(10, &windows, &[], "").unwrap();
        let regular = resolve(10, &windows[..1], &[], "").unwrap();
        assert_ne!(regular.key, shared.key);
        assert_eq!(shared.icon, regular.icon);
    }

    #[test]
    fn packaged_app_matches_frame_and_child() {
        let mut w = window("player.exe", "Pkg!Player", "Player", false);
        w.app_pid = 13;
        for pid in [10, 13] {
            assert_eq!(
                resolve(pid, std::slice::from_ref(&w), &[], "")
                    .unwrap()
                    .icon,
                w.icon
            );
        }
    }
    #[test]
    fn store_python_executables_include_the_version() {
        for path in [r"C:\Apps\python3.11.exe", "pythonw3.12.exe", "python.exe"] {
            let w = window(path, "Python!App", "Python 3.11", false);
            assert_eq!(resolve(10, &[w], &[], "").unwrap().name, "Player");
        }
        assert!(!runtime("PythonStudio.exe"));
    }

    #[test]
    fn runtime_title_and_indirect_session_name_beat_binary() {
        let w = window("javaw.exe", "javaw", "Java(TM) Platform SE binary", false);
        let get = |name| {
            resolve(10, std::slice::from_ref(&w), &[], name)
                .unwrap()
                .name
        };
        assert_eq!(get(""), "Player");
        assert_eq!(get("Java(TM) Platform SE binary"), "Player");
        assert_eq!(get("javaw.exe"), "Player");
        let name = session_name("@player.dll,-1", |s| {
            assert_eq!(s, "@player.dll,-1");
            "Radio".into()
        });
        assert_eq!(get(&name), "Radio");
        assert_eq!(get(&session_name("@broken", |_| String::new())), "Player");
    }
    #[test]
    fn helpers_climb_to_the_owner_but_never_past_a_window_or_into_a_cycle() {
        for name in [
            "steamwebhelper.exe",
            "qtwebengineprocess.exe",
            "msedgewebview2.exe",
            "cefsubproc.exe",
            "chrome.exe",
            "player.exe",
        ] {
            let parent = if name == "chrome.exe" {
                name
            } else {
                "player.exe"
            };
            let mut tree = HashMap::from([
                (10, (1, parent.into())),
                (11, (10, name.into())),
                (12, (11, name.into())),
            ]);
            assert_eq!(host_of(12, &tree, &[]), 10);
            let mut w = window(name, "id", "Player", false);
            w.pid = 11;
            w.app_pid = 11;
            assert_eq!(host_of(12, &tree, &[w]), 11);
            tree.remove(&10);
            if parent != name {
                assert_eq!(host_of(12, &tree, &[]), 12);
            }
            tree.insert(11, (12, name.into()));
            assert_eq!(host_of(12, &tree, &[]), 12);
        }
    }
}
