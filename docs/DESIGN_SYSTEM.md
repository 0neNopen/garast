# Visual Design System — `Garast` (Anti-AI-Slop Clear Liquid Glass)

The dock uses neutral transparent surfaces, a bottom-centered row of applications and modular system controls. App icons and system states provide the color.

---

## 1. Core Aesthetic Principles

1. **Clear Liquid Glass, Not Flat Gray and Not Neon Cyber:**
   - **You can see through it.** Lines of text, code, wallpaper clouds, and shapes behind the glass stay recognizable as soft silhouettes in their own color. White stays white and black stays black: nothing dims, lifts, or grains the view.
   - Four restrained optical layers compose every glass pane:
     1. Live backdrop: `CreateBackdropBrush` -> Gaussian blur (`glass_blur_dip`, default `3.5 DIP`, user-tunable `2.0..=8.0 DIP`) -> saturation (`1.25`). Without a live blur (`EnableTransparency = 0`, RDP, or effect failure), panes fall back to opaque (`0.96`).
     2. A breath of neutral tint (`#121218` at `6%`, user-tunable `0%..=85%` opacity via `glass_opacity` / Settings Transparency slider; optional custom tint color and 1-click presets in Settings GUI).
     3. Pane optics: subtle vertical glass sheen (`GLASS_SHEEN`) and a crisp two-part specular edge (`GLASS_EDGE_DARK` outer 1px + `GLASS_RIM` bright inner 1px hairline).
     4. Soft **neutral black** ambient shadow (`#000000` @ `35%`, blur `18 DIP`, offset `6 DIP`) in its own click-through window (`PaneShadow`). Never a colored glow.
2. **Modular Floating Pills for Control Center:**
   - Rather than one heavy dark rectangle, the Phase 2A Control Center is composed of **individual floating rounded glass capsules/squircles** (`radius = 16–20 DIP`, `8 DIP` gaps between cards) so wallpaper/desktop details breathe cleanly between modules and every pill catches its own crisp `1px` specular rim.
3. **Adaptive Text & Icon Contrast (`Auto | Dark | Light`):**
   - **Light mode (default on Clear/Dark glass):** Light ink (`#F5F5F7`) + thin dark outline shadow (`TEXT_SHADOW`) keeps labels sharp even when clear glass floats over pure white windows.
   - **Dark mode (for bright/frost glass tints):** Crisp dark ink (`#141418`) without heavy dark halos.
   - **Auto mode (default, `adaptive_auto_contrast = true`):** The ink follows what is behind the glass: Dark above a white window, Light above a dark one, and it fades over in about a fifth of a second. Something in between keeps the ink that is there, so nothing ever flickers. The dock, an open popover and the OSD pill decide for themselves. `Alt+Tab` and the Window Overview are so wide that white and dark windows are behind them at the same time, so there each name, symbol and field has the ink of its own place. Without the adaptive contrast, only the luminance and opacity of the tint count.
   - **White text on a colored field** (today in the calendar, a chosen power mode) never gets an outline: the one of Dark ink is light and would make the letters thick (`Painter::label_on_accent`).
4. **Calm Motion (Critically Damped Springs):**
   - Hover magnification, dock slide-in/out, and popover reveal settle crisply with zero cartoon overshoot; zero animations tick at idle (`0.0%` CPU).
   - A window that is minimized flows into its icon in one movement (`0.27 s`, and `0.24 s` back). It begins as the very pixels of the window and turns into glass on its way. The only thing that gives way is the icon that catches it, once and softly (`0.13 s`). No spin, no fade over the whole screen, and no trace of it afterwards.
5. **Color Earned Through Function:**
   - Default chrome stays neutral clear glass so app icons pop naturally.
   - Semantic colors appear ONLY for live system states (Active Wi-Fi/BT pill `#0A84FF`, Charging/Screenshot badge `#30D158`, Battery warning `#FF9F0A`, Close hover `#FF453A`).

---

## 2. Strict Anti-AI-Slop Rules (Review Gate)

