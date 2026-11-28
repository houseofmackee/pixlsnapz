//! Floating frames (⇧B while measuring): a kept box becomes an outline that
//! floats above other windows, with its size, to line things up against it
//! while you work. Clicks inside go through to what is beneath; drag the
//! outline to move it and the bottom-right corner to resize it. A clicked
//! frame takes the arrow keys (⇧: ten points) and ⌫ to close it, and its menu
//! adds a grid (thirds or 8 points). Frames are saved in `frames.toml` and
//! come back at launch.

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSBackingStoreType, NSBezierPath, NSColor, NSEvent, NSEventModifierFlags, NSFont, NSFontAttributeName,
    NSForegroundColorAttributeName, NSMenu, NSMenuItem, NSPanel, NSStringDrawing, NSView, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::{NSDictionary, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSTimer};
use serde::{Deserialize, Serialize};

use crate::settings::{Settings, Units};
use crate::units::Scale;

/// The band around the outline (in points) that takes the mouse.
const EDGE: f64 = 6.0;
/// The bottom-right corner's grip, in points.
const CORNER: f64 = 14.0;
/// The smallest frame, in points.
const MIN_SIZE: f64 = 16.0;

/// The grid drawn in a frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameGrid {
    #[default]
    None,
    /// Lines at a third and two thirds each way.
    Thirds,
    /// Lines every 8 points.
    Eight,
}

/// A frame as saved: its rectangle in screen points (origin at the bottom
/// left of the main screen) and its grid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedFrame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default, skip_serializing_if = "is_none")]
    pub grid: FrameGrid,
}

