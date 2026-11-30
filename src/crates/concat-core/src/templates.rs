// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! Video templates: small pre-built sequences with placeholder slots.
//!
//! A template is a saved mini-timeline: ordered clips, a dissolve or two,
//! and words, with slots the person's own media fills. It is the shape of
//! CapCut's Templates panel — a pre-built sequence applied with one click,
//! its placeholders filled with your own media — with none of CapCut's
//! templates, stock media, music or assets in it: the three built-ins here
//! are original, and a slot holds nothing until the person fills it.
//!
//! What a template is, as a model, is only this file: the editor lays its
//! steps out with document commands (`concat`'s `panes::templates`), and
//! the bundles a person saves themselves live in `concat-host`
//! (`templates::save` / `templates::instantiate`). Nothing here reads a
//! file, a network, or a CapCut asset.
//!
//! The steps, in order:
//!
//! - [`TemplateStep::Slot`] — a placeholder for the person's own media,
//!   laid end to end on the main lane; it moves the point by its seconds.
//! - [`TemplateStep::Title`] — words over the picture at the point as it
//!   stands; it does not move the point, so a title at the head of a
//!   template plays over the opening slot.
//! - [`TemplateStep::TitleCard`] — words on a card of their own after the
//!   last slot; it moves the point by its seconds.
//! - [`TemplateStep::Dissolve`] — a dissolve over the cut into the next
//!   slot; it does not move the point, and one with no slot after it is a
//!   mistake [`VideoTemplate::validate`] refuses.

/// What kind of file a slot wants.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SlotKind {
    /// Moving pictures, with or without sound.
    Video,
    /// A still, held for the slot's seconds.
    Photo,
    /// Sound alone.
    Audio,
}

/// One step of a template, in the order it plays.
#[derive(Clone, PartialEq, Debug)]
pub enum TemplateStep {
    /// A placeholder for the person's own media, laid end to end.
    Slot {
        /// What the slot is called while it waits: "Opening clip".
        label: &'static str,
        /// What kind of file belongs here.
        kind: SlotKind,
        /// How long the slot runs, in seconds; above zero.
        seconds: f64,
    },
    /// Words over the picture at the point as it stands.
    Title {
        /// The words.
        text: &'static str,
        /// How long they show, in seconds; above zero.
        seconds: f64,
    },
    /// Words on a card of their own, after the last slot.
    TitleCard {
        /// The words.
        text: &'static str,
        /// How long the card runs, in seconds; above zero.
        seconds: f64,
    },
    /// A dissolve over the cut into the next slot.
    Dissolve {
        /// How long the dissolve runs, in seconds; above zero.
        seconds: f64,
    },
}

/// One pre-built sequence.
#[derive(Clone, PartialEq, Debug)]
pub struct VideoTemplate {
    /// The id the editor is handed back when the card is clicked; stable
    /// forever, like a package id.
    pub id: &'static str,
    /// The name the card shows.
    pub name: &'static str,
    /// One line saying what it is for.
    pub blurb: &'static str,
    /// The steps, in the order they play.
    pub steps: &'static [TemplateStep],
}

impl VideoTemplate {
    /// How many slots the person has to fill.
    pub fn slots(&self) -> usize {
        self.steps
            .iter()
            .filter(|step| matches!(step, TemplateStep::Slot { .. }))
            .count()
    }

    /// How long the template runs, in seconds: the slots end to end, plus
    /// any title cards after them. Titles over the picture and dissolves
    /// do not add time.
    pub fn duration_seconds(&self) -> f64 {
        self.steps
            .iter()
            .map(|step| match step {
                TemplateStep::Slot { seconds, .. } | TemplateStep::TitleCard { seconds, .. } => {
                    *seconds
                }
                TemplateStep::Title { .. } | TemplateStep::Dissolve { .. } => 0.0,
            })
            .sum()
    }

    /// Whether the template is one the editor can lay out: an id and a
    /// name, at least one slot to fill, every length finite and above
    /// zero, every label and text non-empty, and no dissolve with no slot
    /// after it — a dissolve is a cut into something, and into nothing it
    /// is a step that does nothing.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("a template needs an id".to_owned());
        }
        if self.name.is_empty() {
            return Err(format!("template {:?} needs a name", self.id));
        }
        if self.slots() == 0 {
            return Err(format!("template {:?} has no slot to fill", self.id));
        }
        let mut saw_slot = false;
        for step in self.steps {
            let seconds = match step {
                TemplateStep::Slot { label, seconds, .. } => {
                    if label.is_empty() {
                        return Err(format!("template {:?} has a slot with no label", self.id));
                    }
                    *seconds
                }
                TemplateStep::Title { text, seconds }
                | TemplateStep::TitleCard { text, seconds } => {
                    if text.is_empty() {
                        return Err(format!("template {:?} has empty words", self.id));
                    }
                    *seconds
                }
                TemplateStep::Dissolve { seconds } => *seconds,
            };
            if !seconds.is_finite() || seconds <= 0.0 {
                return Err(format!(
                    "template {:?} has a step of {seconds} seconds",
                    self.id
                ));
            }
            match step {
                TemplateStep::Slot { .. } => saw_slot = true,
                TemplateStep::Dissolve { .. } if !saw_slot => {
                    return Err(format!(
                        "template {:?} dissolves before its first slot",
                        self.id
                    ));
                }
                _ => {}
            }
        }
        if matches!(self.steps.last(), Some(TemplateStep::Dissolve { .. })) {
            return Err(format!(
                "template {:?} ends on a dissolve, with no slot after it",
                self.id
            ));
        }
        Ok(())
    }
}

