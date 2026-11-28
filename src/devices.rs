//! Device frames (W while measuring): the screen sizes of common devices and
//! the usual web breakpoints, to check a design against them. Sizes are in
//! points (CSS pixels), as designs use them.

/// A device's screen or a breakpoint's width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Device {
    pub name: &'static str,
    pub width: f64,
    /// 0 for a breakpoint: the frame reaches the bottom of the screen.
    pub height: f64,
    /// The safe area's insets at the top (status bar, camera) and bottom
    /// (home indicator), in portrait.
    pub safe_top: f64,
    pub safe_bottom: f64,
}

const fn device(name: &'static str, width: f64, height: f64, safe_top: f64, safe_bottom: f64) -> Device {
    Device { name, width, height, safe_top, safe_bottom }
}

const fn breakpoint(name: &'static str, width: f64) -> Device {
    Device { name, width, height: 0.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// What W goes through, in order.
pub const DEVICES: [Device; 11] = [
    device("iPhone SE", 375.0, 667.0, 20.0, 0.0),
    device("iPhone 16", 393.0, 852.0, 59.0, 34.0),
    device("iPhone 16 Pro Max", 440.0, 956.0, 62.0, 34.0),
    device("iPad mini", 744.0, 1133.0, 24.0, 20.0),
    device("iPad Pro 11\"", 834.0, 1210.0, 24.0, 20.0),
    device("Apple Watch 46 mm", 208.0, 248.0, 0.0, 0.0),
    breakpoint("sm", 640.0),
    breakpoint("md", 768.0),
    breakpoint("lg", 1024.0),
    breakpoint("xl", 1280.0),
    breakpoint("2xl", 1536.0),
];

impl Device {
    pub fn is_breakpoint(&self) -> bool {
        self.height == 0.0
    }

    /// "iPhone 16  393 × 852", or "md  768" for a breakpoint.
    pub fn label(&self) -> String {
        if self.is_breakpoint() {
            format!("{}  {}", self.name, self.width)
        } else {
            format!("{}  {} × {}", self.name, self.width, self.height)
        }
    }
}

/// The frame W shows after `current`: the first one, each in turn, and then
/// none.
pub fn next(current: Option<usize>) -> Option<usize> {
    match current {
        None => Some(0),
        Some(i) if i + 1 < DEVICES.len() => Some(i + 1),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_and_labels() {
        let mut i = None;
        for _ in 0..DEVICES.len() {
            i = next(i);
            assert!(i.is_some());
        }
        assert_eq!(next(i), None);
        assert_eq!(DEVICES[1].label(), "iPhone 16  393 × 852");
        assert_eq!(DEVICES[7].label(), "md  768");
        assert!(DEVICES.iter().all(|d| d.safe_top + d.safe_bottom < d.height || d.is_breakpoint()));
    }
}