fn is_none(g: &FrameGrid) -> bool {
    *g == FrameGrid::None
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedFrames {
    #[serde(default)]
    pub frames: Vec<SavedFrame>,
}

impl SavedFrames {
    pub fn path() -> std::path::PathBuf {
        Settings::path().with_file_name("frames.toml")
    }

    pub fn load_from(path: &std::path::Path) -> SavedFrames {
        std::fs::read_to_string(path).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save_to(&self, path: &std::path::Path) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, toml::to_string(self)?)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
}

/// What a press at `(x, y)` takes hold of in a frame of `size` (points,
/// from the panel's top-left, the outline `EDGE` in from each side):
/// `Some(true)` the resize corner, `Some(false)` the outline, `None` the
/// inside, which lets clicks through.
pub fn grip_at(x: f64, y: f64, width: f64, height: f64) -> Option<bool> {
    let (w, h) = (width - 2.0 * EDGE, height - 2.0 * EDGE);
    let (u, v) = (x - EDGE, y - EDGE);
    if u > w - CORNER && v > h - CORNER && u <= w + EDGE && v <= h + EDGE {
        return Some(true);
    }
    let near_x = u.abs() <= EDGE || (u - w).abs() <= EDGE;
    let near_y = v.abs() <= EDGE || (v - h).abs() <= EDGE;
    let inside_x = u >= -EDGE && u <= w + EDGE;
    let inside_y = v >= -EDGE && v <= h + EDGE;
    ((near_x && inside_y) || (near_y && inside_x)).then_some(false)
}

#[derive(Debug, Clone, Copy)]
enum Gesture {
    /// Resizing: the size and the pointer (screen points) when it started.
    Resize { size: (f64, f64), from: (f64, f64), top: f64 },
}

#[derive(Debug, Default)]
pub struct FrameIvars {
    grid: Cell<FrameGrid>,
    gesture: Cell<Option<Gesture>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "PixlSnapzFrameView"]
    #[ivars = FrameIvars]
    pub struct FrameView;

    impl FrameView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            self.draw();
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            let p = self.convertPoint_fromView(event.locationInWindow(), None);
            let size = self.bounds().size;
            match grip_at(p.x, p.y, size.width, size.height) {
                Some(true) => {
                    let Some(window) = self.window() else { return };
                    let f = window.frame();
                    let m = NSEvent::mouseLocation();
                    let gesture = Gesture::Resize {
                        size: (f.size.width, f.size.height),
                        from: (m.x, m.y),
                        top: f.origin.y + f.size.height,
                    };
                    self.ivars().gesture.set(Some(gesture));
                }
                _ => {
                    if let Some(window) = self.window() {
                        window.performWindowDragWithEvent(event);
                    }
                }
            }
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, _event: &NSEvent) {
            let Some(Gesture::Resize { size, from, top }) = self.ivars().gesture.get() else { return };
            let Some(window) = self.window() else { return };
            let m = NSEvent::mouseLocation();
            let min = MIN_SIZE + 2.0 * EDGE;
            let w = (size.0 + m.x - from.0).max(min).round();
            let h = (size.1 - (m.y - from.1)).max(min).round();
            let x = window.frame().origin.x;
            // The top stays where it is; the bottom-right corner follows.
            window.setFrame_display(NSRect::new(NSPoint::new(x, top - h), NSSize::new(w, h)), true);
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _event: &NSEvent) {
            self.ivars().gesture.set(None);
            save();
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            let mtm = self.mtm();
            let menu = NSMenu::new(mtm);
            let grid = self.ivars().grid.get();
            let entries = [
                (n!("Grid: Thirds"), THIRDS, grid == FrameGrid::Thirds),
                (n!("Grid: 8 pt"), EIGHT, grid == FrameGrid::Eight),
                ("", 0, false),
                (n!("Close Frame"), CLOSE, false),
                (n!("Close All Frames"), CLOSE_ALL, false),
            ];
            for (title, tag, on) in entries {
                if title.is_empty() {
                    menu.addItem(&NSMenuItem::separatorItem(mtm));
                    continue;
                }
                // SAFETY: the action exists on this view, which outlives the menu.
                let item = unsafe {
                    NSMenuItem::initWithTitle_action_keyEquivalent(
                        NSMenuItem::alloc(mtm),
                        &NSString::from_str(&crate::i18n::tr(title)),
                        Some(sel!(frameAction:)),
                        &NSString::from_str(""),
                    )
                };
                item.setTag(tag);
                // SAFETY: as above.
                unsafe { item.setTarget(Some(self)) };
                if on {
                    item.setState(objc2_app_kit::NSControlStateValueOn);
                }
                menu.addItem(&item);
            }
            NSMenu::popUpContextMenu_withEvent_forView(&menu, event, self);
        }

        #[unsafe(method(frameAction:))]
        fn frame_action(&self, sender: &NSMenuItem) {
            self.action(sender.tag());
        }

        /// Arrow keys move the frame (⇧: ten points); ⌫ and Esc close it.
        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let step = if event.modifierFlags().contains(NSEventModifierFlags::Shift) { 10.0 } else { 1.0 };
            let (dx, dy) = match event.keyCode() {
                123 => (-step, 0.0),
                124 => (step, 0.0),
                125 => (0.0, -step),
                126 => (0.0, step),
                51 | 117 | 53 => {
                    self.action(CLOSE);
                    return;
                }
                _ => return,
            };
            if let Some(window) = self.window() {
                let mut frame = window.frame();
                frame.origin.x += dx;
                frame.origin.y += dy;
                window.setFrame_display(frame, true);
                save();
            }
        }

        #[unsafe(method(isAccessibilityElement))]
        fn is_accessibility_element(&self) -> bool {
            true
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&t!("Floating frame, {size}", size = self.size_text())))
        }
    }

    unsafe impl NSObjectProtocol for FrameView {}
);

define_class!(
    /// A frame's panel: borderless, yet it can take the keyboard when
    /// clicked (without making PixlSnapz the active app).
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "PixlSnapzFramePanel"]
    pub struct FramePanel;

    impl FramePanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            true
        }
    }

    unsafe impl NSObjectProtocol for FramePanel {}
);

const THIRDS: isize = 1;
const EIGHT: isize = 2;
const CLOSE: isize = 3;
const CLOSE_ALL: isize = 4;

