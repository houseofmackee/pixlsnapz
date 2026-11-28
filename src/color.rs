//! Color formats for copying, and the average color of an area.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::measure::{Frame, PxRect};
use crate::settings::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColorFormat {
    /// `#1A2B3C`
    #[default]
    Hex,
    /// `rgb(26, 43, 60)`
    Rgb,
    /// `hsl(210, 40%, 17%)`
    Hsl,
    /// `hsb(210, 57%, 24%)` (hue, saturation, brightness, as in design apps)
    Hsb,
    /// `lab(17.62% -1.41 -17.61)` (CIE Lab, D50, as in CSS)
    Lab,
    /// `oklch(27.15% 0.0469 252.7)` (as in CSS)
    Oklch,
    /// `Color(red: 0.102, green: 0.169, blue: 0.235)`
    SwiftUI,
    /// `NSColor(srgbRed: 0.102, green: 0.169, blue: 0.235, alpha: 1)`
    AppKit,
}

impl ColorFormat {
    pub const ALL: [ColorFormat; 8] = [
        ColorFormat::Hex,
        ColorFormat::Rgb,
        ColorFormat::Hsl,
        ColorFormat::Hsb,
        ColorFormat::Lab,
        ColorFormat::Oklch,
        ColorFormat::SwiftUI,
        ColorFormat::AppKit,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ColorFormat::Hex => "Hex",
            ColorFormat::Rgb => "RGB",
            ColorFormat::Hsl => "HSL",
            ColorFormat::Hsb => "HSB",
            ColorFormat::Lab => "LAB",
            ColorFormat::Oklch => "OKLCH",
            ColorFormat::SwiftUI => "SwiftUI",
            ColorFormat::AppKit => "AppKit",
        }
    }

    pub fn next(self) -> ColorFormat {
        let i = ColorFormat::ALL.iter().position(|f| *f == self).unwrap_or(0);
        ColorFormat::ALL[(i + 1) % ColorFormat::ALL.len()]
    }

    /// A compact form for the loupe: the code formats are too long to show
    /// in full, so they show just their three values.
    pub fn short(self, rgb: [u8; 3]) -> String {
        match self {
            ColorFormat::SwiftUI | ColorFormat::AppKit => {
                let unit = |v: u8| format!("{:.3}", f64::from(v) / 255.0);
                format!("{} {}, {}, {}", self.name(), unit(rgb[0]), unit(rgb[1]), unit(rgb[2]))
            }
            _ => self.format(rgb),
        }
    }

    pub fn format(self, [r, g, b]: [u8; 3]) -> String {
        let unit = |v: u8| {
            let s = format!("{:.3}", f64::from(v) / 255.0);
            // "1.000" and "0.000" read better as "1" and "0".
            match s.as_str() {
                "1.000" => "1".to_string(),
                "0.000" => "0".to_string(),
                _ => s,
            }
        };
        match self {
            ColorFormat::Hex => format!("#{r:02X}{g:02X}{b:02X}"),
            ColorFormat::Rgb => format!("rgb({r}, {g}, {b})"),
            ColorFormat::Hsl => {
                let (h, s, l) = hsl([r, g, b]);
                format!("hsl({h}, {s}%, {l}%)")
            }
            ColorFormat::Hsb => {
                let (h, s, v) = hsb([r, g, b]);
                format!("hsb({h}, {s}%, {v}%)")
            }
            ColorFormat::Lab => {
                let (l, a, b) = lab([r, g, b]);
                format!("lab({}% {} {})", round_to(l, 2), round_to(a, 2), round_to(b, 2))
            }
            ColorFormat::Oklch => {
                let (l, c, h) = oklch([r, g, b]);
                format!("oklch({}% {} {})", round_to(l * 100.0, 2), round_to(c, 4), round_to(h, 1))
            }
            ColorFormat::SwiftUI => format!("Color(red: {}, green: {}, blue: {})", unit(r), unit(g), unit(b)),
            ColorFormat::AppKit => {
                format!("NSColor(srgbRed: {}, green: {}, blue: {}, alpha: 1)", unit(r), unit(g), unit(b))
            }
        }
    }
}

