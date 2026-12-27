//! Order and boundaries are independent of visibility and hardware.
use crate::{
    config::{Config, ControlPillStyle},
    core::dock_state::DockTarget,
};
use DockModuleToken::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockModuleToken {
    Launcher,
    Apps,
    Tray,
    Controls,
    NetSpeed,
    Battery,
    Clock,
    Divider,
    Gap,
}

pub const DEFAULT: [DockModuleToken; 13] = [
    Launcher, Divider, Apps, Divider, Tray, Divider, Controls, Divider, NetSpeed, Divider, Battery,
    Divider, Clock,
];

impl DockModuleToken {
    pub fn key(self) -> &'static str {
        match self {
            Launcher => "launcher",
            Apps => "apps",
            Tray => "tray",
            Controls => "controls",
            NetSpeed => "net_speed",
            Battery => "battery",
            Clock => "clock",
            Divider => "divider",
            Gap => "gap",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Launcher => "Launch",
            Apps => "Apps",
            Tray => "Tray",
            Controls => "Controls",
            NetSpeed => "Speed",
            Battery => "Battery",
            Clock => "Clock",
            _ => "",
        }
    }
    pub fn boundary(self) -> bool {
        matches!(self, Divider | Gap)
    }
    pub fn target(self) -> Option<DockTarget> {
        Some(match self {
            Launcher => DockTarget::Launcher,
            Tray => DockTarget::Tray,
            Controls => DockTarget::Controls,
            NetSpeed => DockTarget::NetSpeed,
            Battery => DockTarget::Battery,
            Clock => DockTarget::Clock,
            _ => return None,
        })
    }
    pub fn from_target(target: DockTarget) -> Self {
        DEFAULT
            .into_iter()
            .find(|t| t.target() == Some(target))
            .unwrap_or(Apps)
    }
}

/// A missing module can expose several boundaries. One split wins over all lines.
pub fn collapse(
    tokens: &[DockModuleToken],
    visible: impl Fn(DockModuleToken) -> bool,
) -> Vec<DockModuleToken> {
    let mut out = Vec::with_capacity(13);
    let mut pending = None;
    for &t in tokens {
        if t.boundary() {
            if pending != Some(Gap) {
                pending = Some(t);
            }
        } else if visible(t) && !out.contains(&t) {
            if !out.is_empty() {
                out.extend(pending);
            }
            pending = None;
            out.push(t);
        }
    }
    out
}

pub fn parse<'a>(strings: impl Iterator<Item = &'a str>) -> Vec<DockModuleToken> {
    let mut tokens: Vec<_> = strings
        .filter_map(|s| {
            DEFAULT
                .into_iter()
                .chain([Gap])
                .find(|t| t.key() == s.trim())
        })
        .collect();
    if tokens.iter().all(|t| t.boundary()) {
        return DEFAULT.to_vec();
    }
    if !tokens.contains(&Apps) {
        tokens.push(Apps);
    }
    collapse(&tokens, |_| true)
}

pub fn order(c: &Config) -> Vec<DockModuleToken> {
    let mut layout = c.dock_layout.clone();
    if layout == DEFAULT && c.control_pill_style == ControlPillStyle::Detached {
        layout[3] = Gap;
    }
    layout
}

/// Keep separators with slots so a drag can move into another pill.
pub fn moved(
    tokens: &[DockModuleToken],
    from: DockModuleToken,
    to: DockModuleToken,
) -> Vec<DockModuleToken> {
    let mut modules: Vec<_> = tokens.iter().copied().filter(|t| !t.boundary()).collect();
    let find = |t| modules.iter().position(|&m| m == t);
    let (Some(i), Some(j)) = (find(from), find(to)) else {
        return tokens.to_vec();
    };
    let m = modules.remove(i);
    modules.insert(j, m);
    let mut iter = modules.into_iter();
    tokens
        .iter()
        .map(|&t| {
            if t.boundary() {
                t
            } else {
                iter.next().unwrap()
            }
        })
        .collect()
}

pub fn set_order(c: &mut Config, tokens: Vec<DockModuleToken>) {
    c.control_pill_style = if tokens.contains(&Gap) {
        ControlPillStyle::Detached
    } else {
        ControlPillStyle::Attached
    };
    c.dock_layout = tokens;
}

pub fn island(c: &mut Config, style: ControlPillStyle) {
    let mut tokens = order(c);
    if style == ControlPillStyle::Attached {
        for t in &mut tokens {
            if *t == Gap {
                *t = Divider;
            }
        }
    } else if !tokens.contains(&Gap) && tokens.len() > 1 {
        let i = tokens.iter().position(|t| *t == Apps).unwrap_or(0);
        let at = if i + 1 == tokens.len() { i } else { i + 1 };
        if tokens[at].boundary() {
            tokens[at] = Gap;
        } else if tokens[at - 1].boundary() {
            tokens[at - 1] = Gap;
        } else {
            tokens.insert(at, Gap);
        }
    }
    c.dock_layout = if tokens == DEFAULT || c.dock_layout == DEFAULT {
        DEFAULT.to_vec()
    } else {
        tokens
    };
    c.control_pill_style = style;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokens_are_safe_and_round_trip() {
        let c = Config::parse(
            r#"dock_layout=["gap","clock","oops","clock","divider","divider","tray","gap"]"#,
        )
        .unwrap();
        assert_eq!(c.dock_layout, [Clock, Divider, Tray, Gap, Apps]);
        let toml = c
            .entries()
            .into_iter()
            .map(|(k, v)| format!("{k} = {v}\n"))
            .collect::<String>();
        assert_eq!(Config::parse(&toml).unwrap(), c);
        assert_eq!(
            Config::parse("dock_layout=['?']").unwrap(),
            Config::default()
        );
    }
    #[test]
    fn custom_boundaries_determine_the_island_picker() {
        let mut c = Config::parse("dock_layout=['clock','gap','apps','gap','controls']").unwrap();
        assert_eq!(c.control_pill_style, ControlPillStyle::Detached);
        island(&mut c, ControlPillStyle::Attached);
        assert_eq!(order(&c), [Clock, Divider, Apps, Divider, Controls]);
        island(&mut c, ControlPillStyle::Detached);
        assert_eq!(order(&c), [Clock, Divider, Apps, Gap, Controls]);
        let c =
            Config::parse("control_pill_style='detached'\ndock_layout=['apps','clock']").unwrap();
        assert_eq!(c.control_pill_style, ControlPillStyle::Attached);
        let c = Config::parse("control_pill_style='detached'").unwrap();
        assert_eq!(order(&c)[3], Gap);
    }

    #[test]
    fn collapse_never_leaves_empty_groups() {
        let a = [
            Launcher, Divider, Apps, Gap, Tray, Divider, Clock, Gap, Battery,
        ];
        assert_eq!(
            collapse(&a, |m| matches!(m, Apps | Battery)),
            [Apps, Gap, Battery]
        );
        assert_eq!(collapse(&a, |m| m == Clock), [Clock]);
        assert!(collapse(&a, |_| false).is_empty());
    }
    #[test]
    fn moving_across_apps_keeps_slot_boundaries() {
        let a = [Launcher, Divider, Apps, Gap, Clock];
        let b = moved(&a, Clock, Launcher);
        assert_eq!(b, [Clock, Divider, Launcher, Gap, Apps]);
        assert_eq!(moved(&b, Clock, Apps), a);
        let c = Config {
            control_pill_style: ControlPillStyle::Detached,
            ..Config::default()
        };
        assert_eq!(&order(&c)[..5], &[Launcher, Divider, Apps, Gap, Tray]);
    }
}