/// The guide color from the settings.
fn accent(alpha: f64) -> Retained<NSColor> {
    let [r, g, b] = Settings::load().rgb();
    NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, alpha)
}

impl FrameView {
    /// The frame's size in the chosen units: "320 × 180 pt".
    fn size_text(&self) -> String {
        let settings = Settings::load();
        let size = self.bounds().size;
        let px_per_pt = self.window().and_then(|w| w.screen()).map_or(2.0, |s| s.backingScaleFactor());
        let scale = Scale::new(px_per_pt, 0, 0.0, settings.screen_ppi, 100).with_rem(settings.rem_base);
        let units = settings.units;
        let v = |pt: f64| scale.format((pt - 2.0 * EDGE) * px_per_pt, units, false);
        let suffix = if units == Units::Pixels { "px" } else { units.suffix() };
        format!("{} × {} {suffix}", v(size.width), v(size.height))
    }

    fn draw(&self) {
        let size = self.bounds().size;
        let inner =
            NSRect::new(NSPoint::new(EDGE, EDGE), NSSize::new(size.width - 2.0 * EDGE, size.height - 2.0 * EDGE));
        accent(0.06).setFill();
        NSBezierPath::fillRect(inner);
        // The grid.
        let grid = NSBezierPath::bezierPath();
        grid.setLineWidth(0.5);
        let lines = |count: usize, step: f64, along_x: bool| {
            for k in 1..count {
                let d = k as f64 * step;
                if along_x {
                    grid.moveToPoint(NSPoint::new(inner.origin.x + d, inner.origin.y));
                    grid.lineToPoint(NSPoint::new(inner.origin.x + d, inner.origin.y + inner.size.height));
                } else {
                    grid.moveToPoint(NSPoint::new(inner.origin.x, inner.origin.y + d));
                    grid.lineToPoint(NSPoint::new(inner.origin.x + inner.size.width, inner.origin.y + d));
                }
            }
        };
        match self.ivars().grid.get() {
            FrameGrid::None => {}
            FrameGrid::Thirds => {
                lines(3, inner.size.width / 3.0, true);
                lines(3, inner.size.height / 3.0, false);
            }
            FrameGrid::Eight => {
                lines((inner.size.width / 8.0).ceil() as usize, 8.0, true);
                lines((inner.size.height / 8.0).ceil() as usize, 8.0, false);
            }
        }
        accent(0.45).setStroke();
        grid.stroke();
        // The outline and the resize corner.
        let outline = NSBezierPath::bezierPathWithRect(inner);
        outline.setLineWidth(1.0);
        accent(1.0).setStroke();
        outline.stroke();
        let corner = NSBezierPath::bezierPath();
        let (x1, y1) = (inner.origin.x + inner.size.width, inner.origin.y + inner.size.height);
        corner.moveToPoint(NSPoint::new(x1 - 10.0, y1 + 3.0));
        corner.lineToPoint(NSPoint::new(x1 + 3.0, y1 + 3.0));
        corner.lineToPoint(NSPoint::new(x1 + 3.0, y1 - 10.0));
        corner.setLineWidth(2.5);
        corner.stroke();
        // The size, in a label at the top left (inside, if it fits).
        let text = NSString::from_str(&self.size_text());
        let font = NSFont::monospacedDigitSystemFontOfSize_weight(10.0, 0.0);
        let white = NSColor::whiteColor();
        // SAFETY: static attribute name constants.
        let keys = unsafe { [NSFontAttributeName, NSForegroundColorAttributeName] };
        let values: [&AnyObject; 2] = [&font, &white];
        let attrs = NSDictionary::from_slices(&keys, &values);
        // SAFETY: the attributes have the expected types.
        let t = unsafe { text.sizeWithAttributes(Some(&attrs)) };
        if t.width + 10.0 < inner.size.width && t.height + 6.0 < inner.size.height {
            let label = NSRect::new(
                NSPoint::new(inner.origin.x + 1.0, inner.origin.y + 1.0),
                NSSize::new(t.width + 8.0, t.height + 2.0),
            );
            accent(1.0).setFill();
            NSBezierPath::fillRect(label);
            // SAFETY: as above.
            unsafe {
                text.drawAtPoint_withAttributes(NSPoint::new(label.origin.x + 4.0, label.origin.y + 1.0), Some(&attrs))
            };
        }
    }