/// Hue in degrees, saturation and lightness in percent, rounded.
pub fn hsl([r, g, b]: [u8; 3]) -> (u32, u32, u32) {
    let (r, g, b) = (f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d == 0.0 {
        return (0, 0, (l * 100.0).round() as u32);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    ((h.round() as u32) % 360, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
}

/// `v` rounded to `places` decimals, without trailing zeros or "-0".
fn round_to(v: f64, places: i32) -> String {
    let f = 10f64.powi(places);
    let r = (v * f).round() / f;
    let r = if r == 0.0 { 0.0 } else { r };
    let s = format!("{r:.*}", places as usize);
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Hue (degrees), saturation, and brightness (percent).
pub fn hsb([r, g, b]: [u8; 3]) -> (u32, u32, u32) {
    let (r, g, b) = (f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    ((h.round() as u32) % 360, (s * 100.0).round() as u32, (max * 100.0).round() as u32)
}

/// CIE Lab (D50, as CSS's `lab()`): lightness in percent, a, and b.
pub fn lab(rgb: [u8; 3]) -> (f64, f64, f64) {
    let [r, g, b] = rgb.map(to_linear);
    // Linear sRGB to XYZ (D50, Bradford-adapted), as in CSS Color 4.
    let x = 0.436_065_746_874_269_4 * r + 0.385_151_509_590_159_6 * g + 0.143_078_419_965_138_7 * b;
    let y = 0.222_493_177_110_565_2 * r + 0.716_887_087_183_470_9 * g + 0.060_619_806_801_940_93 * b;
    let z = 0.013_923_904_500_943_47 * r + 0.097_081_285_665_746_34 * g + 0.714_099_358_400_515_5 * b;
    let (xn, zn) = (0.3457 / 0.3585, (1.0 - 0.3457 - 0.3585) / 0.3585);
    let f = |t: f64| {
        let e = 216.0 / 24389.0;
        let k = 24389.0 / 27.0;
        if t > e { t.cbrt() } else { (k * t + 16.0) / 116.0 }
    };
    let (fx, fy, fz) = (f(x / xn), f(y), f(z / zn));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

/// OKLCH: lightness (0 to 1), chroma, and hue in degrees.
pub fn oklch(rgb: [u8; 3]) -> (f64, f64, f64) {
    let [r, g, b] = rgb.map(to_linear);
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let ok_l = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    let a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let bb = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
    let c = a.hypot(bb);
    // Grays have no hue.
    let h = if c < 1e-4 { 0.0 } else { bb.atan2(a).to_degrees().rem_euclid(360.0) };
    (ok_l, if c < 1e-4 { 0.0 } else { c }, h)
}

/// The APCA lightness contrast (Lc, about -108 to 106) of `text` on
/// `background`, as in WCAG 3 drafts (APCA 0.0.98G). Positive for dark text
/// on a light background, negative for light text on dark.
pub fn apca(text: [u8; 3], background: [u8; 3]) -> f64 {
    let y = |[r, g, b]: [u8; 3]| {
        let c = |v: u8| (f64::from(v) / 255.0).powf(2.4);
        let y = 0.2126729 * c(r) + 0.7151522 * c(g) + 0.0721750 * c(b);
        if y < 0.022 { y + (0.022 - y).powf(1.414) } else { y }
    };
    let (yt, yb) = (y(text), y(background));
    if (yb - yt).abs() < 0.0005 {
        return 0.0;
    }
    let out = if yb > yt {
        let sapc = (yb.powf(0.56) - yt.powf(0.57)) * 1.14;
        if sapc < 0.1 { 0.0 } else { sapc - 0.027 }
    } else {
        let sapc = (yb.powf(0.65) - yt.powf(0.62)) * 1.14;
        if sapc > -0.1 { 0.0 } else { sapc + 0.027 }
    };
    out * 100.0
}

fn to_linear(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(l: f64) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0).round() as u8
}

/// A color vision deficiency to simulate in the loupe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Vision {
    #[default]
    Normal,
    /// No red cones.
    Protanopia,
    /// No green cones.
    Deuteranopia,
    /// No blue cones.
    Tritanopia,
    /// No color at all.
    Achromatopsia,
}

impl Vision {
    pub const ALL: [Vision; 5] =
        [Vision::Normal, Vision::Protanopia, Vision::Deuteranopia, Vision::Tritanopia, Vision::Achromatopsia];

    pub fn name(self) -> &'static str {
        match self {
            Vision::Normal => n!("Normal vision"),
            Vision::Protanopia => n!("Protanopia (red-blind)"),
            Vision::Deuteranopia => n!("Deuteranopia (green-blind)"),
            Vision::Tritanopia => n!("Tritanopia (blue-blind)"),
            Vision::Achromatopsia => n!("Achromatopsia (no color)"),
        }
    }

    pub fn next(self) -> Vision {
        let i = Vision::ALL.iter().position(|v| *v == self).unwrap_or(0);
        Vision::ALL[(i + 1) % Vision::ALL.len()]
    }

    /// How `rgb` looks with this vision: Machado, Oliveira and Fernandes
    /// (2009) at full severity, applied in linear RGB.
    pub fn simulate(self, rgb: [u8; 3]) -> [u8; 3] {
        let m: [[f64; 3]; 3] = match self {
            Vision::Normal => return rgb,
            Vision::Achromatopsia => {
                let y = to_srgb(luminance(rgb));
                return [y, y, y];
            }
            Vision::Protanopia => {
                [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]]
            }
            Vision::Deuteranopia => {
                [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]]
            }
            Vision::Tritanopia => {
                [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]]
            }
        };
        let lin = rgb.map(to_linear);
        let row = |r: [f64; 3]| to_srgb(r[0] * lin[0] + r[1] * lin[1] + r[2] * lin[2]);
        [row(m[0]), row(m[1]), row(m[2])]
    }
}

