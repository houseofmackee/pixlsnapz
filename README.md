# PixlSnapz

Measure anything on your screen. PixlSnapz is a native macOS screen ruler written in Rust, inspired by [PixelSnap](https://pixelsnap.com): press a shortcut, move the pointer, and see the distances to the nearest edges in every direction. Drag over a button, an icon, or a block of text and the box snaps to its exact bounds.

Everything happens on your Mac: no accounts and no telemetry. The only network access is checking for updates, which you can turn off.

Apple silicon, macOS 14 Sonoma or later.

![Distances from the pointer to the nearest edges of a card's cover](docs/screenshots/distances.png)

<p align="center">
  <img src="docs/screenshots/areas.png" alt="Areas snapped to a button and to a team member, with two guides" width="49%">
  <img src="docs/screenshots/tools.png" alt="A line with its angle, a circle with its radius and diameter, and the loupe" width="49%">
</p>

<p align="center">
  <img src="docs/screenshots/spacing.png" alt="Holding Option over the middle of three kept boxes: the gaps on both sides, marked equal" width="49%">
  <img src="docs/screenshots/guides.png" alt="Drawing a box: dotted smart guides where it lines up with the other boxes, and equal sizes marked" width="49%">
</p>

<p align="center">
  <img src="docs/screenshots/rulers.png" alt="Floating rulers along the cards, with the pointer's position marked on both" width="49%">
  <img src="docs/screenshots/colors.png" alt="The Colors window: recent colors with their hex, RGB, and HSL codes, and the contrast of two of them" width="49%">
</p>

<p align="center">
  <img src="docs/screenshots/settings.png" alt="The Settings window, Measuring tab" width="50%">
</p>

<sub>Screenshots use a made-up demo window; `scripts/readme_screenshots.sh` regenerates them.</sub>

## Features

- **Distances**: lines run from the pointer to the nearest edge left, right, up, and down, with the size as `W × H`; the pointer itself is hidden while measuring, so nothing covers the spot the lines cross
- **Area snapping**: drag over something and the box shrinks to its exact bounds; several objects in one drag snap to all of them. Hold ⌘ (or drag with the right mouse button) to measure exactly what you drag
- **Keep measurements**: click to keep a distance on screen, and drag as many areas as you like. New distances stop at kept areas and guides, so you can read the gap between two objects
- **Spacing**: hold ⌥ over a kept box to see its distance to the nearest box, guide, or screen edge on every side
- **Edit what you kept**: hover a kept box, line, circle, guide, or point to see its handles; drag a handle to resize, or the outline or line to move it. ⌫ removes the item under the pointer
- **Smart guides**: while you draw or edit a box, dashed lines show where its edges or center line up with another kept box, and an "=" marks boxes of the same width or height; matching gaps in the ⌥ spacing view get an "=" too
- **Window and element snapping**: hold ⌃ over a window to see its frame and size, and ⌃-click to keep it as a box; ⌃-drag from one to another keeps a box around both. Turn on Snap to Buttons and Fields in Settings (it asks for Accessibility permission) and ⌃ picks out the button, field, or image under the pointer instead, with what it is and its name above it (such as `button: Save`)
- **Measurement sets**: ⇧S saves what is on screen (boxes, lines, guides, and points) under a name, ⇧R cycles through the saved sets, and Measurement Sets in the menu starts measuring with one or deletes it; handy for checking the same layout again after a change
- **Links**: `pixlsnapz://` links start measuring (optionally with a saved set), pick a color, open a ruler, the Colors window, or a Settings tab, for launchers and scripts (see [Usage](#usage))
- **Notes**: ⇧N types a note at the pointer, kept with the measurements (in sets, screenshots, and the next session); ⇧N over a note edits it, and an empty note removes it
- **Export measurements**: ⌥⌘E saves what is on screen as a CSV file in the screenshot folder: each box, distance, guide, line, circle, and note, with its position and size in the chosen units
- **Device frames**: W shows the screen of an iPhone, iPad, or Apple Watch (with its safe areas), or a web breakpoint's width, at the pointer, at the design zoom; W again goes to the next, and a click keeps the frame as a box
- **Guides**: press V or H for a vertical or horizontal guide at the pointer; guides snap to nearby edges, show the distances between each other and to the screen edges, and move with the arrow keys
- **Line ruler**: ⌥-drag (or press L for the line tool) to measure the length and angle of any line, with a protractor arc; hold ⇧ to snap to 45°
- **Protractor**: start (or end) a line at the end of a kept line, and the angle between the two shows with an arc; ⌘C copies it, such as `125.5°`
- **Circle tool**: press E and drag from the center to measure radius and diameter
- **Jump to the next edge**: ⌥ plus an arrow key moves the pointer just past the next edge, object by object
- **One direction at a time**: press X to measure only horizontally or only vertically
- **Crosshair**: hold ⇧ for lines across the whole screen, to check alignment
- **Loupe**: a pixel grid magnifier next to the pointer, with the color and coordinates of the pixel under it; zoom from 4× to 32× with - and +
- **Colors**: P copies the color under the pointer and ⌥P the average color of the last area, as hex, `rgb()`, `hsl()`, HSB, `lab()`, `oklch()`, SwiftUI, or AppKit code (⇧P switches); the last 20 are under Recent Colors in the menu bar icon's menu
- **Color picker shortcut**: ⇧⌘2 (or Pick Color in the menu) shows just the loupe; a click copies the color under the pointer, without measuring
- **Colors window and palettes**: Colors… in the menu lists the recent colors with their hex, RGB, and HSL codes; click one to copy it, and the last two clicked show their contrast. Save the recent colors as a named palette, right-click a color to add it to a palette (or to remove or move it within one), rename palettes, and export any list as CSS custom properties, JSON, or Adobe swatches (ASE)
- **Hold to measure**: choose a pair of modifier keys in Settings (⌃⌥, ⌥⌘, or ⌃⌘); holding them on their own for a moment shows distances right away, and letting go stops
- **Color vision**: ⇧Z shows the loupe as people with protanopia, deuteranopia, tritanopia, or achromatopsia see it
- **Screenshots**: ⌘S saves the last area as a PNG on the Desktop (⇧⌘C copies it), with the measurements drawn in (M turns that off); hold ⌥ for padding around it. ⌘E opens it in [CleanShotZ](https://github.com/houseofmackee/cleanshotz) to annotate. ⌘P pins the area as a picture that floats above other windows (drag it, scroll to fade it, double-click to close it), and ⌥⌘C copies the text in it, recognized on your Mac
- **Copy sizes as code**: T switches what ⌘C copies: `120 × 48`, CSS (`width: 120px; height: 48px;`), Tailwind (`w-[120px] h-[48px]`), SwiftUI (`.frame(width: 120, height: 48)`), or `CGSize(width: 120, height: 48)`
- **Design overlay**: lay a design image (such as a mockup exported at @2x) over the real app at 25% to 100% opacity, or blended with the screen: difference (everything matching turns black), multiply, or overlay (⇧I steps through them). One image pixel is one screen pixel. ⇧⌥I switches to the next of the last six images used, each where you placed it, and they are listed in the menu's Design Overlay submenu
- **Freeze screen**: measure a still copy of the screen, so menus and animations stay put
- **Live mode**: ⇧F finds edges in the screen as it changes (animations, video, scrolling) instead of the snapshot taken when measuring started
- **Floating rulers**: Rulers in the menu opens rulers with tick marks in the chosen units that stay on screen while you work, at any angle; drag one to move it, drag its far end to change its length (with ⌥ to turn it, ⇧ snapping to 15°), and right-click it to turn it 90°, straighten it, change units, or close it. A clicked ruler also takes the arrow keys (⇧: ten points), ⌥ arrows to turn it by a degree (⇧: 15°, ⌃: 0.1°), R to turn it 90°, and ⌫ to close; with ⌃, moving it or dragging its end snaps to window edges. Its menu adds marks at 1/4, 1/3, 1/2, 2/3, 3/4, and the golden ratio, and a dark look for dark backgrounds. Add Synced Ruler in its menu opens a second ruler that keeps the same length and angle as the first, to compare two places (a colored stripe marks synced rulers). A red line follows the pointer with its position, clicks beside a turned ruler go through to what is underneath, and rulers come back where they were after a restart
- **Floating frames**: ⇧B turns a kept box into an outline that floats above other windows with its size, to line things up against while you work. Clicks inside go through; drag the outline to move it, the bottom-right corner to resize it, or use the arrow keys, and right-click it for a grid (thirds or 8 points). Frames come back after a restart
- **Shortcuts actions**: Measure (optionally with a saved set), Pick Color, New Ruler, and Show Colors in the Shortcuts app, for automations and keyboard launchers, in every language PixlSnapz speaks
- **Contrast checker**: press K on one color and K again on another to copy the WCAG contrast ratio and grade with the newer APCA contrast (the first color as text, the second as its background), such as `4.54:1  AA  ·  Lc 72`; a live readout with both swatches follows the pointer in between
- **Units**: points, pixels, CSS rem (with the root font size you set), millimeters, or inches (real sizes from what each display reports, or a PPI you set), optional unit labels, and the aspect ratio of areas (`16:9`). Press 0 to set an origin anywhere: positions are then measured from it
- **Design zoom**: measure a design shown at 200% (or 25% to 400%) in its own units; D and ⇧D change it while measuring. Turn on Read from Figma or Sketch in the Design Zoom menu (it asks for Accessibility permission), and measuring in front of Figma or Sketch uses the zoom the app shows
- **Grids**: press O for a square grid or a column layout grid (columns, gutter, and margin are adjustable), over the whole screen or inside the last area
- **Keep on screen**: press B to stop measuring but leave the measurements up while you keep working; clicks go through them, and the next measuring session picks them up again
- **Settings window** with every option in tabs, and a shortcut recorder
- **Adjustable edge tolerance** for shadows, gradients, and low-contrast edges: scroll, or press [ and ]
- **Smooth edges** (N) for photos, compressed images, and gradients
- **Restore** the measurements and guides of the previous session (R), even after a restart
- Multiple displays with different scales, including over full-screen apps
- Six guide colors, launch at login, and a customizable global shortcut that can be turned off in chosen apps (such as a design tool that uses it), from the menu bar icon's menu or Settings

## Install

With [Homebrew](https://brew.sh):

```sh
brew install --cask houseofmackee/tap/pixlsnapz
```

This also links the `pixlsnapz` command line tool. PixlSnapz updates itself, so `brew upgrade` leaves it alone (`brew upgrade --cask --greedy pixlsnapz` updates it through Homebrew instead), and `brew uninstall --zap --cask pixlsnapz` also removes its settings.

Or download `PixlSnapz-<version>-arm64.dmg` from the [releases page](https://github.com/houseofmackee/pixlsnapz/releases/latest), open it, and drag PixlSnapz into Applications. Check it against `SHA256SUMS.txt` from the same release if you like (`shasum -a 256 -c --ignore-missing SHA256SUMS.txt`).

PixlSnapz lives in the menu bar. The first time you measure, macOS asks to allow **Screen Recording**: PixlSnapz looks at the pixels on screen to find edges. Turn it on in System Settings > Privacy & Security > Screen & System Audio Recording, then quit and reopen PixlSnapz. Nothing is saved or sent anywhere, except screenshots you save yourself. PixlSnapz only asks for **Accessibility** permission if you turn on Snap to Buttons and Fields, to read where buttons and fields are.

## Languages

PixlSnapz is in English, German, French, and Spanish, following the language set in System Settings > General > Language & Region (also per app). Measurements, color codes, and everything copied to the clipboard stay as they are, in any language.

## Accessibility

- VoiceOver reads every Settings control by its name, announces what happens while measuring (each kept measurement, copies, and mode changes, such as "Kept 140 by 38"), and can read the measurement under the pointer on request (the overlay's value). In the Colors window it reads each color's codes and announces copies and contrast; a floating ruler reads its length and angle, the pointer's position along it, and its keys.
- With **Increase Contrast** or **Reduce Transparency** on (System Settings > Accessibility > Display), lines are twice as thick and labels are opaque with an outline.
- Every tool, mode, and setting while measuring has a single-key shortcut, the arrow keys move the pointer by single pixels or jump from edge to edge, and the overlay never animates.

## Updates

From 0.1.1 on, PixlSnapz updates itself with [Sparkle](https://sparkle-project.org): choose **Check for Updates…** in the menu bar icon's menu (it reads **Update to PixlSnapz X…** when a newer version was found), and turn automatic checks on or off in Settings > General. Updates are signed with PixlSnapz's own EdDSA key and the same Developer ID, so they install without warnings and keep the Screen Recording permission. The update feed is the latest regular (not pre-release) release's `appcast.xml`. Checking for updates contacts github.com and nothing else.

## Usage

Press **⇧⌘1** (or choose Measure from the menu bar icon), measure, and press **Esc** when done. **⇧⌘2** picks a color instead, with just the loupe.

The menu bar icon's menu also has Pick Color, Measurement Sets, Rulers, Colors…, and Recent Colors, plus the settings used most.

| Key | Action |
| --- | --- |
| Move | Distances to the nearest edges |
| Drag | Measure an area, snapped to its content |
| ⌘ drag, right-drag | Measure an area without snapping |
| ⌥ drag | Measure a line: length and angle; from (or to) the end of a kept line, also the angle between them |
| L | Line tool on or off (drag draws lines) |
| E | Circle tool on or off (drag from the center) |
| ⇧ while dragging | Square area, or a line at a multiple of 45° |
| Space while dragging | Move the area |
| Click | Keep the distances at that point |
| ⇧ (hold) | Crosshair across the whole screen |
| V / H | Add a vertical / horizontal guide (arrow keys then move it) |
| G | Remove all guides |
| Arrow keys | Move the pointer by one pixel (⇧: ten points) |
| ⌥ arrow keys | Jump to the next edge |
| X | Measure both directions, horizontal only, or vertical only |
| ⌘C | Copy the last size, such as `120 × 48` (or as code, see T) |
| T | Size format for ⌘C: plain, CSS, Tailwind, SwiftUI, CGSize |
| ⌥ (hold) over a kept box | Its spacing to the nearest box, guide, or screen edge on every side |
| Drag a handle | Resize a kept box, line, or circle; drag its outline (or a guide) to move it |
| ⌃ (hold) over a window | The window's frame and size (or the button or field, with element snapping on); ⌃-click keeps it as a box, ⌃-drag a box around both ends' |
| ⇧S | Save what is on screen as a named set (type or paste the name, Return saves) |
| ⇧R | Load the next saved set |
| Return | Copy the last size and finish |
| P | Copy the color under the pointer |
| ⌥P | Copy the average color of the last area |
| ⇧P | Switch the color format: hex, RGB, HSL, HSB, LAB, OKLCH, SwiftUI, AppKit |
| ⌘S / ⇧⌘C | Save / copy a screenshot of the last area (⌥: with padding) |
| ⌘E | Open the last area, with its measurements, in CleanShotZ |
| ⌥⌘E | Save the measurements on screen as a CSV file in the screenshot folder |
| ⌥⌘C | Copy the text in the box under the pointer, or the last box |
| ⌘P | Pin the box under the pointer, or the last box, as a floating picture |
| I | Design overlay on or off (asks for an image the first time) |
| ⌥I | Choose another design image |
| ⇧⌥I | Switch to the next design image used before |
| ⇧I | Design overlay: 25, 50, 75, 100% opacity, then difference, multiply, and overlay |
| ⌘ arrow keys | Move the design overlay by a pixel (⇧: ten) |
| ⌘I | Put the design overlay's top-left corner at the pointer |
| M | Measurements in screenshots on or off |
| Z | Loupe on or off |
| - and + | Loupe zoom out and in |
| ⇧Z | Loupe color vision: normal, protanopia, deuteranopia, tritanopia, achromatopsia |
| F | Freeze screen on or off |
| ⇧F | Live mode on or off: edges follow the screen as it changes |
| U | Points, pixels, rem, millimeters, inches |
| 0 | Set the origin at the pointer (positions are measured from it), or clear it |
| A | Aspect ratio on or off |
| K | Contrast: pick the first color, then compare and copy |
| O | Grid: off, square, columns |
| B | Keep the measurements on screen and stop measuring |
| ⇧B | Float the box under the pointer, or the last box, as a frame above other windows |
| ⇧N | Add a note at the pointer, or edit the note under it |
| W | Device frames at the pointer: iPhone, iPad, Apple Watch, then web breakpoints, then off (a click keeps one as a box) |
| S | Snapping on or off |
| Scroll, [ and ] | Lower or raise the edge tolerance |
| N | Smooth edges on or off (photos and gradients) |
| D and ⇧D | Design zoom up and down |
| ⌫ | Remove the item under the pointer, or else the last one |
| ⌘Z | Remove the last measurement or guide |
| C | Clear everything |
| R | Restore the previous session, also after a restart |
| ? | Show or hide the shortcut hints |
| Esc, right click | Finish |

From a script or a launcher such as Raycast or Alfred, `PixlSnapz.app/Contents/MacOS/pixlsnapz measure` starts measuring in the running app, and `pixlsnapz settings` opens Settings. Links work too, from anywhere that opens URLs:

| Link | Action |
| --- | --- |
| `pixlsnapz://measure` | Start measuring |
| `pixlsnapz://measure?set=Header` | Start measuring with the saved set Header (names ignore case) |
| `pixlsnapz://settings` | Open Settings |
| `pixlsnapz://settings?tab=grid` | Open Settings at a tab: general, measuring, colors, grid, or screenshots |
| `pixlsnapz://pick-color` | Pick a color with the loupe |
| `pixlsnapz://colors` | Open the Colors window |
| `pixlsnapz://ruler?direction=vertical` | Open a floating ruler (horizontal without `direction`) |

Measurements kept on screen with B stay until you measure again (they come back for editing) or choose Clear Kept Measurements in the menu bar icon's menu.

## Settings

Choose **Settings…** (⌘,) in the menu bar icon's menu for every option, in five tabs (General, Measuring, Colors & Loupe, Grid, Screenshots), including recording a new shortcut; the menu itself has the common ones. Everything is saved in `~/Library/Application Support/PixlSnapz/settings.toml` (Open Settings File in the Settings window), and changes made there by hand apply the next time you measure or open the menu.

```toml
shortcut = "shift+cmd+1"     # modifiers: cmd, shift, opt, ctrl; keys: a to z, 0 to 9, f1 to f12, punctuation, space
units = "points"             # or "pixels", "millimeters", "inches"
tolerance = 8                # 0 to 255; how different a color must be to count as an edge
snap_areas = true
show_hints = true
loupe = false
color = "#FF2D78"            # guide color
show_units = false
show_aspect_ratio = false
freeze = false
screenshot_folder = ""       # empty for the Desktop; "~/Pictures/Measurements" works too
axes = "both"                # or "horizontal", "vertical"
color_format = "hex"         # or "rgb", "hsl", "swiftui", "appkit"
loupe_zoom = 8               # 4, 6, 8, 12, 16, 24, or 32
design_zoom = 100            # percent; lengths are divided by it
screen_ppi = 0.0             # 0 uses the size each display reports
rem_base = 16.0              # points per rem (the root font size), for CSS rem
grid = "off"                 # or "square", "columns"
grid_size = 8.0              # points
grid_columns = 12
grid_gutter = 20.0           # points
grid_margin = 0.0            # points
stamp_screenshots = true     # draw the measurements into screenshots
smooth_edges = false         # find edges on a smoothed screen (photos, gradients)
vision = "normal"            # or "protanopia", "deuteranopia", "tritanopia", "achromatopsia"
disabled_apps = []           # bundle identifiers, such as ["com.figma.Desktop"]
size_format = "plain"        # or "css", "tailwind", "swiftui", "cgsize"
overlay_image = ""           # the design overlay's image file
overlay_visible = false
overlay_opacity = 0.5        # 0 to 1
overlay_blend = "normal"     # or "difference", "multiply", "overlay"
overlay_x = 0.0              # the image's top-left corner, in screen pixels
overlay_y = 0.0
color_shortcut = "shift+cmd+2"  # picks a color; "" for none
hold_keys = "off"            # or "control_option", "option_command", "control_command"
element_snapping = false     # ⌃ also snaps to buttons and fields (needs Accessibility permission)
auto_design_zoom = false     # read the design zoom from Figma or Sketch (needs Accessibility permission)
```

The last session's measurements and guides are kept in `last-session.toml` next to the settings, for R, recent colors in `colors.toml`, saved measurement sets in `sets.toml`, palettes in `palettes.toml`, open rulers in `rulers.toml`, and floating frames in `frames.toml`. The design images used before are listed in the settings, under `overlay_recent`.

## Build and run

Requires an Apple silicon Mac with macOS 14 or later, a Rust toolchain, and Xcode: `build.rs` compiles the Shortcuts actions (`macos/intents/Intents.swift`) with the Swift compiler and generates their metadata with Xcode's App Intents tool. Set `PIXLSNAPZ_NO_INTENTS=1` to build without them. Shortcuts only talks to a copy signed with a team ID (such as a Developer ID), not an ad-hoc signed one.

```sh
cargo run --release            # run from the terminal (Screen Recording then applies to your terminal)
scripts/bundle.sh              # build and sign dist/PixlSnapz.app (Developer ID if present; see scripts/lib.sh)
scripts/make_dmg.sh            # build dist/PixlSnapz-<version>-arm64.dmg and its .sha256, then mount and check it
scripts/dist.sh                # make_dmg.sh, plus a zip and SHA256SUMS.txt: everything a release uploads
scripts/make_icon.sh           # rebuild macos/AppIcon.icns after editing macos/AppIcon.svg (needs librsvg)
open dist/PixlSnapz.app
```

To try a translation, start the app with `-AppleLanguages "(de)"` (or `fr`, `es`). Environment variables for testing: `PIXLSNAPZ_HOME` uses a different settings folder, `PIXLSNAPZ_LOG=pixlsnapz=debug` enables verbose logging, `PIXLSNAPZ_SHOW_SETTINGS=<tab>` (such as `measuring`) opens Settings at that tab on launch, `PIXLSNAPZ_SHOW_COLORS=1` opens the Colors window, and `PIXLSNAPZ_SHOW_RULERS=h:X,Y,LENGTH;v:X,Y,LENGTH` opens rulers at those places (for the README screenshots).

## Development

```sh
cargo test                     # unit tests, plus UI tests that build the real Settings window and render measurements (tests/)
cargo clippy --all-targets
scripts/readme_screenshots.sh  # regenerate docs/screenshots from a demo window (needs cliclick and Accessibility for the terminal)
python3 -I scripts/strings.py  # update the translators' template after changing user-facing text (--check: CI's check)
```

The edge detection (`src/measure.rs`), units (`src/units.rs`), and geometry (`src/geometry.rs`) work on plain numbers and RGBA buffers with no AppKit dependency, so they are fully unit tested. Two UI tests run without the test harness, because AppKit needs the main thread: `tests/settings_layout.rs` builds the real Settings window in every language and checks that no control overlaps another, leaves its tab, or has its text cut off, that VoiceOver can name every control, and that each tab's content matches `tests/snapshots/settings_layout.txt` (after an intended change, review the diff and run `UPDATE_SNAPSHOTS=1 cargo test --test settings_layout`); `tests/overlay_render.rs` renders kept measurements over a made-up screenshot and checks the pixels where outlines, labels, guides, lines, and circles must be, also in high contrast; what measuring shows live (the protractor arc, "=" on equal gaps, and smart guides while drawing), each against a case where it must not appear; and floating rulers at several angles. The rest is AppKit through `objc2`, in the library too so the UI tests can build it (`src/main.rs` is only the command line):

- `src/capture.rs` takes a screenshot of each display with ScreenCaptureKit, and lists other apps' window frames (for ⌃); `src/elements.rs` finds the button or field under the pointer, and a design app's zoom, through the Accessibility API.
- `src/overlay/` shows one transparent, non-activating panel per display: `mod.rs` (starting and ending a session, accessibility), `view.rs` (window, view, and mouse input), `session.rs` (session state and logic), `keys.rs` (keyboard commands), `actions.rs` (copying, contrast, screenshots, and saving sets), `draw.rs` (drawing), `loupe.rs` (the magnifier), and `live.rs` (live mode's repeated captures).
- `src/settings_window/` is the Settings window (`mod.rs`), its shortcut recorder (`recorder.rs`), its app and folder pickers (`pickers.rs`), and the Colors window (`colors.rs`).
- `src/app/` owns the menu bar item, the global shortcuts (Carbon `RegisterEventHotKey`, which needs no extra permission), `pixlsnapz://` links, and alerts (`mod.rs`), the menu (`menu.rs`), and hold to measure (`hold.rs`).
- `src/rulers.rs` is the floating rulers, `src/frames.rs` the floating frames, `src/pins.rs` pinned screenshots, `src/ocr.rs` text recognition, and `src/devices.rs` the device frames' sizes; `src/items.rs` (also the CSV export), `src/color.rs`, and `src/integrations.rs` hold the saved sessions and sets, colors and palettes, and links, as plain, tested code.
- `macos/intents/Intents.swift` is the Shortcuts actions (App Intents), which call the app's link handler; `build.rs` builds them into the app.
- `src/updates.rs` loads Sparkle at runtime.
- `src/i18n.rs` translates text: `t!("…")` for literals (with named `{placeholders}`), `n!("…")` for names translated where shown. The menu, Settings, and alert helpers translate the titles passed to them. `scripts/strings.py` collects all of it, plus the Shortcuts actions' titles and descriptions from `macos/intents/Intents.swift`, into `macos/en.lproj/Localizable.strings`, the template; translations are `macos/<language>.lproj/Localizable.strings` (plus `InfoPlist.strings` for the Screen Recording prompt). To add a language, copy the template there, translate the values, add the language to `CFBundleLocalizations` in `macos/Info.plist`, and run the checks: the Settings layout test also checks every translation for cut-off text.

GitHub Actions runs `cargo fmt --check`, `cargo clippy -D warnings` (debug and release), `cargo test` (including both UI tests), `scripts/strings.py --check`, a bundle build, and `cargo deny check` on every push to main and every pull request.

### Website

The website, [app.mmg-staging.com/pixlsnapz](https://app.mmg-staging.com/pixlsnapz/), is in [`site/pixlsnapz`](site/pixlsnapz): plain HTML, CSS, and a small theme script, with no build step and nothing to install. It follows the shared web design system (light, dark, and high-contrast themes) and the layout of the CleanShotZ, Forkz, and Pasted sites, and its screenshots are `docs/screenshots` as 1200px WebP (`cwebp -q 85 -resize 1200 0`). To try it, serve the folder, for example with `python3 -m http.server`, and open it in a browser. Nothing in CI publishes it. To update the live site, use the [forkz](https://github.com/houseofmackee/forkz) command line tool (0.25 or later) with the saved "mmg-staging.com" site, from the repository root:

```sh
forkz sync --dry-run site/pixlsnapz mmg-staging.com:app/pixlsnapz  # preview
forkz sync site/pixlsnapz mmg-staging.com:app/pixlsnapz            # upload
```

Sync copies new and changed files (by size and date) to the server and deletes nothing; add `--delete`, after a dry run with it, to also remove files that are gone locally. The password comes from the Keychain. A nonzero exit or a "Failed:" line means something didn't upload.

### Releasing

Releases are built and published by GitHub Actions. Move the Unreleased notes in [CHANGELOG.md](CHANGELOG.md) into a section for the new version, bump the version in `Cargo.toml` (and `CFBundleVersion` in `macos/Info.plist`), commit, then push a matching tag:

```sh
git tag vX.Y.Z && git push origin main vX.Y.Z
```

`.github/workflows/release.yml` checks the tag matches `Cargo.toml`, signs with the Developer ID from the repository secrets `DEVELOPER_ID_P12_BASE64` and `DEVELOPER_ID_P12_PASSWORD`, notarizes the app and the DMG with the App Store Connect API key (`NOTARY_API_KEY_BASE64` secret; `APPLE_TEAM_ID`, `NOTARY_KEY_ID`, and `NOTARY_ISSUER_ID` variables), refuses to publish anything Gatekeeper would block, writes the update feed `appcast.xml` signed with the `SPARKLE_PRIVATE_KEY` secret (the EdDSA key in the login Keychain, account `pixlsnapz`; its public half is `SUPublicEDKey` in `macos/Info.plist`), publishes the DMG, zip, `SHA256SUMS.txt`, and `appcast.xml` as a pre-release, and updates the Homebrew cask in [houseofmackee/homebrew-tap](https://github.com/houseofmackee/homebrew-tap) (with the `TAP_DEPLOY_KEY` deploy key). Installed copies are only offered a release once it is a regular release: mark it as one on GitHub, or with `gh release edit vX.Y.Z --prerelease=false --latest`, once the checks in [docs/RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md) are done.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
