//! Human-edited settings in `%APPDATA%\garast\config.toml`.
//!
//! The file belongs to the user. It is never rewritten as a whole: a corrupted
//! file is left untouched and the defaults are used, and the settings window edits
//! only the lines that it changes.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::ui::theme;

pub const DATA_DIR_NAME: &str = "garast";
const LEGACY_DATA_DIR_NAME: &str = "rust-dock";

/// Import a profile once, before opening any stores. Copy encrypted bytes verbatim.
/// Publish only complete files, with the profile markers last so a failed import
/// can be retried without replacing any files the user has already created.
pub fn migrate_legacy(root: &Path) -> io::Result<()> {
    const DONE: &str = ".profile-imported";
    const PROFILE: [&str; 3] = ["dock.json", "dock.toml", "config.toml"];
    let dest = root.join(DATA_DIR_NAME);
    if dest.try_exists()? && is_redirected(&dest)? {
        return Ok(());
    }
    let pending = dest.join(".profile-importing");
    if dest.join(DONE).try_exists()? {
        return Ok(());
    }
    if !pending.try_exists()? {
        for name in PROFILE {
            if dest.join(name).try_exists()? {
                return Ok(());
            }
        }
    }
    let source = root.join(LEGACY_DATA_DIR_NAME);
    if !source.try_exists()? || is_redirected(&source)? || !source.is_dir() {
        return Ok(());
    }

    let staging = root.join(format!(".garast-import-{}", std::process::id()));
    fs::create_dir(&staging)?;
    let result = (|| {
        let entries = [
            "clipboard_pins",
            "clipboard_pins.json",
            "energy-saver.toml",
            PROFILE[0],
            PROFILE[1],
            PROFILE[2],
        ];
        // An existing clipboard index owns its pictures. Never mix two pin sets.
        let keep_pins = dest.join("clipboard_pins.json").try_exists()?;
        for name in entries {
            let pictures = name == "clipboard_pins";
            if (pictures && keep_pins) || (!pictures && dest.join(name).try_exists()?) {
                continue;
            }
            let from = source.join(name);
            if from.try_exists()? {
                stage_state(&from, &staging.join(name), pictures)?;
            }
        }
        fs::write(staging.join(DONE), [])?;
        if !dest.try_exists()? {
            return fs::rename(&staging, &dest);
        }
        // Resume an interrupted merge even if one profile marker was published.
        if !pending.try_exists()? {
            File::create_new(&pending)?;
        }
        for name in entries.into_iter().chain([DONE]) {
            let staged = staging.join(name);
            if staged.try_exists()? {
                publish_state(&staged, &dest.join(name))?;
            }
        }
        fs::remove_file(pending)
    })();
    // The only disposable tree is the fresh staging directory we just created.
    let _ = fs::remove_dir_all(staging);
    result
}

fn publish_state(from: &Path, to: &Path) -> io::Result<()> {
    if !to.try_exists()? {
        return fs::rename(from, to);
    }
    if from.is_dir() && !is_redirected(to)? && to.is_dir() {
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            publish_state(&entry.path(), &to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn is_redirected(path: &Path) -> io::Result<bool> {
    use std::os::windows::fs::MetadataExt;
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    // Reparse points include junctions, which can leave the profile or cycle.
    Ok(fs::symlink_metadata(path)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0)
}

fn stage_state(from: &Path, to: &Path, recursive: bool) -> io::Result<()> {
    if is_redirected(from)?
        || from
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("log") || e.eq_ignore_ascii_case("exe"))
    {
        return Ok(());
    }
    if from.is_file() {
        fs::copy(from, to)?;
    } else if recursive && from.is_dir() {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            stage_state(&entry.path(), &to.join(entry.file_name()), true)?;
        }
    }
    Ok(())
}

const TEMPLATE: &str = r##"# Garast settings. Use "Reload Config" in the tray menu after editing.

# Overall dock size, 0.70 to 1.40.
scale = 0.88

# Space below the dock, 0.0 to 24.0. Above a visible Windows taskbar it is at
# least 10.
bottom_margin_dip = 6.0
# Keep popovers below top-edge bars or overlays (0 to 300 DIPs).
top_clearance_dip = 24.0
# Ignore executable names in the dock and visibility checks, e.g. ["example-overlay.exe"].
excluded_apps = []

# "dodge_active", "auto_hide" or "always_visible".
visibility_mode = "dodge_active"

# Icon growth under the cursor, 1.0 to 1.6. A row of few icons has less room
# for it, because their gaps stay narrow.
magnification_enabled = true
magnification_scale = 1.32

# A window that is minimized flows into its icon on the dock, and out of it again. Windows
# does not play its own animation for as long, and a watchdog brings that back if the dock
# ever stops. Without it while an app fills the screen, and while Windows saves the battery.
minimize_animation = true

# Glass: density of the tint, 0.0 (clear, only blurred) to 0.85 (dense), blur
# behind it, 2.0 (crisp) to 8.0 (soft), and color of the tint.
glass_opacity = 0.06
glass_blur_dip = 3.5
glass_tint_rgb = "#121218"

# Color of text and symbols on the glass: "light", "dark", or "auto". With
# adaptive_auto_contrast, "auto" follows what is behind the glass: dark above a white
# window, light above a dark one. Without it, only the tint matters.
text_color_mode = "auto"
adaptive_auto_contrast = true

# The upper edge of the glass moves with the music: with its loudness, its tones and its
# beat, and as high as the volume of Windows allows. It rests in silence, and while Windows
# saves the battery.
dock_audio_wave = false

# Show the launcher symbol at its position in dock_layout.
enable_launcher = true

# Hotkeys that work in every app, "" for none: the launcher, the power menu, like
# a right click on the launcher symbol, the projection to another display, and all open
# windows at once. Windows keeps Win+X, Win+P and Win+Tab for itself.
launcher_hotkey = "Alt+Space"
power_menu_hotkey = "Alt+X"
project_hotkey = "Alt+P"
overview_hotkey = "Alt+`"

# The last 25 texts and 5 pictures that were copied, to use one of them again, with emoji,
# kaomoji and symbols beside them, and the hotkey for all that. The history is only in
# memory, until the dock ends. Only what you pin stays, with the notes that you write
# there: in clipboard_pins.json beside this file, and the pictures in clipboard_pins, both
# encrypted by Windows for your account. What an app marks as private, as password managers
# do, is never read.
enable_clipboard_history = true
clipboard_hotkey = "Alt+V"
# A click on an emoji, a kaomoji or a symbol pastes it at once into the app in front.
# What was copied before is only copied again, so nothing is pasted by accident.
clipboard_auto_paste = true

# Lets the Windows key alone and Win+S open the launcher of the dock instead of Start and
# Search, Win+X the power menu, Win+P the projection, Win+A the Control Center, Win+V the
# clipboard and Win+Tab all open windows. Every other shortcut stays with Windows. This
# needs a keyboard hook, which looks at nothing else, stores nothing and rests while an app
# fills the screen. Turn it off if the anti-cheat of a game objects.
intercept_win_key = false

# Alt+Tab goes through live previews of the windows on the glass of the dock. This needs the
# same hook, which then looks at Alt with Tab. The switcher of Windows is back while an app
# fills the screen.
replace_alt_tab = false

# Where the launcher can search the web for what is typed: "google", "bing",
# "duckduckgo" or "off". Nothing is sent before that is chosen.
launcher_web_search = "google"

# Lets the launcher also find files and folders: those on the desktop, in Downloads and in
# Documents, and one level below. It looks at them only when it opens.
launcher_search_files = true

# In the default layout, "attached" keeps status controls behind a divider.
# Choose "detached" to put them in a separate pill.
control_pill_style = "attached"
# Control Center and Calendar can also "follow" their dock button.
panel_alignment = "centered"
# Use "gap" between floating pills, "divider" for a line within a pill.
dock_layout = ["launcher", "divider", "apps", "divider", "tray", "divider", "controls", "divider", "net_speed", "divider", "battery", "divider", "clock"]
smooth_animations = true
show_tray_button = true
enable_control_center = true
show_clock = true
clock_24h = true
# The date below the time.
show_dock_date = true

# Live traffic while visible. Use stacked, compact or popover_only, and bytes or bits.
show_dock_net_speed = true
net_speed_style = "stacked"
net_speed_unit = "bytes"
net_speed_dim_idle = true

# The battery on the island, and its charge in percent beside it. A PC without a
# battery shows neither.
show_dock_battery = true
dock_battery_percent = false

# How the clock looks, on the dock and in the calendar: "clean" text, a "pixel" matrix of
# dots, or two cards that "flip". The button in the calendar changes it as well.
calendar_clock_style = "clean"

# Media controls in the Control Center. Disabled by default.
control_center_media = false

# A glass pill above the dock when the volume, the microphone, the brightness, Wi-Fi
# or Bluetooth changes, for example with the Fn keys. It takes the place of the pop-up
# that Windows shows.
show_hardware_osd = true

# Hides the Windows taskbar while Garast runs. A watchdog restores it.
hide_windows_taskbar = false

# Writes garast.log next to this file.
debug_log = false
"##;

/// A setting with a fixed set of values, each with its name in the file.
pub trait Choice: Copy + PartialEq + 'static {
    const NAMES: &'static [(&'static str, Self)];

    fn as_str(self) -> &'static str {
        let mut names = Self::NAMES.iter();
        names.find(|(_, v)| *v == self).map_or("", |(name, _)| name)
    }

    fn parse(text: &str) -> Option<Self> {
        let mut names = Self::NAMES.iter();
        names.find(|(name, _)| *name == text).map(|(_, v)| *v)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VisibilityMode {
    #[default]
    DodgeActive,
    AutoHide,
    AlwaysVisible,
}

impl Choice for VisibilityMode {
    const NAMES: &'static [(&'static str, Self)] = &[
        ("dodge_active", Self::DodgeActive),
        ("auto_hide", Self::AutoHide),
        ("always_visible", Self::AlwaysVisible),
    ];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NetStyle {
    #[default]
    Stacked,
    Compact,
    PopoverOnly,
}
impl Choice for NetStyle {
    const NAMES: &'static [(&'static str, Self)] = &[
        ("stacked", Self::Stacked),
        ("compact", Self::Compact),
        ("popover_only", Self::PopoverOnly),
    ];
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NetUnit {
    #[default]
    Bytes,
    Bits,
}
impl Choice for NetUnit {
    const NAMES: &'static [(&'static str, Self)] = &[("bytes", Self::Bytes), ("bits", Self::Bits)];
}

