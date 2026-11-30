// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The footage Combo tab: the Combo-named entries a video or still clip
//! picks its continuous motion from, in the inspector's Animate panel.
//!
//! CapCut's footage Animation popup has three tabs — In, Out, Combo —
//! and no Loop tab: Combo replaces Loop (Part 5 §(d)). Cupcat's model
//! has no Combo type, and this file does not add one: Combo is the
//! footage-facing name for the existing continuous-motion slot, the
//! `repeat: Option<Loop>` on `model::Motion`, which the text Loop tab
//! writes through `ClipField::MotionLoop`. A Combo pick writes that same
//! slot through `ClipField::MotionCombo` and `set_combo` in the
//! inspector; a text clip never reads this table.
//!
//! Only the DIRECT entries live here: a Combo name whose motion is
//! exactly what an existing `Cycle` in `concat_core::motion` does
//! (rotation → Spin, scale swell → Pulse, stepped shake → Jitter,
//! lateral drift → Drift, brightness ripple → Shimmer, and so on).
//! The full mapping of all 197 Part 5 Combo names — DIRECT, the
//! NEW-PRIMITIVE ones a later engine stream could build, the one NOT
//! YET, and the IMPOSSIBLE ones the engine has no channel for — is
//! `CAPCUT-FOOTAGE-COMBO-MAP.md` at the repo root; keep the two in
//! step. A name with no real mapping is never listed here, and never
//! renamed onto a Cycle that is not what it does.
//!
//! Three Cycles have no DIRECT Combo name — Sway, Flicker and Breathe
//! — so a clip wearing one of those (a preset sets Breathe, for
//! example) reads as no Combo tile picked (`combo_place` returns -1).
//! That is the honest gap, not a missing row.
//!
//! Part 5 did not confirm that In and Combo combine in playback — Spin
//! (Combo) applied with Slide Right (In) still on was not clearly
//! visible in stills — so nothing here assumes they do: each slot is
//! independently optional, and a later verdict can drop a slot from a
//! preset by setting it to `None` without touching the model, the
//! inspector or the panel.

use concat_core::motion::Cycle as CycleKind;

/// One Combo entry: the name the tab shows, and the Cycle it sets.
/// Names are plain descriptions from the Part 5 list, in Part 5's
/// order; the Cycle is what the clip actually does when the entry is
/// picked. Several entries share one Cycle.
pub(crate) struct ComboEntry {
    pub name: &'static str,
    pub cycle: CycleKind,
}

/// The Combo tab's entries, in Part 5's order. The panel's names are
/// the same list, in the same order — keep the two in step; see the
/// `combos` property in `ui/inspector/clip-inspector.slint`.
pub(crate) static COMBO_ENTRIES: &[ComboEntry] = &[
    ComboEntry {
        name: "Pulse Circle",
        cycle: CycleKind::Pulse,
    },
    ComboEntry {
        name: "Soft Glimmer",
        cycle: CycleKind::Shimmer,
    },
    ComboEntry {
        name: "Spin",
        cycle: CycleKind::Spin,
    },
    ComboEntry {
        name: "Panel Slide",
        cycle: CycleKind::Drift,
    },
    ComboEntry {
        name: "Wavering Bump",
        cycle: CycleKind::Wiggle,
    },
    ComboEntry {
        name: "Foil Shimmer",
        cycle: CycleKind::Shimmer,
    },
    ComboEntry {
        name: "Ripple Settle",
        cycle: CycleKind::Pulse,
    },
    ComboEntry {
        name: "Highspeed Slide",
        cycle: CycleKind::Drift,
    },
    ComboEntry {
        name: "Spin Loop",
        cycle: CycleKind::Spin,
    },
    ComboEntry {
        name: "Sparkle Shine",
        cycle: CycleKind::Shimmer,
    },
    ComboEntry {
        name: "Rotate Out",
        cycle: CycleKind::Spin,
    },
    ComboEntry {
        name: "Motion Shake",
        cycle: CycleKind::Jitter,
    },
    ComboEntry {
        name: "Rhythmic Zoom",
        cycle: CycleKind::Pulse,
    },
    ComboEntry {
        name: "Radiant Pulse",
        cycle: CycleKind::Pulse,
    },
    ComboEntry {
        name: "Radial Beat",
        cycle: CycleKind::Heartbeat,
    },
    ComboEntry {
        name: "Nanogram Tremor",
        cycle: CycleKind::Jitter,
    },
    ComboEntry {
        name: "Vertical Pull",
        cycle: CycleKind::Float,
    },
    ComboEntry {
        name: "Ripple Shock",
        cycle: CycleKind::Pulse,
    },
    ComboEntry {
        name: "Ripple Pulse",
        cycle: CycleKind::Pulse,
    },
    ComboEntry {
        name: "Pump Closer",
        cycle: CycleKind::Pulse,
    },
    ComboEntry {
        name: "Nanogram Shift",
        cycle: CycleKind::Drift,
    },
    ComboEntry {
        name: "Buzz Quake",
        cycle: CycleKind::Jitter,
    },
    ComboEntry {
        name: "Dynamic Shake II",
        cycle: CycleKind::Jitter,
    },
    ComboEntry {
        name: "Realign Slide",
        cycle: CycleKind::Drift,
    },
    ComboEntry {
        name: "Slide Loop",
        cycle: CycleKind::Drift,
    },
];

