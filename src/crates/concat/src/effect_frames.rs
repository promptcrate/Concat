// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The effects and filters shelves' animated cards: the frames the card
//! pipeline drew for each time-based effect, grouped by package id and
//! handed to the `EffectFrames` global, so a tile plays its motion. The
//! global starts empty — a shelf with no frames yet is a shelf of stills,
//! never an error — and is refreshed when a card round finishes, so a
//! fresh machine gains its animations once the round has drawn them.
//! Frames are read from the cards folder on disk, never from the bundle:
//! the bundled cards are stills only, and the frames exist only where a
//! round has drawn them. A still-look effect has no frames at all — a
//! grade has no motion to show — so its tile is a still by design, not
//! by a missing draw.

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ui::{App, EffectFrames, EffectFramesEntry};

/// Builds the global's entries from the frames on disk. A frame whose
/// file is missing or will not load — a round interrupted halfway — is
/// skipped, so a tile never plays a half-motion sequence with a hole in
/// it; an effect with no loadable frames gets no entry and stays a still.
fn entries() -> Vec<EffectFramesEntry> {
    let Ok(dirs) = concat_host::AppDirs::locate() else {
        return Vec::new();
    };
    let dir = crate::studio::Studio::cards_dir(&dirs);
    let catalogue = concat_effects::Catalogue::builtin();
    let mut grouped: Vec<(String, Vec<slint::Image>)> = Vec::new();
    for frame in concat_host::cards::effect_frames(&catalogue, &dir) {
        let Some(image) = crate::host::image_at(&frame.path) else {
            continue;
        };
        match grouped.last_mut().filter(|(id, _)| *id == frame.id) {
            Some((_, images)) => images.push(image),
            None => grouped.push((frame.id, vec![image])),
        }
    }
    grouped
        .into_iter()
        .map(|(id, images)| EffectFramesEntry {
            id: id.into(),
            frames: ModelRc::new(VecModel::from(images)),
        })
        .collect()
}

/// (Re)sets the `EffectFrames` global from the frames on disk.
/// Called once at start, for the frames a previous run drew, and again
/// when a card round finishes, for the frames it just drew.
pub(crate) fn install(app: &App) {
    app.global::<EffectFrames>()
        .set_entries(ModelRc::new(VecModel::from(entries())));
}