/// The color of text and symbols on the glass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextColorMode {
    #[default]
    Auto,
    Dark,
    Light,
}

impl Choice for TextColorMode {
    const NAMES: &'static [(&'static str, Self)] = &[
        ("auto", Self::Auto),
        ("dark", Self::Dark),
        ("light", Self::Light),
    ];
}

/// Where the launcher searches the web, if the user chooses that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WebSearch {
    #[default]
    Google,
    Bing,
    DuckDuckGo,
    Off,
}

impl Choice for WebSearch {
    const NAMES: &'static [(&'static str, Self)] = &[
        ("google", Self::Google),
        ("bing", Self::Bing),
        ("duckduckgo", Self::DuckDuckGo),
        ("off", Self::Off),
    ];
}

impl WebSearch {
    /// The address of the results for `query`.
    pub fn url(self, query: &str) -> Option<String> {
        let mut url = match self {
            Self::Google => "https://www.google.com/search?q=",
            Self::Bing => "https://www.bing.com/search?q=",
            Self::DuckDuckGo => "https://duckduckgo.com/?q=",
            Self::Off => return None,
        }
        .to_owned();
        for byte in query.bytes() {
            if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
                url.push(byte.into());
            } else {
                url.push_str(&format!("%{byte:02X}"));
            }
        }
        Some(url)
    }
}

/// Horizontal alignment of Control Center and Calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelAlignment {
    #[default]
    Centered,
    Follow,
}

impl Choice for PanelAlignment {
    const NAMES: &'static [(&'static str, Self)] =
        &[("centered", Self::Centered), ("follow", Self::Follow)];
}

/// Where the Mini Control & Status Island is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlPillStyle {
    /// The right end of the dock, behind a divider.
    #[default]
    Attached,
    /// A pill of its own, right of the dock.
    Detached,
}

impl Choice for ControlPillStyle {
    const NAMES: &'static [(&'static str, Self)] =
        &[("attached", Self::Attached), ("detached", Self::Detached)];
}

/// How the clock looks, on the dock and in the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClockStyle {
    /// Large text.
    #[default]
    Clean,
    /// A matrix of dots.
    Pixel,
    /// A card for the hour and one for the minute.
    Flip,
}

impl Choice for ClockStyle {
    const NAMES: &'static [(&'static str, Self)] = &[
        ("clean", Self::Clean),
        ("pixel", Self::Pixel),
        ("flip", Self::Flip),
    ];
}

impl ClockStyle {
    /// The one that the button beside the clock turns to.
    pub fn next(self) -> Self {
        match self {
            Self::Clean => Self::Pixel,
            Self::Pixel => Self::Flip,
            Self::Flip => Self::Clean,
        }
    }
}