/// The built-ins: original sequences, short on purpose — a template is a
/// start, not a finished video. No CapCut template, name, stock clip or
/// asset is copied here; only the concept (a pre-built sequence with
/// placeholders) is CapCut's, and that is an editor's ordinary idea.
pub fn builtins() -> &'static [VideoTemplate] {
    &[
        VideoTemplate {
            id: "quick-intro",
            name: "Quick Intro",
            blurb: "A title over your opening clip.",
            steps: &[
                TemplateStep::Title {
                    text: "Your title here",
                    seconds: 3.0,
                },
                TemplateStep::Slot {
                    label: "Opening clip",
                    kind: SlotKind::Video,
                    seconds: 4.0,
                },
            ],
        },
        VideoTemplate {
            id: "photo-slideshow",
            name: "Photo Slideshow",
            blurb: "Three photos, one after another, dissolved between.",
            steps: &[
                TemplateStep::Slot {
                    label: "Photo 1",
                    kind: SlotKind::Photo,
                    seconds: 3.0,
                },
                TemplateStep::Dissolve { seconds: 0.5 },
                TemplateStep::Slot {
                    label: "Photo 2",
                    kind: SlotKind::Photo,
                    seconds: 3.0,
                },
                TemplateStep::Dissolve { seconds: 0.5 },
                TemplateStep::Slot {
                    label: "Photo 3",
                    kind: SlotKind::Photo,
                    seconds: 3.0,
                },
            ],
        },
        VideoTemplate {
            id: "simple-outro",
            name: "Simple Outro",
            blurb: "Your closing clip, then a thank-you card.",
            steps: &[
                TemplateStep::Slot {
                    label: "Closing clip",
                    kind: SlotKind::Video,
                    seconds: 4.0,
                },
                TemplateStep::TitleCard {
                    text: "Thanks for watching",
                    seconds: 3.0,
                },
            ],
        },
    ]
}

/// One built-in by its id, or none.
pub fn builtin(id: &str) -> Option<&'static VideoTemplate> {
    builtins().iter().find(|template| template.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_builtins_and_each_valid() {
        assert_eq!(builtins().len(), 3);
        for template in builtins() {
            template.validate().expect(template.id);
        }
    }

    #[test]
    fn durations_count_only_what_advances() {
        // The intro's title plays over its clip; the slideshow's
        // dissolves ride the cuts between photos.
        assert_eq!(builtin("quick-intro").unwrap().duration_seconds(), 4.0);
        assert_eq!(builtin("photo-slideshow").unwrap().duration_seconds(), 9.0);
        assert_eq!(builtin("simple-outro").unwrap().duration_seconds(), 7.0);
    }

    #[test]
    fn slot_counts() {
        assert_eq!(builtin("quick-intro").unwrap().slots(), 1);
        assert_eq!(builtin("photo-slideshow").unwrap().slots(), 3);
        assert_eq!(builtin("simple-outro").unwrap().slots(), 1);
    }

    #[test]
    fn unknown_id_is_none() {
        assert!(builtin("capcut-for-you-1").is_none());
    }

    #[test]
    fn a_template_with_no_slot_is_refused() {
        let template = VideoTemplate {
            id: "words-only",
            name: "Words Only",
            blurb: "",
            steps: &[TemplateStep::Title {
                text: "Hello",
                seconds: 3.0,
            }],
        };
        assert!(template.validate().is_err());
    }

    #[test]
    fn a_trailing_dissolve_is_refused() {
        let template = VideoTemplate {
            id: "fade-to-nothing",
            name: "Fade to Nothing",
            blurb: "",
            steps: &[
                TemplateStep::Slot {
                    label: "Clip",
                    kind: SlotKind::Video,
                    seconds: 4.0,
                },
                TemplateStep::Dissolve { seconds: 0.5 },
            ],
        };
        assert!(template.validate().is_err());
    }

    #[test]
    fn a_zero_length_step_is_refused() {
        let template = VideoTemplate {
            id: "no-time",
            name: "No Time",
            blurb: "",
            steps: &[TemplateStep::Slot {
                label: "Clip",
                kind: SlotKind::Video,
                seconds: 0.0,
            }],
        };
        assert!(template.validate().is_err());
    }
}
