//! Element snapping: the frame of the button, field, image, or other
//! interface element under the pointer, from the Accessibility API, with
//! what it is and its name (the inspector ⌃ shows). Needs Accessibility
//! permission, so it is opt-in.

use std::ffi::c_void;

use objc2_core_foundation::{CGPoint, CGSize};
use objc2_foundation::{NSDictionary, NSNumber, NSString};

use crate::capture::WindowFrame;

type CFTypeRef = *const c_void;
type AXUIElementRef = *const c_void;
type AXError = i32;

const AX_VALUE_CG_POINT: u32 = 1;
const AX_VALUE_CG_SIZE: u32 = 2;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> bool;
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementCopyElementAtPosition(app: AXUIElementRef, x: f32, y: f32, element: *mut AXUIElementRef) -> AXError;
    fn AXUIElementCopyAttributeValue(element: AXUIElementRef, attribute: CFTypeRef, value: *mut CFTypeRef) -> AXError;
    fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, seconds: f32) -> AXError;
    fn AXUIElementSetAttributeValue(element: AXUIElementRef, attribute: CFTypeRef, value: CFTypeRef) -> AXError;
    fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut c_void) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(value: CFTypeRef);
    fn CFGetTypeID(value: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFArrayGetTypeID() -> usize;
    fn CFArrayGetCount(array: CFTypeRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> CFTypeRef;
    fn CFRetain(value: CFTypeRef) -> CFTypeRef;
}

/// An interface element: its frame (global, top-left origin, in points),
/// its role ("button"), and its name ("Save"), either possibly empty.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub frame: WindowFrame,
    pub role: String,
    pub name: String,
}

impl Element {
    /// "button: Save", "button", or "Save"; `None` when both are empty.
    pub fn label(&self) -> Option<String> {
        describe(&self.role, &self.name)
    }
}

/// An element's role and name for the inspector, the name shortened to 40
/// characters and on one line.
pub fn describe(role: &str, name: &str) -> Option<String> {
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let name =
        if name.chars().count() > 40 { format!("{}…", name.chars().take(39).collect::<String>()) } else { name };
    match (role.trim().is_empty(), name.is_empty()) {
        (true, true) => None,
        (false, true) => Some(role.trim().to_string()),
        (true, false) => Some(name),
        (false, false) => Some(format!("{}: {name}", role.trim())),
    }
}

/// Whether PixlSnapz may use the Accessibility API. With `ask`, macOS shows
/// its prompt (once) to allow it in System Settings.
pub fn trusted(ask: bool) -> bool {
    let key = NSString::from_str("AXTrustedCheckOptionPrompt");
    let options = NSDictionary::from_slices(&[&*key], &[&*NSNumber::new_bool(ask)]);
    // SAFETY: an NSDictionary is a CFDictionary; the call does not keep it.
    unsafe { AXIsProcessTrustedWithOptions((&*options as *const NSDictionary<NSString, NSNumber>).cast()) }
}

/// Releases a Core Foundation object when dropped.
struct Owned(CFTypeRef);

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: an object this module got with a Create or Copy call.
            unsafe { CFRelease(self.0) };
        }
    }
}

fn attribute(element: AXUIElementRef, name: &str, kind: u32, out: *mut c_void) -> bool {
    let name = NSString::from_str(name);
    let mut value: CFTypeRef = std::ptr::null();
    // SAFETY: a valid element and attribute name (NSString is a CFString).
    let error = unsafe { AXUIElementCopyAttributeValue(element, (&*name as *const NSString).cast(), &mut value) };
    let value = Owned(value);
    // SAFETY: `out` points to a value of the type `kind` names.
    error == 0 && !value.0.is_null() && unsafe { AXValueGetValue(value.0, kind, out) }
}

/// A text attribute of `element` (empty when it has none, or no text).
fn text_attribute(element: AXUIElementRef, name: &str) -> String {
    let name = NSString::from_str(name);
    let mut value: CFTypeRef = std::ptr::null();
    // SAFETY: a valid element and attribute name (NSString is a CFString).
    let error = unsafe { AXUIElementCopyAttributeValue(element, (&*name as *const NSString).cast(), &mut value) };
    let value = Owned(value);
    // SAFETY: checking the type of an object this module owns.
    if error != 0 || value.0.is_null() || unsafe { CFGetTypeID(value.0) != CFStringGetTypeID() } {
        return String::new();
    }
    // SAFETY: a CFString is an NSString, alive while `value` is.
    unsafe { (*value.0.cast::<NSString>()).to_string() }
}