/// Reads a color like `#121218`.
pub fn parse_rgb(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

pub fn format_rgb(rgb: u32) -> String {
    format!("#{:06X}", rgb & 0xFF_FFFF)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub scale: f32,
    pub bottom_margin_dip: f32,
    pub top_clearance_dip: f32,
    pub excluded_apps: Vec<String>,
    pub visibility_mode: VisibilityMode,
    pub magnification_enabled: bool,
    pub magnification_scale: f32,
    pub minimize_animation: bool,
    pub glass_opacity: f32,
    pub glass_blur_dip: f32,
    /// `0xRRGGBB`.
    pub glass_tint_rgb: u32,
    pub text_color_mode: TextColorMode,
    /// Matters only with `TextColorMode::Auto`.
    pub adaptive_auto_contrast: bool,
    pub dock_audio_wave: bool,
    pub enable_launcher: bool,
    pub launcher_hotkey: String,
    pub launcher_web_search: WebSearch,
    pub launcher_search_files: bool,
    pub power_menu_hotkey: String,
    pub project_hotkey: String,
    pub overview_hotkey: String,
    pub enable_clipboard_history: bool,
    pub clipboard_hotkey: String,
    pub clipboard_auto_paste: bool,
    pub intercept_win_key: bool,
    pub replace_alt_tab: bool,
    pub dock_layout: Vec<crate::core::dock_layout_config::DockModuleToken>,
    pub smooth_animations: bool,
    pub panel_alignment: PanelAlignment,
    pub control_pill_style: ControlPillStyle,
    pub show_tray_button: bool,
    pub enable_control_center: bool,
    pub show_dock_net_speed: bool,
    pub net_speed_style: NetStyle,
    pub net_speed_unit: NetUnit,
    pub net_speed_dim_idle: bool,
    pub show_dock_battery: bool,
    pub dock_battery_percent: bool,
    pub show_clock: bool,
    pub clock_24h: bool,
    pub show_dock_date: bool,
    pub calendar_clock_style: ClockStyle,
    pub control_center_media: bool,
    pub show_hardware_osd: bool,
    pub hide_windows_taskbar: bool,
    pub debug_log: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            scale: 0.88,
            bottom_margin_dip: theme::DOCK_BOTTOM_MARGIN,
            top_clearance_dip: 24.,
            excluded_apps: Vec::new(),
            visibility_mode: VisibilityMode::default(),
            magnification_enabled: true,
            magnification_scale: 1.32,
            minimize_animation: true,
            glass_opacity: theme::GLASS_TINT_DARK.a,
            glass_blur_dip: theme::BACKDROP_BLUR,
            glass_tint_rgb: theme::GLASS_TINT_RGB,
            text_color_mode: TextColorMode::default(),
            adaptive_auto_contrast: true,
            dock_audio_wave: false,
            enable_launcher: true,
            launcher_hotkey: "Alt+Space".into(),
            launcher_web_search: WebSearch::default(),
            launcher_search_files: true,
            power_menu_hotkey: "Alt+X".into(),
            project_hotkey: "Alt+P".into(),
            overview_hotkey: "Alt+`".into(),
            enable_clipboard_history: true,
            clipboard_hotkey: "Alt+V".into(),
            clipboard_auto_paste: true,
            intercept_win_key: false,
            replace_alt_tab: false,
            dock_layout: crate::core::dock_layout_config::DEFAULT.to_vec(),
            smooth_animations: true,
            panel_alignment: PanelAlignment::default(),
            control_pill_style: ControlPillStyle::default(),
            show_tray_button: true,
            enable_control_center: true,
            show_dock_net_speed: true,
            net_speed_style: NetStyle::Stacked,
            net_speed_unit: NetUnit::Bytes,
            net_speed_dim_idle: true,
            show_dock_battery: true,
            dock_battery_percent: false,
            show_clock: true,
            clock_24h: true,
            show_dock_date: true,
            calendar_clock_style: ClockStyle::default(),
            control_center_media: false,
            show_hardware_osd: true,
            hide_windows_taskbar: false,
            debug_log: false,
        }
    }
}

/// Exclusions are executable names, including the extension, never substrings or paths.
pub fn excluded(names: &[String], program: &str) -> bool {
    if names.is_empty() {
        return false;
    }
    let name = program
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    !name.is_empty() && names.iter().any(|n| n.trim().to_lowercase() == name)
}

impl Config {
    /// Parses `text`. A key with a wrong type or an unknown value falls back to
    /// its own default, so that one typo does not reset the whole file.
    pub fn parse(text: &str) -> Result<Self, String> {
        fn choice<T: Choice>(text: Option<&str>, default: T) -> T {
            text.and_then(T::parse).unwrap_or(default)
        }
        let table: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let defaults = Self::default();
        let number = |key: &str, default: f32, min: f32, max: f32| {
            let value = match table.get(key) {
                Some(toml::Value::Float(v)) => *v as f32,
                Some(toml::Value::Integer(v)) => *v as f32,
                _ => default,
            };
            if value.is_finite() {
                value.clamp(min, max)
            } else {
                default
            }
        };
        let flag = |key: &str, default: bool| {
            table
                .get(key)
                .and_then(toml::Value::as_bool)
                .unwrap_or(default)
        };
        let string = |key: &str| table.get(key).and_then(toml::Value::as_str);
        let text = |key: &str, default: String| string(key).map_or(default, str::to_owned);
        let dock_layout = crate::core::dock_layout_config::parse(
            table
                .get("dock_layout")
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(toml::Value::as_str),
        );
        // Explicit boundaries own the picker. The legacy style still applies
        // to omitted layouts and to the unchanged template.
        let control_pill_style = if dock_layout == crate::core::dock_layout_config::DEFAULT {
            choice(string("control_pill_style"), defaults.control_pill_style)
        } else if dock_layout.contains(&crate::core::dock_layout_config::DockModuleToken::Gap) {
            ControlPillStyle::Detached
        } else {
            ControlPillStyle::Attached
        };
        Ok(Self {
            scale: number("scale", defaults.scale, 0.70, 1.40),
            top_clearance_dip: number("top_clearance_dip", defaults.top_clearance_dip, 0., 300.),
            excluded_apps: table
                .get("excluded_apps")
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(toml::Value::as_str)
                .map(str::to_owned)
                .collect(),
            bottom_margin_dip: number("bottom_margin_dip", defaults.bottom_margin_dip, 0.0, 24.0),
            visibility_mode: choice(string("visibility_mode"), defaults.visibility_mode),
            magnification_enabled: flag("magnification_enabled", defaults.magnification_enabled),
            magnification_scale: number(
                "magnification_scale",
                defaults.magnification_scale,
                1.0,
                1.6,
            ),
            minimize_animation: flag("minimize_animation", defaults.minimize_animation),
            glass_opacity: number("glass_opacity", defaults.glass_opacity, 0.0, 0.85),
            glass_blur_dip: number("glass_blur_dip", defaults.glass_blur_dip, 2.0, 8.0),
            glass_tint_rgb: string("glass_tint_rgb")
                .and_then(parse_rgb)
                .unwrap_or(defaults.glass_tint_rgb),
            text_color_mode: choice(string("text_color_mode"), defaults.text_color_mode),
            adaptive_auto_contrast: flag("adaptive_auto_contrast", defaults.adaptive_auto_contrast),
            dock_audio_wave: flag("dock_audio_wave", defaults.dock_audio_wave),
            enable_launcher: flag("enable_launcher", defaults.enable_launcher),
            launcher_hotkey: text("launcher_hotkey", defaults.launcher_hotkey),
            launcher_web_search: choice(
                string("launcher_web_search"),
                defaults.launcher_web_search,
            ),
            launcher_search_files: flag("launcher_search_files", defaults.launcher_search_files),
            power_menu_hotkey: text("power_menu_hotkey", defaults.power_menu_hotkey),
            project_hotkey: text("project_hotkey", defaults.project_hotkey),
            overview_hotkey: text("overview_hotkey", defaults.overview_hotkey),
            enable_clipboard_history: flag(
                "enable_clipboard_history",
                defaults.enable_clipboard_history,
            ),
            clipboard_hotkey: text("clipboard_hotkey", defaults.clipboard_hotkey),
            clipboard_auto_paste: flag("clipboard_auto_paste", defaults.clipboard_auto_paste),
            intercept_win_key: flag("intercept_win_key", defaults.intercept_win_key),
            replace_alt_tab: flag("replace_alt_tab", defaults.replace_alt_tab),
            dock_layout,
            smooth_animations: flag("smooth_animations", true),
            panel_alignment: choice(string("panel_alignment"), defaults.panel_alignment),
            control_pill_style,
            show_tray_button: flag("show_tray_button", defaults.show_tray_button),
            enable_control_center: flag("enable_control_center", defaults.enable_control_center),
            show_dock_net_speed: flag("show_dock_net_speed", defaults.show_dock_net_speed),
            net_speed_style: choice(string("net_speed_style"), defaults.net_speed_style),
            net_speed_unit: choice(string("net_speed_unit"), defaults.net_speed_unit),
            net_speed_dim_idle: flag("net_speed_dim_idle", defaults.net_speed_dim_idle),
            show_dock_battery: flag("show_dock_battery", defaults.show_dock_battery),
            dock_battery_percent: flag("dock_battery_percent", defaults.dock_battery_percent),
            show_clock: flag("show_clock", defaults.show_clock),
            clock_24h: flag("clock_24h", defaults.clock_24h),
            show_dock_date: flag("show_dock_date", defaults.show_dock_date),
            calendar_clock_style: choice(
                string("calendar_clock_style"),
                defaults.calendar_clock_style,
            ),
            control_center_media: flag("control_center_media", defaults.control_center_media),
            show_hardware_osd: flag("show_hardware_osd", defaults.show_hardware_osd),
            hide_windows_taskbar: flag("hide_windows_taskbar", defaults.hide_windows_taskbar),
            debug_log: flag("debug_log", defaults.debug_log),
        })
    }