**BANNED — Reject any PR/commit that introduces these:**
- Default neon purple/cyan/magenta gradients on dock backgrounds, borders, or buttons. *(User-chosen tint swatches in Settings GUI are allowed, but the default theme MUST remain neutral Clear Frosted Glass.)*
- Colored outer drop-shadow glows / "RGB underglow" beneath any pill or card.
- Rainbow progress bars, neon RGB audio equalizer bars, or decorative glowing orbs. *(The optional Dock Liquid Music Wave MUST be the frosted glass of the dock itself, whose upper edge melts and moves: one body with one blur, one tint and one `1px` rim — never neon bars, and never a band of its own above a straight edge.)*
- Unicode emoji (`🔊`, `🔋`, `🔍`, `📁`, `⚙️`, `📶`) anywhere in UI chrome — **100% of chrome icons MUST be crisp Direct2D vector geometry** (`src/ui/icons_vec.rs`, stroke width `1.5 DIP`, round caps/joins). Emoji are content in only two places: the cells of the `Emoji` tab, and texts that the user has copied. The tabs themselves have vector symbols.
- Cluttered permanent text labels under dock icons (labels appear ONLY as a single floating glass tooltip above the hovered icon).
- Raw OS/browser identifiers like `Brave.UserData.Profile8` or `.exe` in user-facing UI.

---

## 3. Color Tokens (Straight sRGB Floats for Direct2D `D2D1_COLOR_F`)

