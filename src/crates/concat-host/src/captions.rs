// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! What was said in a clip, as captions: the one way words heard become
//! captions, for every caller - the desktop's Captions sheet, the phone app
//! and an agent through the API - so captions look and time the same
//! whoever asked for them.
//!
//! Captions go on a caption lane, laid by one `PlaceCaptions`: one edit
//! however many there are, and one look the lane keeps, so restyling them
//! all is one `SetCaptionLook` rather than an edit to every caption.

use concat_doc::commands::{Command, Cue};
use concat_doc::model::{CaptionLook, Motion, Title, WipeDirection, WordFx, WordHighlight};
use concat_doc::{Tick, TickDur, TickLen};

/// Where a caption sits, by the sheet's row: a frame-height fraction from
/// the centre, positive down. Bottom, centre, top.
pub const CAPTION_OFFSETS: [f64; 3] = [0.35, 0.0, -0.35];

/// A caption's cap height by the sheet's row, as a fraction of the frame:
/// small, medium, large.
pub const CAPTION_SIZES: [f64; 3] = [0.04, 0.05, 0.065];

/// The shortest a caption stays up, in seconds: a word on its own is not a
/// flicker.
const SHORTEST: f64 = 0.2;

/// One stretch of speech: when it starts and ends in the clip's own
/// source, in seconds, and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    /// Seconds into the clip's sound.
    pub start: f64,
    /// Seconds into the clip's sound.
    pub end: f64,
    /// What was said.
    pub text: String,
    /// One timed word per word of `text`, in seconds from `start`;
    /// empty where the stretch was not heard with usable per-word
    /// times. Timings that are not one per word of `text` are left out
    /// when the cues are made, never keyed against other words.
    pub words: Vec<WordTiming>,
}

/// One word heard, timed: when it was said, in seconds from its
/// stretch's start.
#[derive(Clone, Debug, PartialEq)]
pub struct WordTiming {
    /// What was said.
    pub text: String,
    /// Seconds from the stretch's start.
    pub start: f64,
    /// Seconds from the stretch's start.
    pub end: f64,
}

/// The cues for what was heard in a clip that starts at `clip_start` on
/// the timeline and plays at `speed`: one a stretch, cut into lines of
/// at most [`CAPTION_WORDS_PER_LINE`] words, where it was said and never
/// shorter than a word can be read. Stretches with no words are left
/// out.
pub fn heard_cues(heard: &[Heard], clip_start: f64, speed: f64) -> Vec<Cue> {
    let speed = if speed > 0.0 { speed } else { 1.0 };
    heard
        .iter()
        .filter(|stretch| !stretch.text.trim().is_empty())
        .filter_map(|stretch| {
            let start = Tick::from_display_seconds((clip_start + stretch.start / speed).max(0.0))?;
            let seconds = ((stretch.end - stretch.start) / speed).max(SHORTEST);
            let len = TickLen::try_from(Tick::from_display_seconds(seconds)?.get()).ok()?;
            // The words' starts, in seconds from the cue's start, at
            // the clip's speed; left out where they are not one per
            // word of what was said.
            let words = stretch.text.trim().to_owned();
            let word_timings = if stretch.words.len() == words.split_whitespace().count() {
                stretch
                    .words
                    .iter()
                    .map(|word| concat_doc::commands::WordTiming {
                        text: word.text.clone(),
                        start: word.start / speed,
                        end: word.end / speed,
                    })
                    .collect()
            } else {
                Vec::new()
            };
            Some(Cue {
                start,
                len,
                words,
                word_timings,
            })
        })
        .flat_map(split_cue)
        .collect()
}

/// The most words one generated caption holds: the online short-form
/// recipe — Kapwing, VEED and CapCut online all set two to four words
/// a line, centred in the lower third — so a long stretch of speech is
/// cut into lines of at most this many, and a line never runs the whole
/// width of the frame. A fixed width cannot do it: a width that holds
/// three words across a landscape frame holds one down a vertical one,
/// so the cut is by words, and the render wraps each line at the
/// frame's edge as before.
pub const CAPTION_WORDS_PER_LINE: usize = 4;

/// A stretch's words in balanced groups of at most
/// [`CAPTION_WORDS_PER_LINE`]: five words go 3+2, six 3+3, nine
/// 3+3+3 — never 4+1, a one-word tail is a flicker. Each group is the
/// word it starts on and how many it holds. Four or fewer words stay
/// one group.
pub fn word_groups(word_count: usize) -> Vec<(usize, usize)> {
    if word_count == 0 {
        return Vec::new();
    }
    let groups = word_count.div_ceil(CAPTION_WORDS_PER_LINE).max(1);
    let base = word_count / groups;
    let extra = word_count % groups;
    let mut out = Vec::with_capacity(groups);
    let mut at = 0;
    for group in 0..groups {
        let count = base + usize::from(group < extra);
        out.push((at, count));
        at += count;
    }
    out
}