    /// Every key with its value, as they are written in the file.
    pub fn entries(&self) -> Vec<(&'static str, String)> {
        fn number(value: f32) -> String {
            let text = format!("{value:.3}");
            let digits = text.trim_end_matches('0');
            let zero = if digits.ends_with('.') { "0" } else { "" };
            format!("{digits}{zero}")
        }
        let text = |text: &str| toml::Value::from(text).to_string();
        let flag = |flag: bool| flag.to_string();
        vec![
            ("scale", number(self.scale)),
            ("top_clearance_dip", number(self.top_clearance_dip)),
            (
                "excluded_apps",
                toml::Value::Array(
                    self.excluded_apps
                        .iter()
                        .map(|s| toml::Value::from(s.as_str()))
                        .collect(),
                )
                .to_string(),
            ),
            ("bottom_margin_dip", number(self.bottom_margin_dip)),
            ("visibility_mode", text(self.visibility_mode.as_str())),
            ("magnification_enabled", flag(self.magnification_enabled)),
            ("magnification_scale", number(self.magnification_scale)),
            ("minimize_animation", flag(self.minimize_animation)),
            ("glass_opacity", number(self.glass_opacity)),
            ("glass_blur_dip", number(self.glass_blur_dip)),
            ("glass_tint_rgb", text(&format_rgb(self.glass_tint_rgb))),
            ("text_color_mode", text(self.text_color_mode.as_str())),
            ("adaptive_auto_contrast", flag(self.adaptive_auto_contrast)),
            ("dock_audio_wave", flag(self.dock_audio_wave)),
            ("enable_launcher", flag(self.enable_launcher)),
            ("launcher_hotkey", text(&self.launcher_hotkey)),
            (
                "launcher_web_search",
                text(self.launcher_web_search.as_str()),
            ),
            ("launcher_search_files", flag(self.launcher_search_files)),
            ("power_menu_hotkey", text(&self.power_menu_hotkey)),
            ("project_hotkey", text(&self.project_hotkey)),
            ("overview_hotkey", text(&self.overview_hotkey)),
            (
                "enable_clipboard_history",
                flag(self.enable_clipboard_history),
            ),
            ("clipboard_hotkey", text(&self.clipboard_hotkey)),
            ("clipboard_auto_paste", flag(self.clipboard_auto_paste)),
            ("intercept_win_key", flag(self.intercept_win_key)),
            ("replace_alt_tab", flag(self.replace_alt_tab)),
            (
                "dock_layout",
                toml::Value::Array(
                    self.dock_layout
                        .iter()
                        .map(|t| toml::Value::from(t.key()))
                        .collect(),
                )
                .to_string(),
            ),
            ("smooth_animations", flag(self.smooth_animations)),
            ("panel_alignment", text(self.panel_alignment.as_str())),
            ("control_pill_style", text(self.control_pill_style.as_str())),
            ("show_tray_button", flag(self.show_tray_button)),
            ("enable_control_center", flag(self.enable_control_center)),
            ("show_dock_net_speed", flag(self.show_dock_net_speed)),
            ("net_speed_style", text(self.net_speed_style.as_str())),
            ("net_speed_unit", text(self.net_speed_unit.as_str())),
            ("net_speed_dim_idle", flag(self.net_speed_dim_idle)),
            ("show_dock_battery", flag(self.show_dock_battery)),
            ("dock_battery_percent", flag(self.dock_battery_percent)),
            ("show_clock", flag(self.show_clock)),
            ("clock_24h", flag(self.clock_24h)),
            ("show_dock_date", flag(self.show_dock_date)),
            (
                "calendar_clock_style",
                text(self.calendar_clock_style.as_str()),
            ),
            ("control_center_media", flag(self.control_center_media)),
            ("show_hardware_osd", flag(self.show_hardware_osd)),
            ("hide_windows_taskbar", flag(self.hide_windows_taskbar)),
            ("debug_log", flag(self.debug_log)),
        ]
    }

    /// What has to be written into a file that has the settings `before`.
    pub fn changes_since(&self, before: &Self) -> Vec<(&'static str, String)> {
        let both = self.entries().into_iter().zip(before.entries());
        both.filter(|(new, old)| new != old)
            .map(|(new, _)| new)
            .collect()
    }

    pub fn load(path: &Path) -> Self {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    tracing::warn!(%error, "config.toml is unreadable, using defaults");
                }
                return Self::default();
            }
        };
        Self::parse(text.trim_start_matches('\u{feff}')).unwrap_or_else(|error| {
            tracing::warn!(%error, "config.toml is invalid, using defaults");
            Self::default()
        })
    }
}