| Token | Hex / Alpha | Usage |
| :--- | :--- | :--- |
| `GLASS_TINT_DARK` | `#121218` @ `0.06` | Default clear glass tint (`glass_opacity` `0.0..=0.85`; Control Center cards use `glass_opacity` directly without dark `+0.04` boost so white/pastel backgrounds stay clear, not muddy gray; tooltips use `+0.04`) |
| `GLASS_TINT_ELEVATED` | `#1A1A20` @ `0.10` | Tooltip pill, elevated hover surface |
| `GLASS_OPAQUE_FALLBACK` | alpha `0.96` | Fallback opacity when live blur is unavailable |
| `GLASS_EDGE_DARK` | `#000000` @ `0.18` | Subtle outer 1px separation hairline (restrained so bright backgrounds never show harsh dark outlines) |
| `GLASS_RIM` | `#FFFFFF` @ `0.42` / `0.14` / `0.24` | Inner 1px specular rim: top / sides / bottom |
| `GLASS_RIM_PILL_CONTROL` | `#FFFFFF` @ `0.48` / `0.20` / `0.30` | Crisp liquid-glass rim on modular Control Center / Calendar / GlassMenu pills and on the Launcher search field |
| `GLASS_SHEEN` | `#FFFFFF` @ `0.08` / `0.0` / `0.03` | Vertical sheen inside the pane: top / middle / bottom |
| `GLASS_GLEAM` | `#FFFFFF` @ `1.00` / `0.40` / `0.0`, scaled by `Layer::gleam` | Specular light on the upper `1px` edge of every Settings layer; it ends where the round corners end |
| `SHADOW` / `SHADOW_TILE` | `#000000` @ `0.30` (`18 DIP` blur, `y=6`) / `#000000` @ `0.20` (`8 DIP` blur, `y=2`) | Ambient shadow for large panes vs tight per-card shadow for modular Control Center pills |
| `GLASS_SEPARATOR` | `#000000` @ `0.16` + `#FFFFFF` @ `0.16` | Engraved divider (`height = 30 DIP`) |
| `CARD_HIGHLIGHT` / `CARD_EDGE` | `#F5F5F7` @ `0.10` / `#000000` @ `0.16` | Hovered preview/launcher/control card |
| Glass that music bends | *no tokens of its own* | Blur, `glass_tint`, `glass_opacity`, `GLASS_EDGE_DARK`, `GLASS_RIM` and `GLASS_SHEEN` of the dock. Rim and sheen get brighter from the middle of a pill to its upper edge, and go on in the same way above it (up to `0.69` and `0.16` on the highest crest). So nothing shows where the pill ends at rest |
| `TEXT_PRIMARY` | `#F5F5F7` @ `1.00` | Primary light text on glass |
| `TEXT_PRIMARY_DARK` | `#141418` @ `0.95` | Primary dark ink when `text_color_mode = "dark"` (or `auto` on bright glass) |
| `TEXT_SECONDARY` | `#A1A1A6` @ `1.00` | Subtitles, secondary Control Center labels (SSID, "Off") |
| `TEXT_ON_GLASS` | `#F5F5F7` @ `0.92` | Inactive labels directly on clear glass |
| `DOT_ACTIVE` / `DOT_RUNNING` | `#F5F5F7` @ `0.95` / `0.50` | Below an app that runs: one dot for one window (`4 DIP` with the focus, `3.5 DIP` without), two for two and three for three or more (`3.5` / `3.0 DIP`, `6.0` apart). They are always in the middle below the icon, and all as bright as each other |
| `MENU_DENSITY` | Smoke `#000000` or milk `#FFFFFF` @ `0.36` | Glass of the menu above the launcher only. It lies on colored icons and on their names, and its own text has to win: smoke below light ink, milk below dark ink, so that it stays white on white. A tint of the user that is denser stays as it is |
| Chosen window (`Alt+Tab`, Window Overview) | `DROP_RING` around the card | The same ring as around an app that would open a file. The card below the pointer has `CARD_HIGHLIGHT`, and its `×` turns `ACCENT_RED` only when the pointer is on it |
| Minimized window (`Alt+Tab`, Window Overview) | picture @ `0.65` above a plate @ `0.60`, a line of `9.0 × 1.5` in the secondary ink | The line stands where the button `—` is in a title bar. Without the plate, the windows behind the glass would shine through the picture |
| Stream of a window on its way | light `#FFFFFF` @ `0.50` at both sides and `0.07` in the middle, with a second reflection of `0.10` at a quarter; rim `#FFFFFF` @ `0.55` inside of `#000000` @ `0.16`; picture down to `0.55` where it is deepest | Everything grows with the way (`Flow::gloss`): a window in its place is only a window. The colors are those of the window, never a tint of our own |
| `ACCENT_BLUE` | `#0A84FF` @ `1.00` | Functional states only: active Wi-Fi / Bluetooth badge, switches that are on, active slider fill, text caret, keyboard `Tab` focus ring, active display arrangement, and the short bar (`3.0 × 18.0`) at the left end of the best match. Never the resting edge of a tab, card, swatch or field |
| `ACCENT_GREEN` | `#30D158` @ `1.00` | Charging battery, leaf of Energy Saver on the battery, Screenshot badge |
| `ACCENT_AMBER` | `#FF9F0A` @ `1.00` | Battery `<= 20%` that is in use |
| `ACCENT_RED` | `#FF453A` @ `1.00` | Close hover / critical battery `<= 10%` / memory `>= 88%` full / whatever waits for its second click: `Restart`, `Shut down`, `End task` and `Clear pins?`. The whole line or button is red then and says what the next click does (`Click again to End task`), in white and without an outline |
| `DROP_RING` | Ink @ `1.00` / `0.42` / `0.72` (top / middle / bottom), `2 DIP` | Ring around the app that would open the files above it, `3 DIP` outside of the icon with `14 DIP` corners and a breath of glass inside. Light at its top like the rim of a lens, never blue |
| `LOUPE_GRID` / `LOUPE_TARGET` | `#808080` @ `0.24` / `#FFFFFF` @ `0.96` inside of `#000000` @ `0.55` | Lines between the pixels in the loupe, and the ring around the one that would be picked. Nothing else lies on the pixels, and none of it changes their color |

**Default Backdrop Effect:** `BACKDROP_BLUR = 3.5 DIP` (user-tunable `2.0..=8.0 DIP`, multiplied by DPI scale) and `BACKDROP_SATURATION = 1.25`.

**Settings: Smoked Liquid Glass.** The pane of the Settings window uses `DIALOG_OPACITY = 0.70` and `DIALOG_BLUR = 14 DIP`, so bright and colorful wallpapers stay visible as soft light while text behind it dissolves. `GlassStyle::dialog` moves the tint toward black (or white) and picks the secondary ink until all text has a contrast of at least `4.5:1` on every layer, even above a desktop that is entirely white or black. Light and shade tell the layers apart (`Layers`), never colors:

| Layer | Smoked glass (light ink) | Frosted glass (dark ink) | Usage |
| :--- | :--- | :--- | :--- |
| `sidebar` | `#FFFFFF` @ `0.04`, line `#FFFFFF` @ `0.14` | `#EEEEEE` @ `0.45`, line `#000000` @ `0.08` | Floating pane, `8 DIP` away from the window edges, `14 DIP` corners |
| `card` | `#FFFFFF` @ `0.04`, line `#FFFFFF` @ `0.07` | `#F0F0F0` @ `0.50`, line `#000000` @ `0.07` | Groups of rows, preset tiles |
| `plate` | `#FFFFFF` @ `0.10`, line `#FFFFFF` @ `0.10` | `#FFFFFF` @ `0.80`, line `#000000` @ `0.10` | Active tab, chosen segment, buttons |
| `well` | `#000000` @ `0.20`, line `#FFFFFF` @ `0.10` | `#000000` @ `0.07`, line `#000000` @ `0.10` | Text fields, ground of segments (no gleam) |
| `wash` | `#FFFFFF` @ `0.05` | `#000000` @ `0.045` | Hover, always quieter than what is chosen |
| `rim` | `#FFFFFF` @ `0.65`, `1.25 DIP` | `#000000` @ `0.35`, `1.25 DIP` | Chosen preset (plus a check badge), field that is typed into, thin line outside of the blue keyboard focus ring |

---

## 4. Center-Axis Geometry & Proportions (Logical DIPs)

```text
    ╭─────────┬────────────────────────┬────────╮  ╭────┬──────────┬─────────────╮
    │ [⊞ App] │  [Pinned]  │  [Open]   │ (wave) │  │ ^  │ 📶 🔊 ≡  │ 20:42 23 Des│
    ╰─────────┴────────────────────────┴────────╯  ╰────┴──────────┴─────────────╯
                  Main Dock Pill       <--10 DIP--> Mini Control & Status Island
               (default scale 0.88,                 (3 clickable zones: Tray ^,
                compact 8 DIP gaps)                  Control Center, Clock/Calendar)
```

Since Phase 3B, the island has a fourth zone between the Control Center and the clock: the battery, on a PC that has one.