/// One cue cut into lines of at most [`CAPTION_WORDS_PER_LINE`] words,
/// balanced as [`word_groups`] cuts them, each line its own cue: a
/// generated caption is two to four words a line, however long the
/// stretch heard was. A line keeps the words' own timings where the cue
/// has one per word, re-based to the line's start, and otherwise takes
/// an even share of the cue's length, so its reveal still keys evenly.
/// A cue of four or fewer words comes back as it was.
pub fn split_cue(cue: Cue) -> Vec<Cue> {
    let words: Vec<&str> = cue.words.split_whitespace().collect();
    let groups = word_groups(words.len());
    if groups.len() <= 1 {
        return vec![cue];
    }
    let timed = cue.word_timings.len() == words.len();
    let total = TickDur::from(cue.len).display_seconds();
    let start = cue.start.display_seconds();
    groups
        .into_iter()
        .filter_map(|(first, count)| {
            let text: Vec<&str> = words[first..first + count].to_vec();
            let (at, seconds, timings) = if timed {
                let held = &cue.word_timings[first..first + count];
                let at = held[0].start;
                let seconds = (held[count - 1].end - at).max(SHORTEST);
                let timings = held
                    .iter()
                    .map(|word| concat_doc::commands::WordTiming {
                        text: word.text.clone(),
                        start: word.start - at,
                        end: word.end - at,
                    })
                    .collect();
                (at, seconds, timings)
            } else {
                let at = total * first as f64 / words.len() as f64;
                let seconds = (total * count as f64 / words.len() as f64).max(SHORTEST);
                (at, seconds, Vec::new())
            };
            let start = Tick::from_display_seconds(start + at)?;
            let len = TickLen::try_from(Tick::from_display_seconds(seconds)?.get()).ok()?;
            Some(Cue {
                start,
                len,
                words: text.join(" "),
                word_timings: timings,
            })
        })
        .collect()
}

/// A caption lane's look: the kept look where there is one (family,
/// weight, colours, stroke, shadow, background) at the sheet's size and
/// place, the generated caption's own look otherwise — the dominant
/// online short-form look (Kapwing, VEED, CapCut online): a heavy bold
/// sans, white with a soft black outline and shadow, no plate, centred
/// in the lower third. `look` is (offset from the middle, size).
/// `motion` is how the captions on the lane move; empty is still.
/// `reveal` is whether they reveal word by word; `highlight` is how the
/// word being spoken is emphasised, and `word_fx` what each word does
/// as it arrives.
pub fn caption_look(
    look: (f64, f64),
    base: Option<&Title>,
    motion: Motion,
    reveal: bool,
    highlight: WordHighlight,
    word_fx: WordFx,
) -> CaptionLook {
    let (offset_y, font_size) = look;
    let title = match base {
        Some(base) => Title {
            content: String::new(),
            font_size,
            max_width: 0.0,
            max_height: 0.0,
            // Runs are some words' looks, and these are other words.
            runs: Vec::new(),
            ..base.clone()
        },
        None => Title {
            content: String::new(),
            // Montserrat ExtraBold at the sheet's size: the face and
            // weight Kapwing and VEED both call the short-form
            // default, in the bundled faces. The soft black outline
            // and the shadow are the title default's; the plate stays
            // off and the words stay centred.
            font_family: "Montserrat".to_owned(),
            font_size,
            font_weight: 800.0,
            stroke_width: 0.008,
            ..Title::default()
        },
    };
    CaptionLook {
        title,
        offset_y,
        motion,
        reveal,
        highlight,
        word_fx,
        reveal_reverse: false,
        wipe: WipeDirection::default(),
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
        // Fresh captions start on the proportional timing: no user
        // duration is set until the Animations tab sets one.
        in_out_duration: None,
        loop_duration: None,
    }
}