    fn action(&self, tag: isize) {
        match tag {
            THIRDS | EIGHT => {
                let chosen = if tag == THIRDS { FrameGrid::Thirds } else { FrameGrid::Eight };
                let grid = if self.ivars().grid.get() == chosen { FrameGrid::None } else { chosen };
                self.ivars().grid.set(grid);
                self.setNeedsDisplay(true);
                save();
            }
            CLOSE => {
                let Some(window) = self.window() else { return };
                window.close();
                let closed = Retained::as_ptr(&window).cast::<AnyObject>();
                FRAMES.with(|f| f.borrow_mut().retain(|w| Retained::as_ptr(w).cast::<AnyObject>() != closed));
                save();
            }
            CLOSE_ALL => close_all(),
            _ => {}
        }
    }
}

thread_local! {
    static FRAMES: RefCell<Vec<Retained<FramePanel>>> = const { RefCell::new(Vec::new()) };
    /// What `frames.toml` holds, to save only changes.
    static SAVED: RefCell<Vec<SavedFrame>> = const { RefCell::new(Vec::new()) };
    static TIMER: RefCell<Option<Retained<NSTimer>>> = const { RefCell::new(None) };
}

/// Floats a frame around `rect` (screen points, origin at the bottom left).
pub fn float(rect: NSRect, mtm: MainThreadMarker) {
    let saved = SavedFrame {
        x: rect.origin.x,
        y: rect.origin.y,
        width: rect.size.width,
        height: rect.size.height,
        grid: FrameGrid::None,
    };
    open(saved, mtm);
    save();
}

fn open(f: SavedFrame, mtm: MainThreadMarker) {
    let frame = NSRect::new(
        NSPoint::new(f.x - EDGE, f.y - EDGE),
        NSSize::new(f.width.max(MIN_SIZE) + 2.0 * EDGE, f.height.max(MIN_SIZE) + 2.0 * EDGE),
    );
    // SAFETY: NSPanel's designated initializer.
    let panel: Retained<FramePanel> = unsafe {
        msg_send![FramePanel::alloc(mtm), initWithContentRect: frame,
            styleMask: NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            backing: NSBackingStoreType::Buffered, defer: false]
    };
    // SAFETY: the module keeps the panel.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    let view = FrameView::alloc(mtm).set_ivars(FrameIvars::default());
    // SAFETY: NSView's designated initializer.
    let view: Retained<FrameView> =
        unsafe { msg_send![super(view), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), frame.size)] };
    view.ivars().grid.set(f.grid);
    view.setAutoresizingMask(
        objc2_app_kit::NSAutoresizingMaskOptions::ViewWidthSizable
            | objc2_app_kit::NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    panel.setContentView(Some(&view));
    panel.orderFrontRegardless();
    FRAMES.with(|r| r.borrow_mut().push(panel));
    start_timer();
}

/// Closes every frame.
pub fn close_all() {
    for panel in FRAMES.with(|f| std::mem::take(&mut *f.borrow_mut())) {
        panel.close();
    }
    save();
}

pub fn count() -> usize {
    FRAMES.with(|f| f.borrow().len())
}

/// The frames on screen, as saved.
fn snapshot() -> Vec<SavedFrame> {
    FRAMES.with(|f| {
        f.borrow()
            .iter()
            .filter_map(|panel| {
                let view = panel.contentView()?.downcast::<FrameView>().ok()?;
                let r = panel.frame();
                Some(SavedFrame {
                    x: r.origin.x + EDGE,
                    y: r.origin.y + EDGE,
                    width: r.size.width - 2.0 * EDGE,
                    height: r.size.height - 2.0 * EDGE,
                    grid: view.ivars().grid.get(),
                })
            })
            .collect()
    })
}