/// Recently copied colors, newest first, kept between launches.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ColorHistory {
    #[serde(default)]
    pub colors: Vec<[u8; 3]>,
}

impl ColorHistory {
    pub const MAX: usize = 20;

    pub fn path() -> PathBuf {
        Settings::path().with_file_name("colors.toml")
    }

    pub fn load_from(path: &Path) -> ColorHistory {
        std::fs::read_to_string(path).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        std::fs::write(path, toml::to_string(self)?).with_context(|| format!("writing {}", path.display()))
    }

    /// Puts `rgb` first, without duplicates, keeping at most `MAX` colors.
    pub fn push(&mut self, rgb: [u8; 3]) {
        self.colors.retain(|c| *c != rgb);
        self.colors.insert(0, rgb);
        self.colors.truncate(ColorHistory::MAX);
    }

    /// Adds `rgb` to the saved history.
    pub fn remember(rgb: [u8; 3]) {
        let path = ColorHistory::path();
        let mut history = ColorHistory::load_from(&path);
        history.push(rgb);
        if let Err(e) = history.save_to(&path) {
            tracing::warn!("saving the color history: {e:#}");
        }
    }
}

/// A named group of colors, saved in `palettes.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    #[serde(default)]
    pub colors: Vec<[u8; 3]>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Palettes {
    #[serde(default)]
    pub palettes: Vec<Palette>,
}

impl Palettes {
    pub fn path() -> PathBuf {
        Settings::path().with_file_name("palettes.toml")
    }

    pub fn load_from(path: &Path) -> Palettes {
        std::fs::read_to_string(path).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        std::fs::write(path, toml::to_string(self)?).with_context(|| format!("writing {}", path.display()))
    }

