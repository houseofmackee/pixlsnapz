//! Copying the text in an area (⌥⌘C): text recognition with Apple's Vision
//! framework, on the Mac, in any language Vision knows. Vision is called
//! through the Objective-C runtime, so it needs no extra crate.

use std::ffi::CStr;

use anyhow::{Result, anyhow};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_core_foundation::CGRect;
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSArray, NSDictionary, NSError, NSString};

#[link(name = "Vision", kind = "framework")]
unsafe extern "C" {}

/// A piece of recognized text and where it is, in Vision's normalized
/// coordinates (0 to 1, the origin at the bottom left).
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

/// The pieces in reading order: rows from the top, each row left to right,
/// joined by spaces within a row and line breaks between rows. Pieces whose
/// middles are within half a line of each other are on the same row.
pub fn reading_order(pieces: &[Piece]) -> String {
    let mut sorted: Vec<&Piece> = pieces.iter().collect();
    sorted.sort_by(|a, b| (b.y + b.height / 2.0).total_cmp(&(a.y + a.height / 2.0)));
    let mut rows: Vec<Vec<&Piece>> = Vec::new();
    for piece in sorted {
        let middle = piece.y + piece.height / 2.0;
        match rows.last_mut() {
            Some(row) if (row[0].y + row[0].height / 2.0 - middle).abs() <= row[0].height.max(piece.height) / 2.0 => {
                row.push(piece);
            }
            _ => rows.push(vec![piece]),
        }
    }
    rows.into_iter()
        .map(|mut row| {
            row.sort_by(|a, b| a.x.total_cmp(&b.x));
            row.iter().map(|p| p.text.trim()).collect::<Vec<_>>().join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn class(name: &CStr) -> Result<&'static AnyClass> {
    AnyClass::get(name).ok_or_else(|| anyhow!("Vision is not available ({})", name.to_string_lossy()))
}

/// The text in `image`, in reading order (empty when there is none).
pub fn recognize(image: &CGImage) -> Result<String> {
    let handler_class = class(c"VNImageRequestHandler")?;
    let request_class = class(c"VNRecognizeTextRequest")?;
    // SAFETY: Vision's documented API: a request handler for a CGImage, a
    // text recognition request, and its results. Each call matches the
    // method's types.
    unsafe {
        let handler: Retained<AnyObject> = {
            let alloc: *mut AnyObject = msg_send![handler_class, alloc];
            let options = NSDictionary::<NSString, AnyObject>::new();
            Retained::from_raw(msg_send![alloc, initWithCGImage: image, options: &*options])
                .ok_or_else(|| anyhow!("could not read the image"))?
        };
        let request: Retained<AnyObject> = msg_send![request_class, new];
        // VNRequestTextRecognitionLevelAccurate.
        let _: () = msg_send![&request, setRecognitionLevel: 0isize];
        let _: () = msg_send![&request, setUsesLanguageCorrection: Bool::YES];
        let _: () = msg_send![&request, setAutomaticallyDetectsLanguage: Bool::YES];
        let requests = NSArray::from_retained_slice(std::slice::from_ref(&request));
        let mut error: *mut NSError = std::ptr::null_mut();
        let ok: Bool = msg_send![&handler, performRequests: &*requests, error: &mut error];
        if !ok.as_bool() {
            let message = (!error.is_null()).then(|| (*error).localizedDescription().to_string());
            return Err(anyhow!(message.unwrap_or_else(|| "text recognition failed".into())));
        }
        let results: Option<Retained<NSArray<AnyObject>>> = msg_send![&request, results];
        let mut pieces = Vec::new();
        for observation in results.iter().flat_map(|r| r.iter()) {
            let candidates: Retained<NSArray<AnyObject>> = msg_send![&observation, topCandidates: 1usize];
            let Some(best) = candidates.iter().next() else { continue };
            let text: Retained<NSString> = msg_send![&best, string];
            let bounds: CGRect = msg_send![&observation, boundingBox];
            pieces.push(Piece {
                text: text.to_string(),
                x: bounds.origin.x,
                y: bounds.origin.y,
                height: bounds.size.height,
            });
        }
        Ok(reading_order(&pieces))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(text: &str, x: f64, y: f64) -> Piece {
        Piece { text: text.into(), x, y, height: 0.1 }
    }

    #[test]
    fn reads_rows_top_to_bottom_and_left_to_right() {
        // Two columns on the top row (out of order), a row below, and a
        // slightly lower piece that still belongs to the top row.
        let pieces =
            [piece("world", 0.5, 0.82), piece("Total", 0.1, 0.5), piece("Hello", 0.1, 0.8), piece("42", 0.6, 0.51)];
        assert_eq!(reading_order(&pieces), "Hello world\nTotal 42");
        assert_eq!(reading_order(&[]), "");
    }
}