| Dimension | Default Value (DIPs) | Notes |
| :--- | :--- | :--- |
| `scale` (default) | `0.88` *(configurable `0.70..=1.40`)* | Sleek, balanced proportions on 14" 1920×1200 (~`54.5 DIP` rendered pill height) |
| `DOCK_PILL_HEIGHT` | `62.0` *(at `scale = 1.0`)* | Scales proportionally with `config.scale` |
| `DOCK_BOTTOM_MARGIN` | `6.0` *(configurable `0.0..=24.0`)* | Grounded close to bottom bezel when Windows taskbar is hidden (`>= 10.0` only above visible taskbar) |
| `DOCK_CORNER_RADIUS` | `20.0` | Smooth squircle-like rounded pill |
| `CONTROL_ISLAND_GAP` | `10.0` | Horizontal space at every visible pill split |
| `CONTROL_ISLAND_HEIGHT` | `62.0` | Matches Main Dock Pill height exactly for clean horizontal alignment |
| `ICON_BASE_SIZE` / `MAX` | `44.0` / `58.0` (`1.32×` default, `1.0..=1.6`) | Compact resting `8 DIP` gaps — never stretch resting dock with excessive pre-allocated wave voids |
| `LAUNCHER_ICON_SIZE` | `36.0` (inside `44.0` slot) | Monochrome vector grid icon on far-left; left-click = Glass Launcher, right-click = Glass Power Menu (`Win+X`) |
| `CONTROL_CENTER_WIDTH` | `368.0` | Compact modular two-column pill grid centered `10 DIP` above Dock pill (`gap = 8 DIP`, `y >= top_clearance_dip`) |
| Control Center page | `368.0` × height of the cards | Header pill (`←`, name in `FONT_SIZE_PAGE = 14.0`, buttons), scrollable list, footer pill. Same footprint as the cards, never a second panel |
| Row that is open on a page | `44.0` + `68.0` | A network that asks for its password: the row grows by a field (`30.0`, `•`, vector eye) and the pills `Cancel` and `Connect` (`84.0 × 26.0`). Only one row is open, and the list is not sorted again until it closes |
| Launcher grid | 6 columns, `97.0` per row | Two section headers and four full rows fit at maximum height. On shorter screens only the body scrolls. |
| Launcher footer | `48.0` high, `12.0` side insets | Extend the same glass to the bottom corners with a 4.5% adaptive wash and an engraved divider. Keep the `30.0` circular portrait or initial beside the trimmed label. Place the `34.0` round power control opposite it. Both use capsule feedback. |
| Launcher power menu | `236.0` wide | Show five labelled vector symbols above the power button. Separate Restart and Shut down with a hairline. Only the row awaiting confirmation takes the warning accent. |
| Launcher result row | `44.0` | Icon or symbol in a badge, name, and right after it a caption that says where it is (`Settings`, `Documents › Thesis`). The name is shortened first. Titles between the rows (`Best match`, `Apps`, `Settings`, `Files & Folders`, `Web`). At the end of a title stands how many more there are (`4 more ›`), which leads to the tab with all of them |
| Launcher while searching | `740.0` wide, tabs `74.0 × 28.0` | The glass grows from `660.0` to `740.0` as soon as something is typed, and back when the field is empty. Below the field stands a track with the tabs `All`, `Apps`, `Settings`, `Files` and a pill of glass that slides to the open one (`Tab`, `Shift+Tab`), as in the Clipboard & Input Hub. The results have `0.555` of the width, the card the rest, `12.0` apart. It is one pane of glass: the card is only a quiet plate on it |
| Card beside the results | corners `14.0`, picture `52.0` | The picture, the whole name, what it is (`App`, `Settings`, `Folder`, …) and where it is, all in the middle. Below them the main button (`34.0` high) and up to three quiet rows (`32.0`). The buttons are in the same place for every result. A sum shows its result in large digits. On a low monitor, a picture of `40.0` stands beside the texts, and on a very low one there is no card |
| `OSD_WIDTH × OSD_HEIGHT` | `250.0 × 44.0` | One full pill, `10 DIP` above the dock or above an open popover. Its level bar is white: the pill tells, and nothing on it can be used. A picked color shows up on the same pill (`Copied #0A84FF`), with a round swatch in place of the symbol. `Copied` and `Image copied` have a check mark, and the pill is only as wide as the word. They stay for `1.1 s`, bad news (`The clipboard is busy`, `No room for more pins`) longer |
| `BATTERY_WIDTH × BATTERY_HEIGHT` | `26.0 × 13.0` | Battery on the dock and in the Control Center. The optional percentage stands `6.0` beside it, in the room of `100%`, so the dock never changes its width while the battery empties |
| `WAVE_HEIGHT` | `28.0` *(at `scale = 1.0`)* | The highest that music ever lifts the upper edge of the glass, with a volume of `100 %`. The volume of Windows makes it smaller (`0.25 + 0.75 × volume`), and while something is open above the dock, `0.25` of the height is left. In a test at full volume, the crests of a quiet song reached `0.2`–`0.5` of it, and those of a loud one `0.6`–`0.9`. The edge goes down to nothing within `56 DIP` before both ends of each pill and is level there, so the rim of the round corner flows into the wave, and nothing is ever above a gap |
| `CALENDAR_WIDTH` | `312.0` (`390.0` high) | Compact Clear Liquid-Glass monthly calendar centered `10 DIP` above Dock pill (`y >= top_clearance_dip`). Its header is `80.0` high in all clock styles, with the button that turns to the next style in the upper right corner |
| Clock faces of the calendar (`ui/clock_face.rs`) | `146.0 × 56.0` | `Pixel Matrix`: `5 × 7` dots per digit, `5.0` apart and on whole pixels, in a recess with `14.0` corners; dots that are off have `8%` of the ink. `Flip Glass`: two cards (`HH`, `MM`) with `13.0` corners, a hairline across the middle with a notch at both ends, and light on the upper leaf. `Clean` is text (`Segoe UI Variable`) |
| Clock on the dock (`Clock style`, `Show date on the dock`) | as high as an icon (`44.0`) at the most | The same three styles, only smaller. With the date below: `Pixel Matrix` in a capsule `25`–`31` high, `Flip Glass` with cards `30.0 × 27.0`. Without it, larger and in the middle: `35`–`38` high, and cards `40.0 × 37.0`. Every dot has whole pixels, so the capsule is a little higher or lower from one scale to the next. The room is as wide as the widest minute of the year needs it for a style, the date and `24h`/`12h`, so the dock never moves because of the time |
| `GLASS_MENU_WIDTH` | `236.0` | Clear Liquid-Glass Power Menu (`Win+X` style, 2-click `Restart`/`Shut down` confirm) & App Context Menu, above the dock or beside an item of the launcher. In the menu of an app, `Close window` and `End task` stand below a line, at the end. What an app cannot do is not there at all, and nothing is ever grayed out |
| `PROJECT_POPOVER_WIDTH` | `276.0` | Clear Liquid-Glass Display Projection popover (`PC screen only`, `Duplicate`, `Extend`, `Second screen only`, `More Display settings`) |
| `CLIPBOARD_POPOVER_WIDTH × HEIGHT` | `380.0 × 444.0` (at least `290.0` high) | Clear Liquid-Glass Clipboard & Input Hub (`y >= top_clearance_dip`). `Emoji`, `Kaomoji` and `Symbols` are equally large. `Clipboard` is as high as its rows need: `252.0` while it is empty, `174.0` with one text, `224.0` with two, and all of it from seven on. Its lower edge stays above the dock, and it never gets lower below a pointer that clicks. Header: a track with four vector tabs (`46.0 × 30.0`) and a pill of glass that slides to the open one, and the capsule `GIF ↗` (`62.0 × 26.0`) |
| Tab `Clipboard` | rows `50.0`, with a picture `70.0` | The glass field for the search (`32.0` high) with a `+` beside it, and the capsules `Pick color` and `Clear`. Then one or two lines per text, or a thumbnail of at most `150.0 × 54.0` with a hairline around it, `Picture` and its size (`1920 × 1200`). At the end of a row stands how old it is, or on the chosen row and on the one below the pointer three buttons (`26.0`): two sheets, a pin and a cross. A row below the pointer that is not chosen has only half of the mark |
| Note | `34.0` high, `40.0` more for the pane | Opens above the rows after a click on `+`: a glass field (`Type a note to save...`) with the button `Save`. What was pasted with several lines is shown in one, and is saved as it was |
| Tabs `Emoji`, `Kaomoji`, `Symbols` | cells: `8 × 44.0`, `2 × 40.0`, `8 × 42.0` high | A glass field for the search (`32.0` high), the names of the sections as capsules (faded to `0.45` during a search), and the cells. `FONT_SIZE_EMOJI = 26.0`, `FONT_SIZE_KAOMOJI = 14.0`, `FONT_SIZE_SIGN = 19.0`. The chosen cell gets the same quiet plate as a row, never blue. `Recent` is only there when something was used |
| Loupe | `124.0` lens, `96.0 × 32.0` label `8.0` below it | `11 × 11` pixels of the screen as `10.0` squares, a glass bezel of `7.0`, `8.0` beside the pointer. The label is filled with the color and names it (`#0A84FF`) in the ink that can be read best on it (contrast of at least `4:1`) |
| Card of a window (`ui/window_cards.rs`) | header `34.0`, icon `20.0`, `8.0` around the picture, `6.0` between cards | The picture keeps the proportions of its window. The name is cut off with `…`, and right of it is the `×` (`20.0`, cross `7.0`) below the pointer, or the line of a minimized window |
| `Alt+Tab` | pictures `148.0` high, at most `90 %` of the screen wide | In the middle of the screen and always `y >= top_clearance_dip`. Up to six windows of the usual shape are in one row; more get a second one, and smaller pictures when that is not enough. It opens `0.07 s` after `Alt+Tab`, so a quick press changes the window and shows nothing |
| Window Overview | pictures at most `280.0` high, pane at least `700.0` wide, at most `97 %` of the screen | From `y = top_clearance_dip` down to the dock. Filter `400.0 × 38.0` in the middle of its upper edge, `Desktops ↗` `112.0 × 32.0` at the right. The rows are as even as the shapes of the windows allow, and the pane keeps its size while somebody types |
| A window on its way (`core/genie.rs`) | from the frame of the window to the width of its icon | The lower edge is at the icon after `50 %` of the way, the sides are bent at `55 %`, and the upper edge falls from `18 %` on. The icon gives way by at most `15 %` |
| `CONTROL_PILL_RADIUS` | `18.0` (vertical sliders `22.0`) | Crisp Liquid Glass capsules |
| `LAUNCHER_WIDTH × MAX_H` | `660.0 × 560.0` (`740.0` while searching) | Centered Liquid Glass search + app grid (`y >= top_clearance_dip`, clamped cleanly above Dock) |
| `SETTINGS_WINDOW_SIZE` | `760.0 × 708.0` | Smoked Liquid Glass Control Panel window (floating inset sidebar that ends at `190 DIP` + page title with a one-line subtitle + scrollable cards + 1-click theme presets + live preview) |

