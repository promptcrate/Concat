// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The footage animation presets: named bundles for a video or still
//! clip's entrance, exit and combo, picked as one in the inspector's
//! Animate panel.
//!
//! There is still no Combo type for footage: Combo is the
//! footage-facing name for the continuous-motion slot, the `repeat:
//! Option<Loop>` on `model::Motion` — see `footage_combo.rs` — and a
//! preset is only data that writes the three slots at once - one pick,
//! one undo step, through `ClipField::MotionPreset` and
//! `set_footage_preset` in the inspector. A preset that names no combo
//! clears the combo, so a picked preset is always the state the clip is
//! left in, and [`matching_preset`] finds it again by the three slot
//! names alone; a duration retimed after the pick does not unpick it.
//!
//! Every preset is built from the existing primitives only - the 18
//! moves and 11 loops in `concat_core::motion` - and every name is a
//! plain description of what is seen, never a CapCut name.
//!
//! Part 5 did not confirm whether an entrance and a combo combine in
//! playback — Spin (Combo) with Slide Right (In) still on was not
//! clearly visible in stills — so nothing here assumes they do: each
//! slot is independently optional, and a later verdict can drop a slot
//! from a preset - change it to `None` - without touching the model,
//! the inspector or the panel.
//!
//! Duration: CapCut's footage popup has ONE "In and out motion
//! duration" control, while Cupcat keeps separate in/out steppers plus
//! a lap and amount for the combo slot — a known difference, not a
//! bug. The preset's lengths are the ones it was designed at.

use concat_core::motion::{Cycle as CycleKind, Move as MoveKind};
use concat_doc::model::{Loop, Motion, Move};

use crate::doc_view;

/// One named footage animation preset: an entrance, an exit and a
/// combo, with the lengths they run at. `in_seconds` and `out_seconds`
/// are the entrance's and the exit's lengths; `combo_seconds` is one
/// lap of the combo, at `combo_amount` (1 as designed, 0 still, 2 twice
/// as much). A slot that is `None` is cleared by the pick, not left
/// where it was.
pub(crate) struct FootagePreset {
    pub name: &'static str,
    pub enter: Option<MoveKind>,
    pub exit: Option<MoveKind>,
    pub combo: Option<CycleKind>,
    pub in_seconds: f64,
    pub out_seconds: f64,
    pub combo_seconds: f64,
    pub combo_amount: f64,
}

/// The footage presets, in the order the Animate panel lists them.
/// The panel's names are the same list, in the same order - keep the
/// two in step; see `AnimatePanel.presets` in
/// `ui/inspector/clip-inspector.slint`.
pub(crate) static FOOTAGE_PRESETS: &[FootagePreset] = &[
    FootagePreset {
        name: "Gentle Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        combo: Some(CycleKind::Breathe),
        in_seconds: 0.5,
        out_seconds: 0.5,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Soft Rise",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        combo: Some(CycleKind::Breathe),
        in_seconds: 0.5,
        out_seconds: 0.5,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Easy Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        combo: Some(CycleKind::Pulse),
        in_seconds: 0.5,
        out_seconds: 0.5,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Punchy Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Pop),
        combo: Some(CycleKind::Heartbeat),
        in_seconds: 0.35,
        out_seconds: 0.35,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Slide Across",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideLeft),
        combo: Some(CycleKind::Drift),
        in_seconds: 0.6,
        out_seconds: 0.6,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Lift Up",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::SlideDown),
        combo: Some(CycleKind::Float),
        in_seconds: 0.6,
        out_seconds: 0.6,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Zoom Focus",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        combo: Some(CycleKind::Pulse),
        in_seconds: 0.6,
        out_seconds: 0.6,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Settle Back",
        enter: Some(MoveKind::ZoomOut),
        exit: Some(MoveKind::ZoomIn),
        combo: Some(CycleKind::Breathe),
        in_seconds: 0.6,
        out_seconds: 0.6,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Bouncy",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Drop),
        combo: Some(CycleKind::Pulse),
        in_seconds: 0.7,
        out_seconds: 0.5,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Springy",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::Fade),
        combo: Some(CycleKind::Wiggle),
        in_seconds: 0.7,
        out_seconds: 0.5,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Stamp Down",
        enter: Some(MoveKind::Stomp),
        exit: Some(MoveKind::Fade),
        combo: None,
        in_seconds: 0.4,
        out_seconds: 0.4,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Spin Round",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Spin),
        combo: Some(CycleKind::Spin),
        in_seconds: 0.8,
        out_seconds: 0.8,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Soft Sway",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::SlideRight),
        combo: Some(CycleKind::Sway),
        in_seconds: 0.6,
        out_seconds: 0.6,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
    FootagePreset {
        name: "Shimmer In",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        combo: Some(CycleKind::Shimmer),
        in_seconds: 0.5,
        out_seconds: 0.5,
        combo_seconds: 1.0,
        combo_amount: 1.0,
    },
];

