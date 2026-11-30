// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The Templates page: the built-in templates, laid at the playhead.
//!
//! CapCut's Templates panel applies a pre-built sequence with one click
//! and opens it for editing, its placeholders filled with your own media.
//! That is the concept ported here — the templates themselves are
//! original (`concat_core::templates`), and no CapCut template, stock
//! clip, music or asset is copied.
//!
//! Applying one lays its steps out at the playhead, in order: a slot
//! becomes a placeholder clip in the bin — a stand-in with no file behind
//! it, named for what belongs there — a title becomes a title clip over
//! the picture (or a card of its own after the last slot), and a dissolve
//! becomes a Dissolve clip centred on the cut into the next slot. The
//! clips it made are selected, so the timeline shows what arrived.
//!
//! Filling a slot is a drop: drag one of your own files from the bin onto
//! a placeholder clip and it takes the slot's place, keeping its span
//! (see [`crate::studio::Studio::place`], the template path there). A
//! slot also fills through the document's own `FillSlot` command, the
//! way a saved template bundle fills when it is unpacked.
//!
//! What is NOT here yet: the person's own saved templates — the page's
//! "My templates" section still only saves this project as one. Opening
//! a saved bundle means a fresh project, and that flow is not wired.

use concat_core::templates::{SlotKind, TemplateStep, VideoTemplate};
use concat_doc::AnyId;
use concat_doc::commands::Command;
use concat_doc::model::{Media, MediaId, MediaKind, Title};
use slint::SharedString;

use crate::doc_view;
use crate::i18n::{t, tf};
use crate::studio::Studio;
use crate::ui::TemplateCardData;

/// The dissolve a template step lays over a cut: the catalogue's own
/// cross-fade, the same package the Transitions page offers.
const DISSOLVE_PACKAGE: &str = "concat.dissolve";

/// The built-ins as the Templates page's cards.
pub fn builtin_cards() -> Vec<TemplateCardData> {
    concat_core::templates::builtins()
        .iter()
        .map(card_of)
        .collect()
}

impl Studio {
    /// Lays the built-in template `id` out at the playhead. An unknown id
    /// is nothing; with no project open there is nowhere to lay it, and
    /// the person is told so rather than the click failing silently.
    pub fn apply_template(&mut self, id: &str) {
        let Some(template) = concat_core::templates::builtin(id) else {
            return;
        };
        if self.session.is_none() {
            self.notify(&t("templates.openProjectFirst"), true);
            return;
        }
        let start = f64::from(self.playhead.max(0.0));
        let created = run_template(template, start, &mut |command| self.apply(command));
        if created.is_empty() {
            return;
        }
        self.selection = created;
        self.notify(&tf("templates.applied", &[&template.name]), false);
    }
}

/// Lays one template's steps out from `start_seconds`, one command at a
/// time through `apply`, and answers with the ids of the clips it made,
/// as the panels hold them, for the selection.
///
/// A slot is two commands — the placeholder into the bin, then its clip —
/// because the clip needs the id the bin minted, which no batch can know
/// in advance. Each command is its own undo step; that is the honest
/// price of it, and undoing a template takes one Ctrl+Z per step rather
/// than one for the whole apply.
fn run_template(
    template: &VideoTemplate,
    start_seconds: f64,
    apply: &mut dyn FnMut(Command) -> Option<AnyId>,
) -> Vec<String> {
    let mut made = Vec::new();
    let mut cursor = start_seconds.max(0.0);
    let mut dissolve: Option<f64> = None;
    for step in template.steps {
        match step {
            TemplateStep::Slot {
                label,
                kind,
                seconds,
            } => {
                let media = Media {
                    path: String::new(),
                    name: (*label).to_owned(),
                    kind: match kind {
                        SlotKind::Video => MediaKind::Video,
                        SlotKind::Photo => MediaKind::Image,
                        SlotKind::Audio => MediaKind::Audio,
                    },
                    length: Some(doc_view::len(*seconds)),
                    placeholder: true,
                    ..Media::default()
                };
                let Some(media) =
                    apply(Command::AddMedia { media }).and_then(|id| id.typed::<MediaId>())
                else {
                    continue;
                };
                let Some(clip) = apply(Command::AddClipAtFirstFree {
                    media,
                    start: doc_view::tick(cursor),
                }) else {
                    continue;
                };
                made.push(clip.to_string());
                if let Some(span) = dissolve.take() {
                    // Centred on the cut, the way a dragged transition
                    // centres on the nearest cut when it lands.
                    let at = (cursor - span / 2.0).max(0.0);
                    if let Some(transition) = apply(Command::AddTransitionClip {
                        start: doc_view::tick(at),
                        len: Some(doc_view::len(span)),
                        package: DISSOLVE_PACKAGE.to_owned(),
                        name: "Dissolve".to_owned(),
                        lane: None,
                    }) {
                        made.push(transition.to_string());
                    }
                }
                cursor += seconds;
            }
            TemplateStep::Title { text, seconds } | TemplateStep::TitleCard { text, seconds } => {
                let title = Title {
                    content: (*text).to_owned(),
                    ..Title::default()
                };
                if let Some(clip) = apply(Command::AddTextClip {
                    start: doc_view::tick(cursor),
                    len: Some(doc_view::len(*seconds)),
                    lane: None,
                    // Over the picture, not under it.
                    above: true,
                    offset_y: None,
                    title: Some(title),
                    motion: None,
                }) {
                    made.push(clip.to_string());
                }
                // A title over the picture does not move the point; a
                // title card after the last slot does.
                if matches!(step, TemplateStep::TitleCard { .. }) {
                    cursor += seconds;
                }
            }
            TemplateStep::Dissolve { seconds } => dissolve = Some(*seconds),
        }
    }
    made
}

