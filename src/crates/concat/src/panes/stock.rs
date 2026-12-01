// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The built-in stock library: short clips that ship inside the app, so
//! the Media page offers footage before anything has been imported, with
//! no network at all in the installed app.
//!
//! The clips live in `stock/` beside this crate's `cards/` — an mp4 and
//! a 720px-wide JPEG still per clip — and are compiled into the binary
//! with `include_bytes!`, the same way the stickers in
//! `studio/placing.rs` are. Nothing here is read off disk at run time,
//! and nothing is downloaded: the binary is the whole library, which is
//! why the set is kept small (eight clips, about 30 MB).
//!
//! Adding a clip is adding its two files and one row of [`CLIPS`];
//! nothing else names a clip. The rows carry the measurements, so the
//! UI never has to probe a file to say how long a clip runs: the
//! durations and sizes below are what `ffprobe` and `stat` reported
//! for the files as bundled. Three of the clips are the first fourteen
//! seconds of longer takes, cut without re-encoding; the rest are
//! whole as found.

use std::io;
use std::path::{Path, PathBuf};

/// One clip of the built-in library: the id Rust is handed back when
/// its card is clicked, the name the card shows, how long it runs, and
/// the files it was bundled from. Ids are stable forever because the
/// UI hands them back by name.
#[derive(Clone, Copy, Debug)]
pub struct StockClip {
    pub id: &'static str,
    pub name: &'static str,
    /// Seconds, as measured on the bundled file.
    pub duration_secs: f32,
    pub width: u32,
    pub height: u32,
    /// Bytes of the bundled mp4, as measured.
    pub bytes: u64,
    /// The bundled mp4, under `stock/`.
    pub file: &'static str,
    /// Its still, under `stock/`: a 720px-wide JPEG of a frame a third
    /// of the way in.
    pub thumb: &'static str,
}

/// The library, in the order the Media page shows it: a spread of
/// subjects, each short and 1280x720.
pub static CLIPS: &[StockClip] = &[
    StockClip {
        id: "city-traffic-night",
        name: "Aerial view of city traffic at night",
        duration_secs: 12.51,
        width: 1280,
        height: 720,
        bytes: 3_254_260,
        file: "city-traffic-night.mp4",
        thumb: "city-traffic-night.jpg",
    },
    StockClip {
        id: "misty-forest",
        name: "Slow aerial tour through a mist-covered forest",
        duration_secs: 14.06,
        width: 1280,
        height: 720,
        bytes: 4_791_580,
        file: "misty-forest.mp4",
        thumb: "misty-forest.jpg",
    },
    StockClip {
        id: "coworkers-laughing",
        name: "Two coworkers talking and laughing",
        duration_secs: 14.05,
        width: 1280,
        height: 720,
        bytes: 4_203_638,
        file: "coworkers-laughing.mp4",
        thumb: "coworkers-laughing.jpg",
    },
    StockClip {
        id: "seared-tuna",
        name: "Seared tuna",
        duration_secs: 10.09,
        width: 1280,
        height: 720,
        bytes: 2_978_999,
        file: "seared-tuna.mp4",
        thumb: "seared-tuna.jpg",
    },
    StockClip {
        id: "video-call",
        name: "Guy facing in the middle of a video call on his computer",
        duration_secs: 10.09,
        width: 1280,
        height: 720,
        bytes: 3_199_915,
        file: "video-call.mp4",
        thumb: "video-call.jpg",
    },
    StockClip {
        id: "sea-waves-shore",
        name: "Sea waves hitting the sandy seashore",
        duration_secs: 14.06,
        width: 1280,
        height: 720,
        bytes: 3_983_727,
        file: "sea-waves-shore.mp4",
        thumb: "sea-waves-shore.jpg",
    },
    StockClip {
        id: "swiss-alps",
        name: "Swiss Alps snow background time-lapse",
        duration_secs: 14.43,
        width: 1280,
        height: 720,
        bytes: 4_507_212,
        file: "swiss-alps.mp4",
        thumb: "swiss-alps.jpg",
    },
    StockClip {
        id: "friends-coffee-phone",
        name: "Two friends looking at the cell phone in a coffee shop",
        duration_secs: 11.68,
        width: 1280,
        height: 720,
        bytes: 3_815_582,
        file: "friends-coffee-phone.mp4",
        thumb: "friends-coffee-phone.jpg",
    },
];

/// The clip `id` names, if it is one of the library's.
pub fn by_id(id: &str) -> Option<&'static StockClip> {
    CLIPS.iter().find(|clip| clip.id == id)
}

/// The library as the Media page's rows: the stills decoded once here,
/// so the panel never probes a file to draw a card.
pub(crate) fn items() -> Vec<crate::ui::StockClipData> {
    CLIPS
        .iter()
        .map(|clip| crate::ui::StockClipData {
            id: clip.id.into(),
            name: clip.name.into(),
            duration: clip.duration_secs,
            thumbnail: thumbnail(clip).unwrap_or_default(),
        })
        .collect()
}

/// A clip's bundled bytes: the mp4 itself, compiled into the binary.
pub fn video_bytes(clip: &StockClip) -> &'static [u8] {
    match clip.file {
        "city-traffic-night.mp4" => include_bytes!("../../stock/city-traffic-night.mp4"),
        "misty-forest.mp4" => include_bytes!("../../stock/misty-forest.mp4"),
        "coworkers-laughing.mp4" => include_bytes!("../../stock/coworkers-laughing.mp4"),
        "seared-tuna.mp4" => include_bytes!("../../stock/seared-tuna.mp4"),
        "video-call.mp4" => include_bytes!("../../stock/video-call.mp4"),
        "sea-waves-shore.mp4" => include_bytes!("../../stock/sea-waves-shore.mp4"),
        "swiss-alps.mp4" => include_bytes!("../../stock/swiss-alps.mp4"),
        "friends-coffee-phone.mp4" => include_bytes!("../../stock/friends-coffee-phone.mp4"),
        _ => &[],
    }
}