/// `cues` laid on a new caption lane in `look` over `base`, as one edit.
/// `motion` is how the captions on the lane move; empty is still.
/// `reveal` is whether they reveal word by word. None when no cue has
/// words.
pub fn place_captions(
    cues: Vec<Cue>,
    look: (f64, f64),
    base: Option<&Title>,
    motion: Motion,
    reveal: bool,
    highlight: WordHighlight,
    word_fx: WordFx,
) -> Option<Command> {
    let cues: Vec<Cue> = cues
        .into_iter()
        .filter(|cue| !cue.words.trim().is_empty())
        .collect();
    (!cues.is_empty()).then(|| Command::PlaceCaptions {
        lane: None,
        look: caption_look(look, base, motion, reveal, highlight, word_fx),
        cues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_doc::Doc;
    use concat_doc::model::{Color, Content, LaneId};

    fn heard(start: f64, end: f64, text: &str) -> Heard {
        Heard {
            start,
            end,
            text: text.to_owned(),
            words: Vec::new(),
        }
    }

    fn timed(start: f64, end: f64, text: &str) -> Heard {
        Heard {
            start,
            end,
            text: text.to_owned(),
            words: vec![
                WordTiming {
                    text: "one".to_owned(),
                    start: 0.0,
                    end: 0.4,
                },
                WordTiming {
                    text: "two".to_owned(),
                    start: 0.9,
                    end: 1.4,
                },
            ],
        }
    }

    fn secs(len: TickLen) -> f64 {
        concat_doc::TickDur::from(len).display_seconds()
    }

    #[test]
    fn a_stretch_lands_where_it_was_said_at_the_clips_speed() {
        let cues = heard_cues(
            &[heard(2.0, 4.0, " hello "), heard(5.0, 5.05, "hi")],
            10.0,
            2.0,
        );
        assert_eq!(cues[0].start.display_seconds(), 11.0);
        assert_eq!(secs(cues[0].len), 1.0);
        assert_eq!(cues[0].words, "hello");
        assert_eq!(cues[1].start.display_seconds(), 12.5);
        assert_eq!(secs(cues[1].len), SHORTEST, "long enough to read");
    }

    #[test]
    fn a_stretch_with_no_words_is_left_out() {
        assert!(heard_cues(&[heard(0.0, 1.0, "   ")], 0.0, 1.0).is_empty());
        assert!(
            place_captions(
                Vec::new(),
                (0.0, 0.05),
                None,
                Motion::default(),
                false,
                WordHighlight::default(),
                WordFx::default()
            )
            .is_none()
        );
    }

    /// Timed words ride with their cue, at the clip's speed; timings
    /// that are not one per word of what was said are left out.
    #[test]
    fn timed_words_ride_with_their_cue_at_the_clips_speed() {
        let cues = heard_cues(&[timed(2.0, 4.0, " one two ")], 10.0, 2.0);
        assert_eq!(cues.len(), 1);
        assert_eq!(cues[0].words, "one two");
        let starts: Vec<f64> = cues[0].word_timings.iter().map(|word| word.start).collect();
        assert_eq!(starts, vec![0.0, 0.45]);
        assert_eq!(cues[0].word_timings[1].text, "two");

        let mistimed = Heard {
            text: "one two three".to_owned(),
            ..timed(2.0, 4.0, " one two ")
        };
        assert!(
            heard_cues(&[mistimed], 10.0, 2.0)[0]
                .word_timings
                .is_empty(),
            "two timings, three words"
        );
    }

    /// Placed captions are one edit on one new caption lane, each a title
    /// in the lane's look with its own words; one change to the look
    /// restyles them all and keeps their words.
    #[test]
    fn captions_are_one_lane_one_edit_and_one_look() {
        let mut doc = Doc::new();
        let lanes = doc.model().lanes.len();
        let cues = heard_cues(
            &[
                heard(0.0, 1.5, "one"),
                heard(1.0, 3.0, "two"),
                heard(4.0, 5.0, "three"),
            ],
            0.0,
            1.0,
        );
        let command = place_captions(
            cues,
            (CAPTION_OFFSETS[0], CAPTION_SIZES[1]),
            None,
            Motion::default(),
            false,
            WordHighlight::default(),
            WordFx::default(),
        )
        .expect("words to place");
        let lane: LaneId = doc
            .apply(command)
            .created
            .expect("the lane")
            .typed()
            .expect("a lane");
        assert_eq!(doc.model().lanes.len(), lanes + 1, "one new lane");
        let on = |doc: &Doc| -> Vec<(String, Color, f64)> {
            doc.model()
                .items
                .index()
                .on_lane(lane)
                .filter_map(|(id, _, _)| doc.model().items.get(id).cloned())
                .map(|item| match &item.content {
                    Content::Title(title) => (
                        title.content.clone(),
                        title.color,
                        item.picture.offset_y.value,
                    ),
                    _ => panic!("a title"),
                })
                .collect()
        };
        let captions = on(&doc);
        assert_eq!(captions.len(), 3);
        assert!(captions.iter().all(|c| c.2 == CAPTION_OFFSETS[0]));
        let mut look = doc
            .model()
            .lanes
            .get(lane)
            .and_then(|lane| lane.captions.clone())
            .expect("a caption lane");
        let gold = Color::rgb(0xff, 0xd6, 0x0a);
        look.title.color = gold;
        look.offset_y = -0.3;
        doc.apply(Command::SetCaptionLook {
            lane,
            look: Some(look),
        });
        assert_eq!(
            on(&doc),
            vec![
                ("one".to_owned(), gold, -0.3),
                ("two".to_owned(), gold, -0.3),
                ("three".to_owned(), gold, -0.3),
            ]
        );
    }

    /// The generated caption's own look is the dominant online
    /// short-form one: a heavy bold sans, white with a soft black
    /// outline and shadow, no plate, centred in the lower third.
    #[test]
    fn generated_captions_default_to_the_heavy_bold_look() {
        let look = caption_look(
            (CAPTION_OFFSETS[0], CAPTION_SIZES[2]),
            None,
            Motion::default(),
            false,
            WordHighlight::default(),
            WordFx::default(),
        );
        assert_eq!(look.title.font_family, "Montserrat");
        assert_eq!(look.title.font_weight, 800.0);
        assert_eq!(look.title.font_size, CAPTION_SIZES[2]);
        assert_eq!(look.title.color, Color::WHITE);
        assert_eq!(look.title.stroke_color, Color::BLACK);
        assert_eq!(look.title.stroke_width, 0.008);
        assert!(look.title.shadow, "the soft shadow stays");
        assert_eq!(look.title.plate, None);
        assert_eq!(look.offset_y, CAPTION_OFFSETS[0]);
    }

    /// Word groups are balanced and never leave a one-word tail: five
    /// words go 3+2, nine go 3+3+3, four or fewer stay whole.
    #[test]
    fn word_groups_are_balanced() {
        assert!(word_groups(0).is_empty());
        assert_eq!(word_groups(1), vec![(0, 1)]);
        assert_eq!(word_groups(4), vec![(0, 4)]);
        assert_eq!(word_groups(5), vec![(0, 3), (3, 2)]);
        assert_eq!(word_groups(6), vec![(0, 3), (3, 3)]);
        assert_eq!(word_groups(7), vec![(0, 4), (4, 3)]);
        assert_eq!(word_groups(9), vec![(0, 3), (3, 3), (6, 3)]);
    }

    /// A long stretch is cut into lines of two to four words, each
    /// keeping its words' own timings re-based to the line's start, so
    /// the reveal still keys on the speech.
    #[test]
    fn a_long_timed_stretch_is_cut_into_lines() {
        let words: Vec<WordTiming> = [
            "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
        ]
        .iter()
        .enumerate()
        .map(|(index, text)| WordTiming {
            text: (*text).to_owned(),
            start: index as f64,
            end: index as f64 + 0.9,
        })
        .collect();
        let cues = heard_cues(
            &[Heard {
                start: 0.0,
                end: 9.0,
                text: "one two three four five six seven eight nine".to_owned(),
                words,
            }],
            0.0,
            1.0,
        );
        assert_eq!(cues.len(), 3, "3+3+3, never 4+4+1");
        assert_eq!(cues[0].words, "one two three");
        assert_eq!(cues[1].words, "four five six");
        assert_eq!(cues[2].words, "seven eight nine");
        assert_eq!(cues[1].start.display_seconds(), 3.0);
        assert_eq!(secs(cues[1].len), 2.9);
        let starts: Vec<f64> = cues[1].word_timings.iter().map(|word| word.start).collect();
        assert_eq!(starts, vec![0.0, 1.0, 2.0], "re-based to the line");
    }

    /// Without timings a long stretch is cut the same way, each line
    /// taking an even share of the stretch's length.
    #[test]
    fn a_long_untimed_stretch_is_cut_evenly() {
        let cues = heard_cues(&[heard(0.0, 5.0, "one two three four five")], 0.0, 1.0);
        assert_eq!(cues.len(), 2, "3+2, never 4+1");
        assert_eq!(cues[0].words, "one two three");
        assert_eq!(cues[1].words, "four five");
        assert_eq!(cues[0].start.display_seconds(), 0.0);
        assert_eq!(secs(cues[0].len), 3.0);
        assert_eq!(cues[1].start.display_seconds(), 3.0);
        assert_eq!(secs(cues[1].len), 2.0);
        assert!(cues.iter().all(|cue| cue.word_timings.is_empty()));
    }
}