    /// Adds `colors` as palette `name`, replacing one with the same name
    /// (ignoring case).
    pub fn put(&mut self, name: &str, colors: Vec<[u8; 3]>) {
        let name = name.trim();
        let palette = Palette { name: name.to_string(), colors };
        match self.palettes.iter_mut().find(|p| p.name.eq_ignore_ascii_case(name)) {
            Some(p) => *p = palette,
            None => self.palettes.push(palette),
        }
    }

    pub fn remove(&mut self, name: &str) {
        self.palettes.retain(|p| !p.name.eq_ignore_ascii_case(name));
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Palette> {
        self.palettes.iter_mut().find(|p| p.name.eq_ignore_ascii_case(name))
    }

    /// Adds `rgb` to the end of palette `name` (made if missing), unless it
    /// is already in it.
    pub fn add_color(&mut self, name: &str, rgb: [u8; 3]) {
        if self.get_mut(name).is_none() {
            self.put(name, Vec::new());
        }
        if let Some(p) = self.get_mut(name)
            && !p.colors.contains(&rgb)
        {
            p.colors.push(rgb);
        }
    }

    /// Renames palette `from` to `to`. False when `to` is empty or another
    /// palette already has that name.
    pub fn rename(&mut self, from: &str, to: &str) -> bool {
        let to = to.trim();
        let taken = self.palettes.iter().any(|p| p.name.eq_ignore_ascii_case(to) && !p.name.eq_ignore_ascii_case(from));
        if to.is_empty() || taken {
            return false;
        }
        match self.get_mut(from) {
            Some(p) => {
                p.name = to.to_string();
                true
            }
            None => false,
        }
    }

    /// "Palette 1", "Palette 2", ...: the first such name not taken.
    pub fn unused_name(&self, base: &str) -> String {
        (1..)
            .map(|n| format!("{base} {n}"))
            .find(|n| !self.palettes.iter().any(|p| p.name.eq_ignore_ascii_case(n)))
            .expect("a free name")
    }
}

impl Palette {
    /// Moves color `index` by `by` places (up when negative), within bounds.
    pub fn move_color(&mut self, index: usize, by: isize) {
        let Some(to) = index.checked_add_signed(by).filter(|t| *t < self.colors.len()) else { return };
        if index < self.colors.len() {
            let c = self.colors.remove(index);
            self.colors.insert(to, c);
        }
    }
}

/// Ways to export a palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Export {
    Css,
    Json,
    Ase,
}

impl Export {
    pub const ALL: [Export; 3] = [Export::Css, Export::Json, Export::Ase];

    pub fn name(self) -> &'static str {
        match self {
            Export::Css => n!("CSS custom properties"),
            Export::Json => "JSON",
            Export::Ase => n!("Adobe swatches (ASE)"),
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Export::Css => "css",
            Export::Json => "json",
            Export::Ase => "ase",
        }
    }

    /// The file contents for palette `name` with `colors`.
    pub fn render(self, name: &str, colors: &[[u8; 3]]) -> Vec<u8> {
        let hex = |c: &[u8; 3]| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
        let slug = slug(name);
        match self {
            Export::Css => {
                let mut out = format!(":root {{\n  /* {} */\n", name.replace("*/", ""));
                for (i, c) in colors.iter().enumerate() {
                    out.push_str(&format!("  --{slug}-{}: {};\n", i + 1, hex(c)));
                }
                out.push_str("}\n");
                out.into_bytes()
            }
            Export::Json => {
                let colors: Vec<String> = colors
                    .iter()
                    .map(|c| format!("    {{ \"hex\": \"{}\", \"rgb\": [{}, {}, {}] }}", hex(c), c[0], c[1], c[2]))
                    .collect();
                let name = name.replace('\\', "\\\\").replace('"', "\\\"");
                format!("{{\n  \"name\": \"{name}\",\n  \"colors\": [\n{}\n  ]\n}}\n", colors.join(",\n")).into_bytes()
            }
            Export::Ase => ase(colors),
        }
    }
}

/// `name` in lowercase with dashes, for CSS variable names.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "color".to_string() } else { out }
}