### Symbols for What Is Off
- A radio or microphone that is off keeps its full lines, with a gap around the slash (`WifiOff`, `BluetoothOff`, `MicrophoneMuted`). A dim symbol below the slash would be lost on white.
- The track of a muted slider keeps its dark edge around the filled part for the same reason.

### The Battery
- One symbol everywhere: a case with its contact, filled as far as the battery is charged. A sliver always stays, so that also an almost empty one shows its color.
- Neutral ink above `20%`. Below that, the case has the color as well (amber, then red), because a little of a color is easy to miss. Plugged in, the charge is green and a vector bolt stands in a gap of the case, however full the battery is.
- Energy Saver adds a small green leaf at the lower right corner, also with a gap around it.

### Symbols for Settings, Files and Devices
- Everything without a picture of its own gets a monochrome vector symbol in the same round badge as in the Control Center (`src/core/symbol.rs`, drawn by `src/ui/icons_vec.rs`): settings and tools of Windows, kinds of files, and Bluetooth devices. No colored tiles and no pictures of Windows' own icons.
- A badge is blue only for a device or network that is connected, and red only for `Restart` and `Shut down` while they ask for the second press.
- An app that a browser or the Store shows has its own picture and its own name in the tooltip, never those of the browser.

### Typography
- **Font Family:** `Segoe UI Variable Text` (`Segoe UI` fallback).
- **Antialiasing:** `D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE` on all transparent composition surfaces.
- **Numeric Readouts:** Enable `DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES` (`tnum`) for Battery %, sliders, Transparency %, and Launcher math results.
- **Truncation:** DirectWrite `CreateEllipsisTrimmingSign` (`…`) on every title, SSID, and app label.