/// The motion a preset pick writes: the preset's three slots, at the
/// preset's lengths, a slot it does not name left empty. The lengths
/// are clamped to what a move may take, as a hand pick clamps them.
/// The combo lands in the model's `repeat` slot: same slot the Combo
/// tab writes, only under its footage-facing name.
pub(crate) fn preset_motion(preset: &FootagePreset) -> Motion {
    let length = |seconds: f64| doc_view::len(seconds.clamp(0.05, 60.0));
    Motion {
        enter: preset.enter.map(|kind| Move {
            name: kind.name().to_owned(),
            len: length(preset.in_seconds),
        }),
        exit: preset.exit.map(|kind| Move {
            name: kind.name().to_owned(),
            len: length(preset.out_seconds),
        }),
        repeat: preset.combo.map(|kind| Loop {
            name: kind.name().to_owned(),
            lap: length(preset.combo_seconds),
            amount: preset.combo_amount.clamp(0.0, 2.0),
        }),
    }
}

/// The preset a motion already wears, as its place in
/// [`FOOTAGE_PRESETS`], or -1 when its three slots match none - which
/// is also what a motion with nothing set reads as. The match is by
/// the slot names alone: a length retimed after the pick does not
/// unpick it.
pub(crate) fn matching_preset(motion: &Motion) -> i32 {
    let enter = motion.enter.as_ref().map(|held| held.name.as_str());
    let exit = motion.exit.as_ref().map(|held| held.name.as_str());
    let combo = motion.repeat.as_ref().map(|held| held.name.as_str());
    FOOTAGE_PRESETS
        .iter()
        .position(|preset| {
            preset.enter.map(MoveKind::name) == enter
                && preset.exit.map(MoveKind::name) == exit
                && preset.combo.map(CycleKind::name) == combo
        })
        .map_or(-1, |place| place as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_is_distinct_and_named() {
        assert!(!FOOTAGE_PRESETS.is_empty(), "the table holds presets");
        for (index, preset) in FOOTAGE_PRESETS.iter().enumerate() {
            assert!(!preset.name.is_empty(), "preset {index} has a name");
            assert!(
                FOOTAGE_PRESETS[..index]
                    .iter()
                    .all(|held| held.name != preset.name),
                "preset name {:?} repeats",
                preset.name
            );
            assert!(
                FOOTAGE_PRESETS[..index].iter().all(|held| {
                    (held.enter, held.exit, held.combo) != (preset.enter, preset.exit, preset.combo)
                }),
                "preset {:?} repeats a slot combo",
                preset.name
            );
            assert!(
                (0.05..=60.0).contains(&preset.in_seconds)
                    && (0.05..=60.0).contains(&preset.out_seconds)
                    && (0.05..=60.0).contains(&preset.combo_seconds),
                "preset {:?} has a length out of range",
                preset.name
            );
            assert!(
                (0.0..=2.0).contains(&preset.combo_amount),
                "preset {:?} has an amount out of range",
                preset.name
            );
        }
    }

    #[test]
    fn a_preset_pick_round_trips_to_itself() {
        for (index, preset) in FOOTAGE_PRESETS.iter().enumerate() {
            assert_eq!(
                matching_preset(&preset_motion(preset)),
                index as i32,
                "preset {:?} does not match itself after a pick",
                preset.name
            );
        }
        assert_eq!(matching_preset(&Motion::default()), -1);
    }
}