/// The element at `(x, y)` (global points, top-left origin) in app `pid`.
/// Asking the app (not the whole system) skips PixlSnapz's own overlay,
/// which is on top. `None` without permission or for elements that fill
/// most of the window anyway.
pub fn element_at(pid: i32, x: f64, y: f64, window: &WindowFrame) -> Option<Element> {
    if pid <= 0 {
        return None;
    }
    // SAFETY: plain Accessibility calls; every object is released by `Owned`.
    let app = Owned(unsafe { AXUIElementCreateApplication(pid) });
    // A slow or hung app must not stall measuring.
    // SAFETY: as above.
    unsafe { AXUIElementSetMessagingTimeout(app.0, 0.1) };
    let mut element: AXUIElementRef = std::ptr::null();
    // SAFETY: as above.
    let error = unsafe { AXUIElementCopyElementAtPosition(app.0, x as f32, y as f32, &mut element) };
    let element = Owned(element);
    if error != 0 || element.0.is_null() {
        return None;
    }
    let mut origin = CGPoint::default();
    let mut size = CGSize::default();
    if !attribute(element.0, "AXPosition", AX_VALUE_CG_POINT, (&mut origin as *mut CGPoint).cast())
        || !attribute(element.0, "AXSize", AX_VALUE_CG_SIZE, (&mut size as *mut CGSize).cast())
        || size.width < 2.0
        || size.height < 2.0
    {
        return None;
    }
    // The window itself or a pane filling it: the window frame says as much.
    if size.width * size.height >= 0.9 * window.width * window.height {
        return None;
    }
    let role = text_attribute(element.0, "AXRoleDescription");
    let role =
        if role.is_empty() { text_attribute(element.0, "AXRole").trim_start_matches("AX").to_string() } else { role };
    let name = ["AXTitle", "AXDescription", "AXValue", "AXHelp"]
        .iter()
        .map(|a| text_attribute(element.0, a))
        .find(|t| !t.trim().is_empty())
        .unwrap_or_default();
    Some(Element {
        frame: WindowFrame { x: origin.x, y: origin.y, width: size.width, height: size.height, pid },
        role,
        name,
    })
}

/// The design apps whose zoom PixlSnapz can read, by bundle identifier,
/// with their names.
pub const DESIGN_APPS: [(&str, &str); 2] = [("com.figma.Desktop", "Figma"), ("com.bohemiancoding.sketch3", "Sketch")];

/// A zoom level as design apps show it ("150%", "66.7 %"), in whole percent.
pub fn parse_zoom(text: &str) -> Option<u32> {
    let number = text.trim().strip_suffix('%')?.trim();
    if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let value: f64 = number.parse().ok()?;
    (1.0..=25600.0).contains(&value).then(|| value.round() as u32)
}

/// A copied attribute value (released when dropped).
fn copy_attribute(element: AXUIElementRef, name: &str) -> Owned {
    let name = NSString::from_str(name);
    let mut value: CFTypeRef = std::ptr::null();
    // SAFETY: a valid element and attribute name (NSString is a CFString).
    let error = unsafe { AXUIElementCopyAttributeValue(element, (&*name as *const NSString).cast(), &mut value) };
    if error != 0 {
        return Owned(std::ptr::null());
    }
    Owned(value)
}

/// The zoom level shown in the front window of app `pid` (Figma or
/// Sketch): the first text like "150%" in its interface, looked for among
/// at most a few thousand elements. Electron apps such as Figma build their
/// accessibility tree only when asked, so the first try may find nothing.
/// Call it off the main thread: it can take a moment.
pub fn design_zoom(pid: i32) -> Option<u32> {
    if pid <= 0 {
        return None;
    }
    // SAFETY: plain Accessibility calls; every object is released by `Owned`.
    let app = Owned(unsafe { AXUIElementCreateApplication(pid) });
    // SAFETY: as above.
    unsafe { AXUIElementSetMessagingTimeout(app.0, 0.25) };
    let manual = NSString::from_str("AXManualAccessibility");
    let yes = NSNumber::new_bool(true);
    // SAFETY: an NSNumber made from a bool is a CFBoolean; the call does not keep it.
    unsafe {
        AXUIElementSetAttributeValue(app.0, (&*manual as *const NSString).cast(), (&*yes as *const NSNumber).cast())
    };
    let window = copy_attribute(app.0, "AXFocusedWindow");
    if window.0.is_null() {
        return None;
    }
    let mut queue = std::collections::VecDeque::new();
    // SAFETY: retained here, released by the `Owned` in the queue.
    queue.push_back(Owned(unsafe { CFRetain(window.0) }));
    let mut seen = 0;
    while let Some(element) = queue.pop_front() {
        seen += 1;
        if seen > 4000 {
            break;
        }
        for attribute in ["AXValue", "AXTitle", "AXDescription"] {
            if let Some(zoom) = parse_zoom(&text_attribute(element.0, attribute)) {
                return Some(zoom);
            }
        }
        let children = copy_attribute(element.0, "AXChildren");
        // SAFETY: checking the type of an object this module owns.
        if children.0.is_null() || unsafe { CFGetTypeID(children.0) != CFArrayGetTypeID() } {
            continue;
        }
        // SAFETY: a CFArray of elements, alive while `children` is.
        unsafe {
            for i in 0..CFArrayGetCount(children.0) {
                queue.push_back(Owned(CFRetain(CFArrayGetValueAtIndex(children.0, i))));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_zoom_levels() {
        assert_eq!(parse_zoom("150%"), Some(150));
        assert_eq!(parse_zoom(" 66.7 % "), Some(67));
        assert_eq!(parse_zoom("100"), None);
        assert_eq!(parse_zoom("-5%"), None);
        assert_eq!(parse_zoom("Opacity 50%"), None);
        assert_eq!(parse_zoom("%"), None);
    }

    #[test]
    fn describes_elements() {
        assert_eq!(describe("button", "Save").as_deref(), Some("button: Save"));
        assert_eq!(describe("text field", "").as_deref(), Some("text field"));
        assert_eq!(describe("", "  Two\n lines ").as_deref(), Some("Two lines"));
        assert_eq!(describe(" ", ""), None);
        let long = "x".repeat(50);
        assert_eq!(describe("", &long).unwrap().chars().count(), 40);
    }
}
