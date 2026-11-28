//! Pinned screenshots (⌘P while measuring): an area floats above other
//! windows as a reference while you work. Drag one to move it, scroll over it
//! to fade it (to compare with what is beneath), right-click or press ⌘C to
//! copy it, and double-click it or press Esc or ⌫ to close it.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSBackingStoreType, NSBezierPath, NSColor, NSEvent, NSEventModifierFlags, NSImage, NSMenu, NSMenuItem, NSPanel,
    NSPasteboard, NSPasteboardWriting, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSArray, NSObjectProtocol, NSPoint, NSRect, NSString};

#[derive(Debug, Default)]
pub struct PinIvars {
    image: RefCell<Option<Retained<NSImage>>>,
}

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "PixlSnapzPinView"]
    #[ivars = PinIvars]
    pub struct PinView;

    impl PinView {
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
            let bounds = self.bounds();
            if let Some(image) = self.ivars().image.borrow().as_ref() {
                image.drawInRect(bounds);
            }
            // A thin edge, so a pin stands apart from what it shows.
            let edge = NSBezierPath::bezierPathWithRect(bounds);
            edge.setLineWidth(1.0);
            NSColor::colorWithWhite_alpha(0.5, 0.6).setStroke();
            edge.stroke();
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            if event.clickCount() >= 2 {
                self.close();
            } else if let Some(window) = self.window() {
                window.performWindowDragWithEvent(event);
            }
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            let mtm = self.mtm();
            let menu = NSMenu::new(mtm);
            for (title, tag) in [(n!("Copy Image"), COPY), (n!("Close Pin"), CLOSE), (n!("Close All Pins"), CLOSE_ALL)] {
                // SAFETY: the action exists on this view, which outlives the menu.
                let item = unsafe {
                    NSMenuItem::initWithTitle_action_keyEquivalent(
                        NSMenuItem::alloc(mtm),
                        &NSString::from_str(&crate::i18n::tr(title)),
                        Some(sel!(pinAction:)),
                        &NSString::from_str(""),
                    )
                };
                item.setTag(tag);
                // SAFETY: as above.
                unsafe { item.setTarget(Some(self)) };
                menu.addItem(&item);
            }
            NSMenu::popUpContextMenu_withEvent_forView(&menu, event, self);
        }

        #[unsafe(method(pinAction:))]
        fn pin_action(&self, sender: &NSMenuItem) {
            match sender.tag() {
                COPY => self.copy_image(),
                CLOSE => self.close(),
                CLOSE_ALL => close_all(),
                _ => {}
            }
        }

        /// Scrolling fades the pin (down) or brings it back (up).
        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            if let Some(window) = self.window() {
                let alpha = (window.alphaValue() + event.scrollingDeltaY() * 0.01).clamp(0.2, 1.0);
                window.setAlphaValue(alpha);
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let command = event.modifierFlags().contains(NSEventModifierFlags::Command);
            let key = event.charactersIgnoringModifiers().map(|c| c.to_string().to_lowercase()).unwrap_or_default();
            match event.keyCode() {
                53 | 51 | 117 => self.close(),
                _ if command && key == "c" => self.copy_image(),
                _ => {}
            }
        }

        #[unsafe(method(isAccessibilityElement))]
        fn is_accessibility_element(&self) -> bool {
            true
        }

        #[unsafe(method_id(accessibilityLabel))]
        fn accessibility_label(&self) -> Option<Retained<NSString>> {
            Some(NSString::from_str(&t!("Pinned screenshot")))
        }
    }

    unsafe impl NSObjectProtocol for PinView {}
);

define_class!(
    /// A pin's panel: borderless, yet it can take the keyboard when clicked
    /// (without making PixlSnapz the active app).
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "PixlSnapzPinPanel"]
    pub struct PinPanel;

    impl PinPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            true
        }
    }

    unsafe impl NSObjectProtocol for PinPanel {}
);

const COPY: isize = 1;
const CLOSE: isize = 2;
const CLOSE_ALL: isize = 3;

impl PinView {
    fn copy_image(&self) {
        let Some(image) = self.ivars().image.borrow().clone() else { return };
        let pasteboard = NSPasteboard::generalPasteboard();
        pasteboard.clearContents();
        let objects = NSArray::from_retained_slice(&[ProtocolObject::<dyn NSPasteboardWriting>::from_retained(image)]);
        pasteboard.writeObjects(&objects);
    }

    fn close(&self) {
        let Some(window) = self.window() else { return };
        window.close();
        let closed = Retained::as_ptr(&window).cast::<AnyObject>();
        PINS.with(|p| p.borrow_mut().retain(|w| Retained::as_ptr(w).cast::<AnyObject>() != closed));
    }
}

thread_local! {
    static PINS: RefCell<Vec<Retained<PinPanel>>> = const { RefCell::new(Vec::new()) };
}

/// Pins `image` (its size in points) with its top-left corner at `top_left`
/// (screen points, origin at the bottom left).
pub fn pin(image: Retained<NSImage>, top_left: NSPoint, mtm: MainThreadMarker) {
    let size = image.size();
    let frame = NSRect::new(NSPoint::new(top_left.x, top_left.y - size.height), size);
    // SAFETY: NSPanel's designated initializer.
    let panel: Retained<PinPanel> = unsafe {
        msg_send![PinPanel::alloc(mtm), initWithContentRect: frame,
            styleMask: NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            backing: NSBackingStoreType::Buffered, defer: false]
    };
    // SAFETY: the module keeps the panel.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setHasShadow(true);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    let view = PinView::alloc(mtm).set_ivars(PinIvars::default());
    // SAFETY: NSView's designated initializer.
    let view: Retained<PinView> =
        unsafe { msg_send![super(view), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), size)] };
    *view.ivars().image.borrow_mut() = Some(image);
    panel.setContentView(Some(&view));
    let frame = panel.constrainFrameRect_toScreen(panel.frame(), panel.screen().as_deref());
    panel.setFrame_display(frame, false);
    panel.orderFrontRegardless();
    PINS.with(|p| p.borrow_mut().push(panel));
}

/// Closes every pin.
pub fn close_all() {
    for panel in PINS.with(|p| std::mem::take(&mut *p.borrow_mut())) {
        panel.close();
    }
}

pub fn count() -> usize {
    PINS.with(|p| p.borrow().len())
}