/// Saves the frames if they changed since the last save.
fn save() {
    let now = snapshot();
    if SAVED.with(|s| *s.borrow() == now) {
        return;
    }
    if let Err(e) = (SavedFrames { frames: now.clone() }).save_to(&SavedFrames::path()) {
        tracing::warn!("saving the frames: {e:#}");
    }
    SAVED.with(|s| *s.borrow_mut() = now);
}

/// Opens the frames saved last time (at launch).
pub fn restore(mtm: MainThreadMarker) {
    for f in SavedFrames::load_from(&SavedFrames::path()).frames {
        open(f, mtm);
    }
    FRAMES.with(|f| {
        for panel in f.borrow().iter() {
            let frame = panel.constrainFrameRect_toScreen(panel.frame(), panel.screen().as_deref());
            panel.setFrame_display(frame, false);
        }
    });
    SAVED.with(|s| *s.borrow_mut() = snapshot());
}

/// While there are frames: clicks go through a frame except on its outline
/// (macOS would send clicks on the transparent inside to the frame), and
/// moved frames are saved once the mouse is up.
fn start_timer() {
    if TIMER.with(|t| t.borrow().is_some()) {
        return;
    }
    let block = RcBlock::new(move |timer: NonNull<NSTimer>| {
        if count() == 0 {
            // SAFETY: the timer calling this block.
            unsafe { timer.as_ref() }.invalidate();
            TIMER.with(|t| *t.borrow_mut() = None);
            return;
        }
        if NSEvent::pressedMouseButtons() != 0 {
            return;
        }
        save();
        let m = NSEvent::mouseLocation();
        FRAMES.with(|f| {
            for panel in f.borrow().iter() {
                let r = panel.frame();
                let on_edge =
                    grip_at(m.x - r.origin.x, r.origin.y + r.size.height - m.y, r.size.width, r.size.height).is_some();
                if panel.ignoresMouseEvents() == on_edge {
                    panel.setIgnoresMouseEvents(!on_edge);
                }
            }
        });
    });
    // SAFETY: a repeating timer on the main run loop; it stops itself.
    let timer = unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0 / 20.0, true, &block) };
    TIMER.with(|t| *t.borrow_mut() = Some(timer));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grips() {
        // A 100 × 60 frame: its panel is 112 × 72.
        let (w, h) = (112.0, 72.0);
        assert_eq!(grip_at(56.0, 36.0, w, h), None, "inside");
        assert_eq!(grip_at(6.0, 36.0, w, h), Some(false), "left edge");
        assert_eq!(grip_at(56.0, 1.0, w, h), Some(false), "top edge");
        assert_eq!(grip_at(105.0, 65.0, w, h), Some(true), "corner");
        assert_eq!(grip_at(100.0, 60.0, w, h), Some(true), "corner, inside");
        assert_eq!(grip_at(200.0, 36.0, w, h), None, "outside");
    }

    #[test]
    fn saves_frames() {
        let frames = SavedFrames {
            frames: vec![
                SavedFrame { x: 10.0, y: 20.0, width: 300.0, height: 200.0, grid: FrameGrid::None },
                SavedFrame { x: 0.5, y: 0.0, width: 50.0, height: 40.0, grid: FrameGrid::Thirds },
            ],
        };
        let text = toml::to_string(&frames).unwrap();
        assert_eq!(text.matches("grid").count(), 1, "{text}");
        let dir = std::env::temp_dir().join(format!("pixlsnapz-frames-{}", std::process::id()));
        let path = dir.join("frames.toml");
        frames.save_to(&path).unwrap();
        assert_eq!(SavedFrames::load_from(&path), frames);
        std::fs::remove_dir_all(&dir).ok();
    }
}