/// Returns `text` with the top-level `key` set to `value`, or `None` when the
/// file cannot be edited without risking the user's content.
pub fn set_key(text: &str, key: &str, value: &str) -> Option<String> {
    let before: toml::Table = text.parse().ok()?;
    let expected = format!("{key} = {value}").parse::<toml::Table>().ok()?;

    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let table_start = lines
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .unwrap_or(lines.len());
    let existing = lines[..table_start].iter().position(|line| {
        line.trim_start()
            .strip_prefix(key)
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    });
    match existing {
        Some(index) => {
            let comment = trailing_comment(&lines[index]).unwrap_or_default();
            lines[index] = format!("{key} = {value}{comment}");
        }
        None => lines.insert(table_start, format!("{key} = {value}")),
    }
    let edited = lines.join(newline) + newline;

    // Accept the edit only if it changed exactly the requested key.
    let mut wanted = before;
    wanted.insert(key.to_owned(), expected[key].clone());
    (edited.parse::<toml::Table>().ok()? == wanted).then_some(edited)
}

/// The whitespace and `# comment` that end `line`, ignoring `#` inside strings.
fn trailing_comment(line: &str) -> Option<&str> {
    let mut quote = None;
    for (index, ch) in line.char_indices() {
        match (quote, ch) {
            (None, '"' | '\'') => quote = Some(ch),
            (Some(open), _) if open == ch => quote = None,
            (None, '#') => {
                let start = line[..index].trim_end().len();
                return Some(&line[start..]);
            }
            _ => {}
        }
    }
    None
}

/// Stores some keys in the user's file with a single write, keeping its comments.
/// Returns `false` when the file is corrupted, in which case it is left as it is.
pub fn persist_keys(path: &Path, changes: &[(&str, String)]) -> io::Result<bool> {
    if changes.is_empty() {
        return Ok(true);
    }
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            ensure_exists(path)?;
            fs::read_to_string(path)?
        }
        Err(error) => return Err(error),
    };
    let edit = |text: String, (key, value): &(&str, String)| set_key(&text, key, value);
    let Some(edited) = changes.iter().try_fold(text, edit) else {
        return Ok(false);
    };
    write_atomic(path, edited.as_bytes())?;
    Ok(true)
}

/// Creates a commented template. An existing file is never touched.
pub fn ensure_exists(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut file) => file.write_all(TEMPLATE.as_bytes()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

/// Writes through a sibling `.tmp` file so readers never see a partial file.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut file = File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path)
}

pub fn data_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|root| PathBuf::from(root).join(DATA_DIR_NAME))
}

#[cfg(test)]
mod tests {
    #[test]
    fn clearance_and_exclusions_survive_unknown_keys() {
        let defaults = Config::default();
        assert_eq!(defaults.top_clearance_dip, 24.);
        assert!(defaults.excluded_apps.is_empty());
        let config=Config::parse("unused_legacy_key=1\ntop_clearance_dip=350\nexcluded_apps=['Example-overlay.EXE','Two.exe']").unwrap();
        assert_eq!(config.top_clearance_dip, 300.);
        assert_eq!(
            Config::parse("top_clearance_dip=-3")
                .unwrap()
                .top_clearance_dip,
            0.
        );
        assert!(excluded(
            &config.excluded_apps,
            r"C:\Bin\example-overlay.exe"
        ));
        assert!(!excluded(&config.excluded_apps, "example-overlay.exe.bak"));
        let text = config
            .entries()
            .iter()
            .map(|(k, v)| format!("{k} = {v}\n"))
            .collect::<String>();
        assert_eq!(Config::parse(&text).unwrap(), config);
    }

    use super::*;

    #[test]
    fn missing_file_yields_defaults_and_creates_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        assert_eq!(Config::load(&path), Config::default());
        assert!(!path.exists());
    }

    #[test]
    fn corrupted_file_yields_defaults_without_clobbering() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let broken = "scale = = 1.2\n# my notes\n";
        fs::write(&path, broken).unwrap();
        assert_eq!(Config::load(&path), Config::default());
        let changes = every_key().changes_since(&Config::default());
        assert!(!persist_keys(&path, &changes).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);
    }

    /// Every key with a value that is not its default.
    const EVERY_KEY: &str = r##"
