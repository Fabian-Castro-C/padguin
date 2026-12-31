//! The pictures of controllers, in the exact size that the window needs.
//!
//! They stay in memory for a while, so that going back to a page is instant.

mod cache;
mod shrink;

use std::cell::RefCell;
use std::io::Cursor;

use png::{ColorType, Decoder, DecodingError};
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer};

use crate::ui::{self, App};
use cache::Cache;
use shrink::Shrinker;

/// Each one is at least as large as it gets on the screen.
const PICTURES: [(&str, &[u8]); 13] = [
    ("pro", include_bytes!("../art/pictures/pro.png")),
    ("left", include_bytes!("../art/pictures/left.png")),
    ("right", include_bytes!("../art/pictures/right.png")),
    ("stick", include_bytes!("../art/pictures/stick.png")),
    ("dpad", include_bytes!("../art/pictures/dpad.png")),
    ("ps5", include_bytes!("../art/pictures/ps5.png")),
    ("ps4", include_bytes!("../art/pictures/ps4.png")),
    ("xbox", include_bytes!("../art/pictures/xbox.png")),
    ("xboxone", include_bytes!("../art/pictures/xboxone.png")),
    (
        "resting-left",
        include_bytes!("../art/pictures/resting-left.png"),
    ),
    (
        "resting-right",
        include_bytes!("../art/pictures/resting-right.png"),
    ),
    (
        "sideways-left",
        include_bytes!("../art/pictures/sideways-left.png"),
    ),
    (
        "sideways-right",
        include_bytes!("../art/pictures/sideways-right.png"),
    ),
];

/// A name and the space for it, in pixels of the screen.
type Key = (String, u32, u32);

/// Lets the window ask for pictures.
pub fn connect(app: &App) {
    let cache = RefCell::new(Cache::<Key, Image>::default());
    app.global::<ui::Pictures>()
        .on_get(move |name, width, height| {
            let side = |v: i32| u32::try_from(v).unwrap_or(0);
            let key = (name.to_string(), side(width), side(height));
            let draw = || {
                let Some(buffer) = draw(&key.0, key.1, key.2) else {
                    return (Image::default(), 0);
                };
                let size = buffer.as_bytes().len();
                (Image::from_rgba8_premultiplied(buffer), size)
            };
            cache.borrow_mut().get(&key, draw)
        });
}

/// Draws a picture as large as it fits, but never larger than it is.
fn draw(name: &str, width: u32, height: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let (_, bytes) = PICTURES.iter().find(|(n, _)| *n == name)?;
    if width == 0 || height == 0 {
        return None;
    }
    // Fails only if a file in this program is broken, which the tests would notice.
    shrunk(bytes, width, height).ok()
}

fn shrunk(
    bytes: &[u8],
    width: u32,
    height: u32,
) -> Result<SharedPixelBuffer<Rgba8Pixel>, DecodingError> {
    let mut reader = Decoder::new(Cursor::new(bytes)).read_info()?;
    let info = reader.info();
    assert_eq!(
        info.color_type,
        ColorType::Rgba,
        "pictures need this format"
    );
    let from = (info.width, info.height);
    let mut shrinker = Shrinker::new(from, shrink::fit(from, (width, height)));
    // Row by row, so that the whole picture is never in memory.
    while let Some(row) = reader.next_row()? {
        shrinker.push(row.data());
    }
    let (width, height) = shrinker.size();
    let mut buffer = SharedPixelBuffer::new(width, height);
    buffer.make_mut_bytes().copy_from_slice(&shrinker.finish());
    Ok(buffer)
}

#[cfg(test)]
#[path = "../tests/pictures.rs"]
mod tests;