/// The Cycle a Combo place sets, or None past the table.
pub(crate) fn combo_cycle(place: usize) -> Option<CycleKind> {
    COMBO_ENTRIES.get(place).map(|entry| entry.cycle)
}

/// Where the loop named `kind` sits in the Combo tab: the first entry
/// whose Cycle it is, or -1 for none, for a name the app does not know,
/// or for a Cycle no Combo entry names (Sway, Flicker, Breathe).
/// The panel reads this as `motion-combo`, so a clip whose continuous
/// motion came from a preset or the Loop tab still shows its Combo
/// tile when it has one.
pub(crate) fn combo_place(kind: Option<&str>) -> i32 {
    let Some(kind) = kind else { return -1 };
    let Some(found) = CycleKind::parse(kind) else {
        return -1;
    };
    COMBO_ENTRIES
        .iter()
        .position(|entry| entry.cycle == found)
        .map_or(-1, |place| place as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_is_distinct_and_named() {
        assert!(!COMBO_ENTRIES.is_empty(), "the table holds entries");
        for (index, entry) in COMBO_ENTRIES.iter().enumerate() {
            assert!(!entry.name.is_empty(), "entry {index} has a name");
            assert!(
                COMBO_ENTRIES[..index]
                    .iter()
                    .all(|held| held.name != entry.name),
                "entry name {:?} repeats",
                entry.name
            );
            // The Cycle reads back by its own name, so the table can
            // only hold Cycles the engine has.
            assert_eq!(CycleKind::parse(entry.cycle.name()), Some(entry.cycle));
        }
    }

    #[test]
    fn a_combo_pick_reads_back_as_its_first_entry() {
        for entry in COMBO_ENTRIES {
            let place = combo_place(Some(entry.cycle.name()));
            assert!(place >= 0, "cycle {:?} has no Combo entry", entry.cycle);
            assert_eq!(
                COMBO_ENTRIES[place as usize].cycle, entry.cycle,
                "cycle {:?} does not read back to itself",
                entry.cycle
            );
        }
        // The three Cycles no Combo name maps to read as none, as does
        // nothing set and a name the app does not know.
        for kind in [CycleKind::Sway, CycleKind::Flicker, CycleKind::Breathe] {
            assert_eq!(combo_place(Some(kind.name())), -1, "{kind:?}");
        }
        assert_eq!(combo_place(None), -1);
        assert_eq!(combo_place(Some("not-a-cycle")), -1);
    }

    #[test]
    fn a_place_past_the_table_sets_nothing() {
        assert_eq!(combo_cycle(COMBO_ENTRIES.len()), None);
        assert_eq!(combo_cycle(COMBO_ENTRIES.len() + 10), None);
    }
}