scale = 1.2
bottom_margin_dip = 12
top_clearance_dip = 150
excluded_apps = ["example-overlay.exe"]
visibility_mode = "auto_hide"
magnification_enabled = false
magnification_scale = 1.3
glass_opacity = 0.5
glass_blur_dip = 5.5
glass_tint_rgb = "#F2F3f7"
text_color_mode = "dark"
adaptive_auto_contrast = false
enable_launcher = false
launcher_hotkey = "Ctrl+Alt+K"
launcher_web_search = "duckduckgo"
launcher_search_files = false
power_menu_hotkey = "Ctrl+Shift+X"
project_hotkey = ""
enable_clipboard_history = false
clipboard_hotkey = "Ctrl+Alt+V"
clipboard_auto_paste = false
overview_hotkey = "Ctrl+Alt+Space"
intercept_win_key = true
replace_alt_tab = true
minimize_animation = false
control_pill_style = "detached"
panel_alignment = "follow"
dock_layout = ["clock","gap","apps"]
smooth_animations = false
show_tray_button = false
enable_control_center = false
show_dock_net_speed = false
net_speed_style = "compact"
net_speed_unit = "bits"
net_speed_dim_idle = false
show_dock_battery = false
dock_battery_percent = true
show_clock = false
clock_24h = false
show_dock_date = false
calendar_clock_style = "flip"
control_center_media = true
dock_audio_wave = true
show_hardware_osd = false
hide_windows_taskbar = true
debug_log = true
"##;

    fn every_key() -> Config {
        Config {
            scale: 1.2,
            bottom_margin_dip: 12.0,
            top_clearance_dip: 150.,
            excluded_apps: vec!["example-overlay.exe".into()],
            visibility_mode: VisibilityMode::AutoHide,
            magnification_enabled: false,
            magnification_scale: 1.3,
            glass_opacity: 0.5,
            glass_blur_dip: 5.5,
            glass_tint_rgb: 0xF2F3F7,
            text_color_mode: TextColorMode::Dark,
            adaptive_auto_contrast: false,
            enable_launcher: false,
            launcher_hotkey: "Ctrl+Alt+K".into(),
            launcher_web_search: WebSearch::DuckDuckGo,
            launcher_search_files: false,
            power_menu_hotkey: "Ctrl+Shift+X".into(),
            project_hotkey: String::new(),
            enable_clipboard_history: false,
            clipboard_hotkey: "Ctrl+Alt+V".into(),
            clipboard_auto_paste: false,
            overview_hotkey: "Ctrl+Alt+Space".into(),
            intercept_win_key: true,
            replace_alt_tab: true,
            minimize_animation: false,
            dock_layout: crate::core::dock_layout_config::parse(
                ["clock", "gap", "apps"].into_iter(),
            ),
            smooth_animations: false,
            panel_alignment: PanelAlignment::Follow,
            control_pill_style: ControlPillStyle::Detached,
            show_tray_button: false,
            enable_control_center: false,
            show_dock_net_speed: false,
            net_speed_style: NetStyle::Compact,
            net_speed_unit: NetUnit::Bits,
            net_speed_dim_idle: false,
            show_dock_battery: false,
            dock_battery_percent: true,
            show_clock: false,
            clock_24h: false,
            show_dock_date: false,
            calendar_clock_style: ClockStyle::Flip,
            control_center_media: true,
            dock_audio_wave: true,
            show_hardware_osd: false,
            hide_windows_taskbar: true,
            debug_log: true,
        }
    }

    #[test]
    fn reads_every_documented_key() {
        assert_eq!(Config::parse(EVERY_KEY).unwrap(), every_key());
    }

    /// A key that only exists in the parser cannot be discovered by anyone.
    #[test]
    fn the_template_documents_every_key() {
        let template: toml::Table = TEMPLATE.parse().unwrap();
        let known: toml::Table = EVERY_KEY.parse().unwrap();
        let mut keys: Vec<_> = template.keys().collect();
        let mut expected: Vec<_> = known.keys().collect();
        keys.sort();
        expected.sort();
        assert_eq!(keys, expected);
        assert_eq!(Config::parse(TEMPLATE).unwrap(), Config::default());
    }

    #[test]
    fn the_phase_2_defaults_are_the_documented_ones() {
        let config = Config::default();
        assert_eq!(config.scale, 0.88);
        assert_eq!(config.magnification_scale, 1.32);
        assert_eq!(config.glass_opacity, 0.06);
        assert_eq!(config.bottom_margin_dip, 6.0);
        assert_eq!(config.glass_blur_dip, 3.5);
        assert_eq!(config.glass_tint_rgb, 0x121218);
        assert_eq!(config.text_color_mode, TextColorMode::Auto);
        assert!(config.adaptive_auto_contrast);
        assert_eq!(config.control_pill_style, ControlPillStyle::Attached);
        assert!(config.enable_control_center && config.enable_launcher);
        assert!(config.show_tray_button && config.show_clock && config.clock_24h);
        assert!(config.show_dock_date);
        assert!(config.show_dock_battery && !config.dock_battery_percent);
        assert_eq!(config.calendar_clock_style, ClockStyle::Clean);
        assert!(!config.control_center_media);
        assert!(!config.dock_audio_wave, "nobody asked for a wave");
        assert!(config.show_hardware_osd);
        assert_eq!(config.launcher_hotkey, "Alt+Space");
        assert_eq!(config.launcher_web_search, WebSearch::Google);
        assert!(config.launcher_search_files);
        assert!(!config.intercept_win_key, "nobody asked for a hook");
        assert!(!config.replace_alt_tab, "nor for this one");
        assert_eq!(config.overview_hotkey, "Alt+`");
        assert!(config.minimize_animation);
        assert_eq!(config.power_menu_hotkey, "Alt+X");
        assert_eq!(config.project_hotkey, "Alt+P");
        assert!(config.enable_clipboard_history);
        assert_eq!(config.clipboard_hotkey, "Alt+V");
        assert!(config.clipboard_auto_paste);
    }

    /// The file that Phase 1 created, with a key that has no use any more.
    #[test]
    fn a_phase_1_file_keeps_its_values_and_gets_the_new_defaults() {
        let phase_1 = r#"# Garast settings. Use "Reload Config" in the tray menu after editing.
scale = 1.1
visibility_mode = "always_visible"
magnification_enabled = true
magnification_scale = 1.5
glass_opacity = 0.2
hide_windows_taskbar = true
# A key from an old configuration.
legacy_center_gap_dip = 340.0
debug_log = true
"#;
        let expected = Config {
            scale: 1.1,
            visibility_mode: VisibilityMode::AlwaysVisible,
            magnification_scale: 1.5,
            glass_opacity: 0.2,
            hide_windows_taskbar: true,
            debug_log: true,
            ..Config::default()
        };
        assert_eq!(Config::parse(phase_1).unwrap(), expected);
        let edited = set_key(phase_1, "bottom_margin_dip", "8.0").unwrap();
        assert!(edited.starts_with(phase_1.trim_end()), "nothing is lost");
        assert_eq!(Config::parse(&edited).unwrap().bottom_margin_dip, 8.0);
    }

    #[test]
    fn a_tint_needs_a_hash_and_six_hex_digits() {
        assert_eq!(parse_rgb("#121218"), Some(0x121218));
        assert_eq!(parse_rgb("#FfFfFf"), Some(0xFFFFFF));
        assert_eq!(parse_rgb("#000000"), Some(0));
        for wrong in [
            "", "#", "121218", "#12121", "#1212188", "#fff", "#12121G", "#+12121", "# 12121",
            "#ééé", "red",
        ] {
            assert_eq!(parse_rgb(wrong), None, "{wrong:?}");
            let text = format!("glass_tint_rgb = \"{wrong}\"");
            assert_eq!(Config::parse(&text).unwrap(), Config::default());
        }
        let number = Config::parse("glass_tint_rgb = 1184280").unwrap();
        assert_eq!(number.glass_tint_rgb, Config::default().glass_tint_rgb);
        for rgb in [0, 0x121218, 0xFFFFFF, 0x0000FF] {
            assert_eq!(parse_rgb(&format_rgb(rgb)), Some(rgb));
        }
    }

    #[test]
    fn clamps_out_of_range_and_non_finite_numbers() {
        let all = |value: &str| {
            let keys = [
                "scale",
                "magnification_scale",
                "glass_opacity",
                "glass_blur_dip",
                "bottom_margin_dip",
            ];
            let text: String = keys.iter().map(|k| format!("{k} = {value}\n")).collect();
            let config = Config::parse(&text).unwrap();
            [
                config.scale,
                config.magnification_scale,
                config.glass_opacity,
                config.glass_blur_dip,
                config.bottom_margin_dip,
            ]
        };
        assert_eq!(all("99999"), [1.4, 1.6, 0.85, 8.0, 24.0]);
        assert_eq!(all("-5.0"), [0.7, 1.0, 0.0, 2.0, 0.0]);
        for text in ["nan", "inf", "-inf", "\"6\"", "true"] {
            assert_eq!(all(text), [0.88, 1.32, 0.06, 3.5, 6.0], "{text}");
        }
    }

    #[test]
    fn one_bad_value_only_resets_that_key() {
        let config = Config::parse(
            r#"
scale = 1.25
visibility_mode = "sideways"
debug_log = "yes"
text_color_mode = "Dark"
control_pill_style = 1
enable_launcher = "no"
launcher_hotkey = false
launcher_web_search = "altavista"
power_menu_hotkey = 7
project_hotkey = []
enable_clipboard_history = "no"
clipboard_hotkey = 1.5
clipboard_auto_paste = "sometimes"
show_clock = 1
clock_24h = "24"
show_dock_date = "short"
show_dock_battery = "always"
dock_battery_percent = 100
calendar_clock_style = "sundial"
"#,
        )
        .unwrap();
        let expected = Config {
            scale: 1.25,
            ..Config::default()
        };
        assert_eq!(config, expected);
    }

    #[test]
    fn every_choice_round_trips() {
        fn check<T: Choice + std::fmt::Debug>(count: usize) {
            assert_eq!(T::NAMES.len(), count);
            for (name, value) in T::NAMES {
                assert_eq!(value.as_str(), *name);
                assert_eq!(T::parse(name), Some(*value));
            }
            assert_eq!(T::parse("nope"), None);
            assert_eq!(T::parse(""), None);
        }
        check::<VisibilityMode>(3);
        check::<TextColorMode>(3);
        check::<ControlPillStyle>(2);
        check::<PanelAlignment>(2);
        check::<WebSearch>(4);
        check::<ClockStyle>(3);
    }

    /// The button beside the clock shows all of them, one after the other.
    #[test]
    fn the_clock_styles_go_round() {
        let mut seen = vec![ClockStyle::default()];
        while seen.len() < 4 {
            seen.push(seen[seen.len() - 1].next());
        }
        let (first, last) = (ClockStyle::Clean, ClockStyle::Flip);
        assert_eq!(seen, [first, ClockStyle::Pixel, last, first]);
    }

    #[test]
    fn a_web_search_carries_the_text_and_nothing_else() {
        let url = |text| WebSearch::Google.url(text);
        let expected = |query| Some(format!("https://www.google.com/search?q={query}"));
        assert_eq!(url("rust"), expected("rust"));
        assert_eq!(url("a b"), expected("a%20b"));
        // Characters with a meaning in an address, or in a command line.
        let special = "1+1=2&x#y?z/%\"'<>|^";
        let encoded = "1%2B1%3D2%26x%23y%3Fz%2F%25%22%27%3C%3E%7C%5E";
        assert_eq!(url(special), expected(encoded));
        assert_eq!(url("C++ \u{fc}ber"), expected("C%2B%2B%20%C3%BCber"));
        assert_eq!(url("-_.~"), expected("-_.~"));
        for (engine, start) in [
            (WebSearch::Bing, "https://www.bing.com/search?q=x"),
            (WebSearch::DuckDuckGo, "https://duckduckgo.com/?q=x"),
        ] {
            assert_eq!(engine.url("x").as_deref(), Some(start));
        }
        assert_eq!(WebSearch::Off.url("x"), None);
    }

    fn comments(text: &str) -> Vec<&str> {
        text.lines().filter(|line| line.contains('#')).collect()
    }

    /// What the settings window does: store one value after the other, or all of
    /// them together.
    #[test]
    fn every_key_survives_being_stored() {
        for at_once in [1, 3, 100] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("config.toml");
            let changes = every_key().changes_since(&Config::default());
            for part in changes.chunks(at_once) {
                assert!(persist_keys(&path, part).unwrap());
            }
            assert_eq!(Config::load(&path), every_key());
            let text = fs::read_to_string(&path).unwrap();
            assert_eq!(comments(&text).len(), comments(TEMPLATE).len());
            let left: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();
            assert_eq!(left.len(), 1, "no temporary file is left");
        }
    }

    #[test]
    fn all_settings_are_written_as_they_are_read() {
        let odd = Config {
            launcher_hotkey: "a \"b\" \\ # \u{e4}".into(),
            power_menu_hotkey: "line\nbreak".into(),
            ..every_key()
        };
        let known: toml::Table = EVERY_KEY.parse().unwrap();
        for config in [Config::default(), every_key(), odd] {
            let entries = config.entries();
            let lines = entries
                .iter()
                .map(|(key, value)| format!("{key} = {value}\n"));
            assert_eq!(Config::parse(&lines.collect::<String>()).unwrap(), config);
            let keys: Vec<_> = entries.iter().map(|(key, _)| *key).collect();
            assert_eq!(keys.len(), known.len());
            assert!(keys.iter().all(|key| known.contains_key(*key)));
        }
    }

    #[test]
    fn numbers_are_written_as_people_write_them() {
        for (value, text) in [
            (0.06, "0.06"),
            (0.5, "0.5"),
            (0.0, "0.0"),
            (0.85, "0.85"),
            (0.085, "0.085"),
            (0.1 + 0.08, "0.18"),
        ] {
            let config = Config {
                glass_opacity: value,
                ..Config::default()
            };
            let entries = config.entries();
            let entry = entries.iter().find(|(key, _)| *key == "glass_opacity");
            assert_eq!(entry.unwrap().1, text);
        }
    }

    #[test]
    fn only_what_has_changed_is_written() {
        let before = Config::default();
        assert_eq!(before.changes_since(&before), []);
        let after = Config {
            glass_blur_dip: 4.5,
            glass_tint_rgb: 0xFFFFFF,
            text_color_mode: TextColorMode::Dark,
            // Less than what is written makes no difference.
            scale: before.scale + 0.000_01,
            ..before.clone()
        };
        let changes = after.changes_since(&before);
        let expected = [
            ("glass_blur_dip", "4.5"),
            ("glass_tint_rgb", "\"#FFFFFF\""),
            ("text_color_mode", "\"dark\""),
        ];
        assert_eq!(
            changes,
            expected.map(|(key, value)| (key, value.to_owned()))
        );
    }

    /// Someone may have edited the file since it was read.
    #[test]
    fn storing_leaves_everything_else_in_the_file_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let text = "# mine\r\nscale = 1.1 # big\r\nunknown = [1, 2]\r\nglass_opacity=0.1# clear\r\n\r\n[later]\r\nscale = 3\r\n";
        fs::write(&path, text).unwrap();
        let after = Config {
            glass_opacity: 0.28,
            show_clock: false,
            ..Config::default()
        };
        assert!(persist_keys(&path, &after.changes_since(&Config::default())).unwrap());
        let edited = fs::read_to_string(&path).unwrap();
        let expected = "# mine\r\nscale = 1.1 # big\r\nunknown = [1, 2]\r\nglass_opacity = 0.28# clear\r\n\r\nshow_clock = false\r\n[later]\r\nscale = 3\r\n";
        assert_eq!(edited, expected);
        // Without a change, the file is not even touched.
        fs::remove_file(&path).unwrap();
        assert!(persist_keys(&path, &[]).unwrap());
        assert!(!path.exists());
    }

    #[test]
    fn set_key_preserves_comments_and_other_keys() {
        let text = "# mine\nscale = 1.1 # big\nvisibility_mode = \"dodge_active\"  # mode\n";
        let edited = set_key(text, "visibility_mode", "\"always_visible\"").unwrap();
        assert!(edited.contains("# mine\nscale = 1.1 # big\n"));
        assert!(edited.contains("visibility_mode = \"always_visible\"  # mode"));
        assert_eq!(
            Config::parse(&edited).unwrap().visibility_mode,
            VisibilityMode::AlwaysVisible
        );
    }

    #[test]
    fn set_key_inserts_missing_key_before_the_first_table() {
        let edited = set_key("scale = 1.1\n\n[future]\na = 1\n", "debug_log", "true").unwrap();
        assert!(Config::parse(&edited).unwrap().debug_log);
        assert!(edited.find("debug_log").unwrap() < edited.find("[future]").unwrap());
    }

    #[test]
    fn set_key_refuses_a_corrupted_document() {
        assert_eq!(set_key("scale = = 2", "debug_log", "true"), None);
    }

    #[test]
    fn ensure_exists_writes_a_parseable_template_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.toml");
        ensure_exists(&path).unwrap();
        assert_eq!(Config::load(&path), Config::default());
        fs::write(&path, "scale = 1.3").unwrap();
        ensure_exists(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "scale = 1.3");
    }
}