/// The card's row as the page publishes it: shared so the tests below
/// and the page read the same words.
fn card_of(template: &VideoTemplate) -> TemplateCardData {
    TemplateCardData {
        id: template.id.into(),
        name: template.name.into(),
        blurb: template.blurb.into(),
        duration: template.duration_seconds() as f32,
        slots: template.slots() as i32,
    }
}

#[cfg(test)]
mod tests {
    use concat_doc::model::{Content, ItemId};

    use super::*;
    use crate::doc_view::bench::Bench;

    fn run_on_bench(template: &VideoTemplate, start: f64) -> (Bench, Vec<String>) {
        let mut bench = Bench::new();
        let made = run_template(template, start, &mut |command| {
            bench.apply(&command).created
        });
        (bench, made)
    }

    fn items(bench: &Bench) -> Vec<(ItemId, concat_doc::model::Item)> {
        doc_view::items(bench.doc())
            .into_iter()
            .map(|(id, item)| (id, item.clone()))
            .collect()
    }

    fn starts(bench: &Bench) -> Vec<(f64, f64, String)> {
        items(bench)
            .into_iter()
            .map(|(_, item)| {
                (
                    doc_view::start_s(&item),
                    doc_view::len_s(&item),
                    match &item.content {
                        Content::Media(_) => "media".to_owned(),
                        Content::Title(title) => format!("title:{}", title.content),
                        Content::Transition(_) => "transition".to_owned(),
                        _ => "other".to_owned(),
                    },
                )
            })
            .collect()
    }

    #[test]
    fn intro_title_overlays_the_opening_slot() {
        let template = concat_core::templates::builtin("quick-intro").unwrap();
        let (bench, made) = run_on_bench(template, 0.0);
        assert_eq!(made.len(), 2);
        assert_eq!(
            starts(&bench),
            vec![
                (0.0, 4.0, "media".to_owned()),
                (0.0, 3.0, "title:Your title here".to_owned()),
            ]
        );
        // The slot is a placeholder with no file behind it.
        let (_, media) = doc_view::bin(bench.doc()).next().expect("one slot");
        assert!(media.placeholder);
        assert!(media.path.is_empty());
        assert_eq!(media.name, "Opening clip");
    }

    #[test]
    fn slideshow_slots_dissolve_between() {
        let template = concat_core::templates::builtin("photo-slideshow").unwrap();
        let (bench, made) = run_on_bench(template, 0.0);
        assert_eq!(made.len(), 5);
        let rows = starts(&bench);
        let media: Vec<_> = rows
            .iter()
            .filter(|row| row.2 == "media")
            .map(|row| (row.0, row.1))
            .collect();
        assert_eq!(media, vec![(0.0, 3.0), (3.0, 3.0), (6.0, 3.0)]);
        let transitions: Vec<_> = rows
            .iter()
            .filter(|row| row.2 == "transition")
            .map(|row| (row.0, row.1))
            .collect();
        // Centred on the cuts, half a second long.
        assert_eq!(transitions, vec![(2.75, 0.5), (5.75, 0.5)]);
        // Three slots, each its own placeholder: filling one must not
        // fill the others.
        assert_eq!(doc_view::bin(bench.doc()).count(), 3);
        assert!(
            doc_view::bin(bench.doc()).all(|(_, media)| media.placeholder),
            "every slot is a placeholder"
        );
    }

    #[test]
    fn outro_ends_on_its_title_card() {
        let template = concat_core::templates::builtin("simple-outro").unwrap();
        let (bench, made) = run_on_bench(template, 2.0);
        assert_eq!(made.len(), 2);
        let rows = starts(&bench);
        assert!(rows.contains(&(2.0, 4.0, "media".to_owned())));
        assert!(rows.contains(&(6.0, 3.0, "title:Thanks for watching".to_owned())));
    }

    #[test]
    fn cards_carry_the_model() {
        let cards = builtin_cards();
        assert_eq!(cards.len(), 3);
        assert_eq!(cards[0].id, SharedString::from("quick-intro"));
        assert_eq!(cards[1].slots, 3);
        assert!((cards[1].duration - 9.0).abs() < 1e-6);
        assert_eq!(
            card_of(concat_core::templates::builtin("simple-outro").unwrap()).name,
            SharedString::from("Simple Outro")
        );
    }
}