/// A clip's bundled still, as bytes: the JPEG compiled into the binary.
pub fn thumbnail_bytes(clip: &StockClip) -> &'static [u8] {
    match clip.thumb {
        "city-traffic-night.jpg" => include_bytes!("../../stock/city-traffic-night.jpg"),
        "misty-forest.jpg" => include_bytes!("../../stock/misty-forest.jpg"),
        "coworkers-laughing.jpg" => include_bytes!("../../stock/coworkers-laughing.jpg"),
        "seared-tuna.jpg" => include_bytes!("../../stock/seared-tuna.jpg"),
        "video-call.jpg" => include_bytes!("../../stock/video-call.jpg"),
        "sea-waves-shore.jpg" => include_bytes!("../../stock/sea-waves-shore.jpg"),
        "swiss-alps.jpg" => include_bytes!("../../stock/swiss-alps.jpg"),
        "friends-coffee-phone.jpg" => include_bytes!("../../stock/friends-coffee-phone.jpg"),
        _ => &[],
    }
}

/// A clip's still, decoded for a card: the bundled JPEG, the way
/// `studio::bundled_card` decodes the effect cards that ship.
pub fn thumbnail(clip: &StockClip) -> Option<slint::Image> {
    let picture =
        image::load_from_memory_with_format(thumbnail_bytes(clip), image::ImageFormat::Jpeg)
            .ok()?
            .into_rgba8();
    Some(slint::Image::from_rgba8(
        slint::SharedPixelBuffer::clone_from_slice(
            picture.as_raw(),
            picture.width(),
            picture.height(),
        ),
    ))
}

/// Writes a clip's bytes out as a file the import path can probe, in
/// `dir` — the project's cache, or any folder that outlives the call.
/// A file already there at the bundled size is left alone, so a second
/// add of the same clip costs no write. The path back is the file to
/// hand to the probe, exactly as an imported file would arrive.
pub fn materialise(clip: &StockClip, dir: &Path) -> io::Result<PathBuf> {
    let path = dir.join(clip.file);
    let bytes = video_bytes(clip);
    let fresh = std::fs::metadata(&path).map_or(true, |found| found.len() != bytes.len() as u64);
    if fresh {
        std::fs::create_dir_all(dir)?;
        std::fs::write(&path, bytes)?;
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_is_eight_short_landscape_clips() {
        assert_eq!(CLIPS.len(), 8);
        let mut ids = std::collections::HashSet::new();
        for clip in CLIPS {
            assert!(ids.insert(clip.id), "a repeated id: {}", clip.id);
            assert!(!clip.name.is_empty(), "a nameless clip: {}", clip.id);
            assert!(
                (5.0..=15.0).contains(&clip.duration_secs),
                "{} runs {:.2}s, outside 5-15s",
                clip.id,
                clip.duration_secs
            );
            assert_eq!((clip.width, clip.height), (1280, 720), "{}", clip.id);
        }
    }

    #[test]
    fn the_bundled_bytes_match_the_rows() {
        // The row's size is what the file measured when it was bundled;
        // a file swapped since then is caught here rather than on a
        // user's machine, where the card would promise one length and
        // the timeline would get another.
        let mut total: u64 = 0;
        for clip in CLIPS {
            let bytes = video_bytes(clip);
            assert_eq!(
                bytes.len() as u64,
                clip.bytes,
                "{}: the bundle is {} bytes, the row says {}",
                clip.id,
                bytes.len(),
                clip.bytes
            );
            assert!(!thumbnail_bytes(clip).is_empty(), "{}", clip.id);
            total += clip.bytes;
        }
        assert!(
            total <= 40_000_000,
            "the library is {total} bytes, over the ~40 MB budget"
        );
    }

    #[test]
    fn every_still_decodes_and_is_not_black() {
        for clip in CLIPS {
            let picture = image::load_from_memory_with_format(
                thumbnail_bytes(clip),
                image::ImageFormat::Jpeg,
            )
            .unwrap_or_else(|_| panic!("{}: its still does not decode", clip.id))
            .into_rgba8();
            assert_eq!(
                (picture.width(), picture.height()),
                (720, 405),
                "{}",
                clip.id
            );
            // Mean luminance over the frame: a black still — a frame
            // pulled from before the picture starts — reads near zero.
            let (mut sum, mut count) = (0u64, 0u64);
            for pixel in picture.pixels() {
                let [r, g, b, _] = pixel.0;
                sum += (r as u64 + g as u64 + b as u64) / 3;
                count += 1;
            }
            let mean = sum / count.max(1);
            assert!(mean > 10, "{}: its still is black (mean {mean})", clip.id);
        }
    }

    #[test]
    fn materialise_writes_once_and_hands_back_a_file() {
        let dir = std::env::temp_dir().join(format!(
            "cupcat-stock-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("the clock")
                .as_nanos()
        ));
        let clip = by_id("seared-tuna").expect("a clip");
        let first = materialise(clip, &dir).expect("a write");
        assert_eq!(
            std::fs::metadata(&first).expect("the file").len(),
            clip.bytes
        );
        let second = materialise(clip, &dir).expect("a second call");
        assert_eq!(first, second, "the same path, not a second copy");
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}
