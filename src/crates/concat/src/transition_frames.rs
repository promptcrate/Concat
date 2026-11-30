// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The transitions shelf's animated cards: the frames the card pipeline
//! drew for each transition, grouped by package id and handed to the
//! `TransitionFrames` global, so a tile plays its cut.
//!
//! The frames come from two places, in this order. First the card folder
//! on disk, where a card round drew them beside the stills: those are the
//! current build's own drawings, and a changed shader or still redraws
//! them. Where the disk has no complete set for a transition — a fresh
//! install whose round has not run yet, a machine that draws no cards at
//! all, a round interrupted after the still but before its frames — the
//! frames the binary shipped with play instead, drawn on a real GPU by
//! `scripts/bundle-cards.sh` into `cards/frames/` and carried in the
//! binary by `build.rs`. The global is never empty on a shipped build for
//! want of a card round. A transition with no frames in either place gets
//! no entry and stays a still, never an error.

use std::collections::HashMap;

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ui::{App, TransitionFrames, TransitionFramesEntry};

/// The transition frames the binary shipped with:
/// `cards/frames/<package id>-f<NN>.jpg`, one row per frame, in play
/// order within an id. Empty until `scripts/bundle-cards.sh` has run on
/// a GPU machine — a build with no frames bundled yet plays from the
/// disk alone.
mod bundled_frames {
    include!(concat!(env!("OUT_DIR"), "/bundled_frames.rs"));
}

/// A bundled frame's bytes decoded, the way the bundled stills are
/// decoded in `studio::bundled_card`: a frame that will not decode is
/// skipped, so a tile never plays a half-cut sequence with a hole in it.
fn bundled_frame(id: &str, step: u8) -> Option<slint::Image> {
    let (_, _, bytes) = bundled_frames::FRAMES
        .iter()
        .find(|(frame, frame_step, _)| *frame == id && *frame_step == step)?;
    let picture = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).ok()?;
    let picture = picture.into_rgba8();
    Some(slint::Image::from_rgba8(
        slint::SharedPixelBuffer::clone_from_slice(
            picture.as_raw(),
            picture.width(),
            picture.height(),
        ),
    ))
}

/// A transition's bundled frames, in play order: all
/// [`concat_host::cards::TRANSITION_FRAMES`] of them, or none — a
/// partial set is a still, not a shorter cut.
fn bundled_frames_for(id: &str) -> Vec<slint::Image> {
    let frames: Vec<slint::Image> = (0..concat_host::cards::TRANSITION_FRAMES as u8)
        .filter_map(|step| bundled_frame(id, step))
        .collect();
    if frames.len() == concat_host::cards::TRANSITION_FRAMES {
        frames
    } else {
        Vec::new()
    }
}

/// Builds the global's entries: a transition's frames from the card
/// folder on disk where the round drew a complete set, else the frames
/// the binary shipped with. A frame whose file is missing or will not
/// load — a round interrupted halfway — is skipped, and a set left short
/// that way falls back to the bundled frames, so a tile never plays a
/// half-cut sequence with a hole in it; a transition with no loadable
/// frames anywhere gets no entry and stays a still.
fn entries() -> Vec<TransitionFramesEntry> {
    let Ok(dirs) = concat_host::AppDirs::locate() else {
        return Vec::new();
    };
    let dir = crate::studio::Studio::cards_dir(&dirs);
    let catalogue = concat_effects::Catalogue::builtin();
    let mut on_disk: HashMap<String, Vec<slint::Image>> = HashMap::new();
    for frame in concat_host::cards::transition_frames(&catalogue, &dir) {
        let Some(image) = crate::host::image_at(&frame.path) else {
            continue;
        };
        on_disk.entry(frame.id).or_default().push(image);
    }
    concat_host::cards::cards(&catalogue, &dir)
        .iter()
        .filter(|card| card.is_transition())
        .filter_map(|card| {
            let disk = on_disk
                .remove(&card.id)
                .filter(|frames| frames.len() == concat_host::cards::TRANSITION_FRAMES);
            let frames = disk.unwrap_or_else(|| bundled_frames_for(&card.id));
            if frames.is_empty() {
                return None;
            }
            Some(TransitionFramesEntry {
                id: card.id.clone().into(),
                frames: ModelRc::new(VecModel::from(frames)),
            })
        })
        .collect()
}

/// (Re)sets the `TransitionFrames` global from the frames on disk and
/// the ones the binary shipped with. Called once at start, for the
/// frames a previous run drew and the bundled ones, and again when a
/// card round finishes, for the frames it just drew.
pub(crate) fn install(app: &App) {
    app.global::<TransitionFrames>()
        .set_entries(ModelRc::new(VecModel::from(entries())));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The installed-app path: every transition ships its whole cut in
    /// the binary, so a fresh install plays without a card round. Fails
    /// until `scripts/bundle-cards.sh` has run on a GPU machine and the
    /// frames are in `cards/frames/` — the disk round alone does not
    /// satisfy it, by design.
    #[test]
    fn bundled_transition_frames_cover_every_transition() {
        let catalogue = concat_effects::Catalogue::builtin();
        let transitions: Vec<&str> = catalogue
            .packages()
            .filter(|package| package.transition().is_some())
            .map(|package| package.id())
            .collect();
        assert_eq!(transitions.len(), 31, "every transition is covered");
        assert!(
            !bundled_frames::FRAMES.is_empty(),
            "no bundled frames: run scripts/bundle-cards.sh on a GPU machine"
        );
        for id in transitions {
            let steps: Vec<u8> = bundled_frames::FRAMES
                .iter()
                .filter(|(frame, _, _)| *frame == id)
                .map(|(_, step, _)| *step)
                .collect();
            assert_eq!(
                steps.len(),
                concat_host::cards::TRANSITION_FRAMES,
                "{id} ships every frame"
            );
            assert_eq!(
                steps,
                (0..concat_host::cards::TRANSITION_FRAMES as u8).collect::<Vec<u8>>(),
                "{id} ships its frames in play order"
            );
        }
    }
}