/// An Adobe Swatch Exchange file: a header, then one block per color named
/// by its hex code, as RGB floats.
fn ase(colors: &[[u8; 3]]) -> Vec<u8> {
    let mut out = b"ASEF".to_vec();
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&(colors.len() as u32).to_be_bytes());
    for c in colors {
        let name: Vec<u16> = format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]).encode_utf16().chain([0]).collect();
        let mut block = Vec::new();
        block.extend_from_slice(&(name.len() as u16).to_be_bytes());
        for unit in &name {
            block.extend_from_slice(&unit.to_be_bytes());
        }
        block.extend_from_slice(b"RGB ");
        for v in c {
            block.extend_from_slice(&(f32::from(*v) / 255.0).to_be_bytes());
        }
        // Global color.
        block.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes());
        out.extend_from_slice(&(block.len() as u32).to_be_bytes());
        out.extend_from_slice(&block);
    }
    out
}

/// Relative luminance of an sRGB color (WCAG 2).
pub fn luminance(rgb: [u8; 3]) -> f64 {
    0.2126 * to_linear(rgb[0]) + 0.7152 * to_linear(rgb[1]) + 0.0722 * to_linear(rgb[2])
}

/// The WCAG contrast ratio of two colors, from 1 to 21.
pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The best WCAG level a ratio passes: "AAA", "AA", "AA large" (only for
/// large text), or "Fail".
pub fn contrast_grade(ratio: f64) -> &'static str {
    // Compare the shown (truncated) value, so "4.49:1" never reads as AA.
    let r = (ratio * 100.0).floor() / 100.0;
    if r >= 7.0 {
        "AAA"
    } else if r >= 4.5 {
        "AA"
    } else if r >= 3.0 {
        "AA large"
    } else {
        "Fail"
    }
}

/// "4.52:1  AA": the ratio truncated to two decimals (WCAG says not to
/// round up) and its grade.
/// The WCAG 2 ratio and grade, and the APCA contrast (`text` on
/// `background`), such as "4.54:1  AA  ·  Lc 72".
pub fn contrast_text(text: [u8; 3], background: [u8; 3]) -> String {
    let ratio = contrast_ratio(text, background);
    let lc = apca(text, background).abs().round();
    format!("{:.2}:1  {}  ·  Lc {lc}", (ratio * 100.0).floor() / 100.0, contrast_grade(ratio))
}