#[cfg(test)]
mod migration_tests {
    use super::*;

    #[test]
    fn migration_copies_only_state_and_keeps_encrypted_bytes_and_backup() {
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join(LEGACY_DATA_DIR_NAME);
        let dest = temp.path().join(DATA_DIR_NAME);
        fs::create_dir_all(old.join("clipboard_pins/sub")).unwrap();
        let files = [
            "config.toml",
            "dock.toml",
            "dock.json",
            "energy-saver.toml",
            "clipboard_pins.json",
            "clipboard_pins/sub/1.png",
        ];
        for name in files {
            fs::write(old.join(name), [0, 255, 8, 47]).unwrap();
        }
        let custom = "dock_layout=['clock','gap','apps']\n# keep this\n";
        fs::write(old.join("config.toml"), custom).unwrap();
        for name in [
            "rust-dock-watchdog.exe",
            "rust-dock.log",
            "other.log",
            "clipboard_pins/sub/trace.LOG",
            "clipboard_pins/test.exe",
            "other.toml",
        ] {
            fs::write(old.join(name), "ignored").unwrap();
        }
        migrate_legacy(temp.path()).unwrap();
        for name in files {
            assert_eq!(
                fs::read(old.join(name)).unwrap(),
                fs::read(dest.join(name)).unwrap()
            );
        }
        assert_eq!(
            fs::read_to_string(dest.join("config.toml")).unwrap(),
            custom
        );
        assert_eq!(
            Config::load(&dest.join("config.toml")).dock_layout[0],
            crate::core::dock_layout_config::DockModuleToken::Clock
        );
        for name in [
            "rust-dock-watchdog.exe",
            "rust-dock.log",
            "other.log",
            "clipboard_pins/sub/trace.LOG",
            "clipboard_pins/test.exe",
            "other.toml",
        ] {
            assert!(old.join(name).exists());
            assert!(!dest.join(name).exists());
        }
        fs::write(dest.join("config.toml"), "new").unwrap();
        fs::remove_file(dest.join("clipboard_pins.json")).unwrap();
        migrate_legacy(temp.path()).unwrap();
        assert_eq!(fs::read_to_string(dest.join("config.toml")).unwrap(), "new");
        assert!(!dest.join("clipboard_pins.json").exists());
    }