---

## 5. Visual Verification Gate

Every UI milestone MUST capture cropped desktop screenshots over **white**, **dark**, and **colorful** backgrounds, verifying:
1. Clear frosted glass with recognizable blurred silhouettes, crisp `1px` specular rims, zero gray mud, zero grain, zero AI-slop.
2. Grounded bottom spacing (`bottom_margin_dip = 6.0` with taskbar hidden) + zero wobble on Detached Mini Control Island during dock wave hover.
3. Modular Control Center pills, Glass Calendar, Glass Power Menu (including armed red 2-click state), Glass Display Projection (`Alt+P`), App Launcher grid/search (with unplated UWP icons, settings, files, and its own armed red row, all four tabs, the card for an app, a setting, a file and a sum, and the menu of an item above it), the menu of an app (also with its armed red `End task`), and Settings GUI render crisply at 100%, 125%, and 150% DPI with zero clipping and strict `y >= top_clearance_dip` clearance.
4. `← Wi-Fi` (also with its password row), `← Bluetooth`, `← Sound` and `← Battery & Power` stay in the footprint of the Control Center, the OSD pill is the only one on the screen (no dark pop-up of Windows below it) and never covers an open popover while there is room above it, and with music the dock is still one body of glass: the same blur and tint up to the curve, one rim on that curve, no straight line and no dark seam where the pill ends at rest, nothing in the gap between two pills, magnified icons and their names in front, and every click above the pills goes to the app there.
5. `Alt+Tab` and the Window Overview (all windows, a filter, one minimized window, one chosen window) above white and dark windows at the same time: every name can be read where it is, the ring is the only thing that stands out, and the pane begins at `y = top_clearance_dip`.
6. A window that is minimized and comes back, frame by frame from the real display (Desktop Duplication, because a copy with `BitBlt` shows glass as it was): no frame without the window before its picture is there (with a click on the dock or on `—`; a tap or a shortcut joins the stream on its way), no second window behind the stream, the lower end exactly in the icon, and glass that is as clean afterwards as before. `iMinAnimate` has the value of the user again after every run.
7. The ink of the dock and of everything above it is dark on white and light on dark, changes once per window switch and never flickers. All three clocks of the calendar and of the dock (with and without the date), the battery in each of its states, the ring around an app that would open a file, all four tabs of the Clipboard & Input Hub (`Clipboard` also with a note, a search, the three buttons of a row and with none, one or many rows), one, two and three dots below an app, and the loupe are sharp on all three backgrounds.