/// The average color of the pixels in `r`.
pub fn average(frame: &Frame, r: PxRect) -> Option<[u8; 3]> {
    let r = frame.clamp(r);
    let n = (r.width() * r.height()) as u64;
    if n == 0 {
        return None;
    }
    let mut sum = [0u64; 3];
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let p = frame.pixel(x, y);
            for c in 0..3 {
                sum[c] += u64::from(p[c]);
            }
        }
    }
    Some(sum.map(|s| ((s + n / 2) / n) as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        let c = [26, 43, 60];
        assert_eq!(ColorFormat::Hex.format(c), "#1A2B3C");
        assert_eq!(ColorFormat::Rgb.format(c), "rgb(26, 43, 60)");
        assert_eq!(ColorFormat::Hsl.format(c), "hsl(210, 40%, 17%)");
        assert_eq!(ColorFormat::SwiftUI.format(c), "Color(red: 0.102, green: 0.169, blue: 0.235)");
        assert_eq!(ColorFormat::AppKit.format([255, 0, 0]), "NSColor(srgbRed: 1, green: 0, blue: 0, alpha: 1)");
    }

    #[test]
    fn short_formats() {
        assert_eq!(ColorFormat::SwiftUI.short([26, 43, 60]), "SwiftUI 0.102, 0.169, 0.235");
        assert_eq!(ColorFormat::Rgb.short([26, 43, 60]), "rgb(26, 43, 60)");
    }

    #[test]
    fn hsl_values() {
        assert_eq!(hsl([255, 0, 0]), (0, 100, 50));
        assert_eq!(hsl([0, 255, 0]), (120, 100, 50));
        assert_eq!(hsl([0, 0, 255]), (240, 100, 50));
        assert_eq!(hsl([128, 128, 128]), (0, 0, 50));
        assert_eq!(hsl([255, 0, 128]), (330, 100, 50));
    }

    #[test]
    fn cycles_formats() {
        assert_eq!(ColorFormat::Hex.next(), ColorFormat::Rgb);
        assert_eq!(ColorFormat::AppKit.next(), ColorFormat::Hex);
    }

    #[test]
    fn contrast() {
        assert!((contrast_ratio([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio([10, 20, 30], [10, 20, 30]) - 1.0).abs() < 1e-9);
        // #767676 on white is the classic 4.54:1.
        assert_eq!(contrast_text([0x76, 0x76, 0x76], [255, 255, 255]), "4.54:1  AA  ·  Lc 72");
        assert_eq!(contrast_text([255, 255, 255], [0, 0, 0]), "21.00:1  AAA  ·  Lc 108");
        // APCA reference values: black on white, white on black.
        assert!((apca([0, 0, 0], [255, 255, 255]) - 106.04).abs() < 0.01);
        assert!((apca([255, 255, 255], [0, 0, 0]) + 107.88).abs() < 0.01);
        assert_eq!(apca([90, 90, 90], [90, 90, 90]), 0.0);
        assert_eq!(contrast_grade(3.2), "AA large");
        assert_eq!(contrast_grade(4.499), "AA large");
        assert_eq!(contrast_grade(2.9), "Fail");
    }

    #[test]
    fn simulates_vision() {
        for v in Vision::ALL {
            // White, black and grays look the same to everyone.
            for g in [0u8, 128, 255] {
                let out = v.simulate([g, g, g]);
                assert!(out.iter().all(|c| c.abs_diff(g) <= 2), "{v:?} changed gray {g} to {out:?}");
            }
        }
        assert_eq!(Vision::Normal.simulate([200, 10, 30]), [200, 10, 30]);
        // Without color, pure red is the gray of its luminance.
        assert_eq!(Vision::Achromatopsia.simulate([255, 0, 0]), [127, 127, 127]);
        // Red and green are hard to tell apart without red cones.
        let red = Vision::Protanopia.simulate([255, 0, 0]);
        let green = Vision::Protanopia.simulate([0, 255, 0]);
        assert!(red[0].abs_diff(red[1]) < 40 && green[0].abs_diff(green[1]) < 40, "{red:?} {green:?}");
        assert_eq!(Vision::Achromatopsia.next(), Vision::Normal);
    }

    #[test]
    fn color_history() {
        let mut h = ColorHistory::default();
        for i in 0..25u8 {
            h.push([i, 0, 0]);
        }
        assert_eq!(h.colors.len(), ColorHistory::MAX);
        assert_eq!(h.colors[0], [24, 0, 0]);
        h.push([10, 0, 0]);
        assert_eq!(h.colors[0], [10, 0, 0]);
        assert_eq!(h.colors.iter().filter(|c| **c == [10, 0, 0]).count(), 1);

        let dir = std::env::temp_dir().join(format!("pixlsnapz-colors-{}", std::process::id()));
        let path = dir.join("colors.toml");
        h.save_to(&path).unwrap();
        assert_eq!(ColorHistory::load_from(&path), h);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn averages() {
        let mut f = Frame::solid(4, 2, [0, 0, 0]);
        f.fill(PxRect { x0: 0, y0: 0, x1: 2, y1: 2 }, [200, 100, 50]);
        assert_eq!(average(&f, PxRect { x0: 0, y0: 0, x1: 4, y1: 2 }), Some([100, 50, 25]));
        assert_eq!(average(&f, PxRect { x0: 0, y0: 0, x1: 1, y1: 1 }), Some([200, 100, 50]));
        assert_eq!(average(&f, PxRect { x0: 3, y0: 0, x1: 3, y1: 2 }), None);
    }
    #[test]
    fn palettes_and_exports() {
        let mut p = Palettes::default();
        p.put("Brand", vec![[255, 0, 0]]);
        p.put(" brand ", vec![[0, 0, 255], [255, 255, 255]]);
        assert_eq!(p.palettes.len(), 1);
        assert_eq!(p.palettes[0].colors.len(), 2);
        assert_eq!(p.unused_name("Palette"), "Palette 1");
        let dir = std::env::temp_dir().join(format!("pixlsnapz-palettes-{}", std::process::id()));
        let path = dir.join("palettes.toml");
        p.save_to(&path).unwrap();
        assert_eq!(Palettes::load_from(&path), p);
        std::fs::remove_dir_all(&dir).ok();
        p.remove("BRAND");
        assert!(p.palettes.is_empty());

        // Editing.
        p.add_color("Web", [1, 2, 3]);
        p.add_color("web", [4, 5, 6]);
        p.add_color("Web", [1, 2, 3]);
        assert_eq!(p.palettes[0].colors, vec![[1, 2, 3], [4, 5, 6]]);
        p.palettes[0].move_color(1, -1);
        assert_eq!(p.palettes[0].colors, vec![[4, 5, 6], [1, 2, 3]]);
        p.palettes[0].move_color(1, 1);
        p.palettes[0].move_color(0, -1);
        assert_eq!(p.palettes[0].colors, vec![[4, 5, 6], [1, 2, 3]]);
        p.put("Print", Vec::new());
        assert!(!p.rename("Web", "print"));
        assert!(!p.rename("Web", " "));
        assert!(p.rename("Web", "Site"));
        assert!(p.rename("site", "SITE"));
        assert_eq!(p.palettes[0].name, "SITE");

        let colors = [[255, 0, 0], [0, 128, 255]];
        let css = String::from_utf8(Export::Css.render("My Brand!", &colors)).unwrap();
        assert!(css.contains("--my-brand-1: #FF0000;"), "{css}");
        assert!(css.contains("--my-brand-2: #0080FF;"), "{css}");
        let json = String::from_utf8(Export::Json.render("Say \"hi\"", &colors)).unwrap();
        assert!(json.contains(r#""name": "Say \"hi\"""#), "{json}");
        assert!(json.contains(r##"{ "hex": "#0080FF", "rgb": [0, 128, 255] }"##), "{json}");
        let ase = Export::Ase.render("x", &colors);
        assert_eq!(&ase[..4], b"ASEF");
        assert_eq!(u32::from_be_bytes(ase[8..12].try_into().unwrap()), 2);
        // Block: type, length, then the name length (8 units with the 0).
        assert_eq!(u16::from_be_bytes(ase[12..14].try_into().unwrap()), 1);
        let len = u32::from_be_bytes(ase[14..18].try_into().unwrap()) as usize;
        assert_eq!(len, 2 + 8 * 2 + 4 + 12 + 2);
        assert_eq!(ase.len(), 12 + 2 * (6 + len));
        assert_eq!(&ase[18 + 2 + 16..18 + 2 + 16 + 4], b"RGB ");
    }

    #[test]
    fn modern_formats() {
        use ColorFormat::*;
        assert_eq!(Hsb.format([255, 255, 255]), "hsb(0, 0%, 100%)");
        assert_eq!(Hsb.format([26, 43, 60]), "hsb(210, 57%, 24%)");
        // CSS Color 4 reference values for white and red.
        assert_eq!(Lab.format([255, 255, 255]), "lab(100% 0 0)");
        assert_eq!(Oklch.format([255, 255, 255]), "oklch(100% 0 0)");
        assert_eq!(Lab.format([255, 0, 0]), "lab(54.29% 80.8 69.89)");
        assert_eq!(Oklch.format([255, 0, 0]), "oklch(62.8% 0.2577 29.2)");
        assert_eq!(Oklch.format([0, 0, 0]), "oklch(0% 0 0)");
    }
}