    #[test]
    fn migration_never_replaces_existing_profiles_or_resurrects_deleted_pins() {
        for marker in ["config.toml", "dock.toml", "dock.json"] {
            let root = tempfile::tempdir().unwrap();
            migrate_legacy(root.path()).unwrap();
            let dest = root.path().join(DATA_DIR_NAME);
            let old = root.path().join(LEGACY_DATA_DIR_NAME);
            assert!(!dest.exists());
            fs::create_dir(&old).unwrap();
            fs::create_dir(&dest).unwrap();
            fs::write(dest.join(marker), "existing").unwrap();
            fs::write(old.join(marker), "old").unwrap();
            fs::write(old.join("clipboard_pins.json"), "old").unwrap();
            migrate_legacy(root.path()).unwrap();
            assert_eq!(fs::read_to_string(dest.join(marker)).unwrap(), "existing");
            assert!(!dest.join("clipboard_pins.json").exists());
        }
        let root = tempfile::tempdir().unwrap();
        let dest = root.path().join(DATA_DIR_NAME);
        let old = root.path().join(LEGACY_DATA_DIR_NAME);
        fs::create_dir(&old).unwrap();
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join("energy-saver.toml"), "new").unwrap();
        fs::write(old.join("energy-saver.toml"), "old").unwrap();
        fs::write(old.join("clipboard_pins.json"), [1, 2]).unwrap();
        migrate_legacy(root.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dest.join("energy-saver.toml")).unwrap(),
            "new"
        );
        fs::remove_file(dest.join("clipboard_pins.json")).unwrap();
        migrate_legacy(root.path()).unwrap();
        assert!(!dest.join("clipboard_pins.json").exists());
    }

    #[test]
    fn migration_merges_an_incomplete_picture_folder_without_overwriting_files() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join(LEGACY_DATA_DIR_NAME);
        let dest = temp.path().join(DATA_DIR_NAME);
        for folder in [&source, &dest] {
            fs::create_dir_all(folder.join("clipboard_pins/sub")).unwrap();
        }
        fs::write(source.join("clipboard_pins.json"), "encrypted list").unwrap();
        fs::write(source.join("clipboard_pins/sub/image.png"), [42, 0, 255]).unwrap();
        fs::write(source.join("clipboard_pins/current.png"), "backup").unwrap();
        fs::write(dest.join("clipboard_pins/current.png"), "latest").unwrap();
        migrate_legacy(temp.path()).unwrap();
        assert_eq!(
            fs::read(dest.join("clipboard_pins/sub/image.png")).unwrap(),
            [42, 0, 255]
        );
        assert_eq!(
            fs::read(dest.join("clipboard_pins/current.png")).unwrap(),
            b"latest"
        );
    }

    #[test]
    fn migration_resumes_an_interrupted_merge_but_preserves_new_pins() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join(LEGACY_DATA_DIR_NAME);
        let dest = temp.path().join(DATA_DIR_NAME);
        fs::create_dir_all(source.join("clipboard_pins")).unwrap();
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join(".profile-importing"), []).unwrap();
        fs::write(dest.join("dock.json"), "current").unwrap();
        fs::write(source.join("dock.json"), "previous").unwrap();
        fs::write(source.join("config.toml"), "scale = 1.15").unwrap();
        fs::write(dest.join("clipboard_pins.json"), "new").unwrap();
        fs::write(source.join("clipboard_pins.json"), "old").unwrap();
        fs::write(source.join("clipboard_pins/3.png"), [3]).unwrap();
        migrate_legacy(temp.path()).unwrap();
        assert!(!dest.join(".profile-importing").exists());
        assert_eq!(fs::read(dest.join("dock.json")).unwrap(), b"current");
        assert_eq!(fs::read(dest.join("config.toml")).unwrap(), b"scale = 1.15");
        assert_eq!(fs::read(dest.join("clipboard_pins.json")).unwrap(), b"new");
        assert!(!dest.join("clipboard_pins/3.png").exists());
    }

    #[test]
    fn migration_brand_does_not_leak_into_the_product() {
        for name in [LEGACY_DATA_DIR_NAME, "rust_dock", "RustDock"] {
            for source in [
                TEMPLATE,
                include_str!("core/settings_state.rs"),
                include_str!("ui/settings_window.rs"),
                include_str!("core/end_task.rs"),
            ] {
                assert!(!source
                    .to_ascii_lowercase()
                    .contains(&name.to_ascii_lowercase()));
            }
        }
        assert_eq!(DATA_DIR_NAME, "garast");
        assert!(crate::core::end_task::is_protected("garast-watchdog.exe"));
    }
}