## Phase 5 dock details

Keep the network values in fixed 64 DIP stacked or 50 DIP compact content slots at unit scale. Use vector arrows and tabular figures. Leave the dock height unchanged. At less than 1 KB/s combined, idle dimming uses the secondary ink of that section. Panel-only mode has no slot or divider. The Wi-Fi list begins with three columns for download, upload and link speed, followed by a neutral hairline for combined traffic.

Test auto ink on a split background in attached and detached layouts. Each running mark and status zone uses local contrast. Keep the theme ink on opaque surfaces and in manual modes. Verify the 24 DIP default clearance and a larger custom value on short screens.

## Phase 6 · Layout and motion details

- Group module chips by pill and engrave divider boundaries. Preserve the single baseline, fixed status widths and clear 10 DIP gaps at unit scale. Local ink must remain legible if a clock or speed badge moves to the opposite side of a split desktop.
- Fade hover in at the target. Glide the capsule between siblings within a group. Restart at a new group. Use a small neutral-white radial reflection along the inner bevel, quieter on bright glass. Keep the outer shadow neutral.
- Enter app icons at 72% scale and zero opacity. Press to about 92%. A launch lifts once by about 7 DIPs. A focused single-window mark expands from a 4 DIP dot to a 13 DIP capsule. Multiple marks keep separate centers.
- Scale the hiding dock toward 96% at the bottom center. A popover starts at 93% scale and 10 DIPs below rest, with the same reveal driving its shadow. Live previews move between icons and crossfade pictures.
- Overview cards start at their screen positions. Reveal title and close chrome after 35% of the flight. Filtering redirects surviving cards from their current frames. Selection returns faster than entry.
- Use critically damped springs with exact rest values. Respect reduced motion, client-area animation preferences and Energy Saver. Verify stills on dark, bright and split backgrounds and inspect consecutive transition frames.

## Phase 7 · Garast identity

Use the [Refracted Glass Capsule](../assets/garast-logo.svg) on a 100-unit artboard. The 96-unit tile has 21-unit corners, a `#121620` to `#1E2536` slate field and a thin white upper reflection at 40% opacity. A diamond with a displaced ridge separates silver `#F5F7FA` and cool `#A7BED3` facets. Leave clear space above the 64-unit capsule. Keep the outline sharp without bloom or colored halos.

Use the full tile for application surfaces. At tray sizes enlarge the silhouette and leave a transparent cut between facets. Use white on dark bars and black on light bars. In Settings draw a 14 DIP vector mark in secondary ink beside the version. Keep the picker note on a separate line. Centered panels rise from their own bottom midpoint even when their buttons sit at a screen edge.

## Phase 9 · Media and Control Center

Use 36 and 56 DIP paired rows above a 120 DIP split block. Stack two tile pairs on the left and place vertical brightness and volume capsules on the right. With no battery, widen Keep Awake and Settings. With no brightness, widen Volume. Use an optional 72 DIP media row and finish with a 36 DIP footer.

Clip liquid to a 22 DIP rounded mask. Invert the symbols and numbers at the fill boundary. Keep the muted fill subdued. The media highlight ends before the transport buttons.
