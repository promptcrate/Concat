// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The bin, caption lanes, lanes and timelines.

use crate::id::TypedId;
use crate::model::{
    Background, CaptionLook, Content, Cover, Effect, EffectId, Entry, Frame, Item, ItemId, Key,
    LaneId, Media, MediaId, Param, Sequence, SequenceId, WipeDirection, WordFx, WordHighlight,
    WordTime,
};
use crate::time::{Tick, TickDur, TickLen};

use super::place::{Stack, is_free, lanes, nearest_gap};
use super::speed::with_in_point;
use super::{CommandError, Cue, Ed, LaneFlag, first_line, refuse};

/// A caption look as a lane holds it: no words or runs of its own.
fn tidy_look(look: &CaptionLook) -> CaptionLook {
    let mut look = look.clone();
    look.title.content.clear();
    look.title.runs.clear();
    look.title.word_timings.clear();
    if !look.offset_y.is_finite() {
        look.offset_y = 0.0;
    }
    look.offset_y = look.offset_y.clamp(-2.0, 2.0);
    look
}

/// The package a word-by-word caption reveals through.
const CAPTION_REVEAL: &str = "concat.caption-reveal";

/// The keys `progress` rides on over a caption of `len`: 0 at its first
/// tick and 1 at its last, so the words reveal steadily across it.
///
/// APPROXIMATE: the split is even, not timed to the spoken words — the
/// reveal map knows each word's order, but nothing here knows when each
/// word is said. A cue that carries word timings gets [`reveal_keys_timed`]
/// instead; this one is only for cues without them.
fn reveal_keys(len: TickLen) -> Vec<Key<f64>> {
    vec![
        Key::linear(Tick::ZERO, 0.0),
        Key::linear(Tick::new(len.get()), 1.0),
    ]
}

/// The keys `progress` rides on over a caption of `len` whose words
/// start at `starts`, in ticks from the caption's start: `i / n` at the
/// `i`th word's start, so the reveal steps with the speech — 0 at the
/// first tick, 1 at the last.
///
/// SPEECH-SYNCED: these keys are the words' own starts, as whisper
/// heard them — but only as far as the timings reach. A caption with no
/// timings gets [`reveal_keys`] instead. The timings live on the
/// caption's title, so a restyle re-keys them the same way.
fn reveal_keys_timed(len: TickLen, starts: &[TickDur]) -> Vec<Key<f64>> {
    let count = starts.len();
    let mut keys = vec![Key::linear(Tick::ZERO, 0.0)];
    for (index, at) in starts.iter().enumerate().skip(1) {
        let at = Tick::ZERO + *at;
        let progress = index as f64 / count as f64;
        match keys.last_mut() {
            Some(last) if last.at == at => last.value = progress,
            _ => keys.push(Key::linear(at, progress)),
        }
    }
    let end = Tick::new(len.get());
    match keys.last_mut() {
        Some(last) if last.at == end => last.value = 1.0,
        _ => keys.push(Key::linear(end, 1.0)),
    }
    keys
}

/// A cue's word timings as the caption keeps them: one per word of
/// what it says, and only then — a count that does not match the words
/// is no timings at all, never keyed against other words.
fn timed_words(cue: &Cue) -> Vec<WordTime> {
    let words = cue.words.split_whitespace().count();
    if cue.word_timings.is_empty() || cue.word_timings.len() != words {
        return Vec::new();
    }
    cue.word_timings
        .iter()
        .map(|word| WordTime {
            start: word.start,
            end: word.end,
        })
        .collect()
}

/// The ticks a caption's kept words start at, within a caption of `len`:
/// each word's start in seconds from the caption's start, drawn in to
/// the caption. Empty where the caption keeps no timings, where they are
/// not one per word of what it says, or where a start is not a time —
/// the reveal then keys evenly.
fn timed_starts(title: &crate::model::Title, len: TickLen) -> Vec<TickDur> {
    let words = title.content.split_whitespace().count();
    if title.word_timings.is_empty() || title.word_timings.len() != words {
        return Vec::new();
    }
    let span = TickDur::from(len);
    let mut starts = Vec::with_capacity(title.word_timings.len());
    for word in &title.word_timings {
        let Some(at) = TickDur::from_display_seconds(word.start) else {
            return Vec::new();
        };
        starts.push(at.clamp(TickDur::ZERO, span));
    }
    starts.sort();
    starts
}

/// The caption-reveal effect's knobs on a caption of `len`, saying
/// `title` in `look`: `progress` keyed on the kept word starts where
/// the caption has them, evenly where it has not; `word_step` one over
/// the word count, so the shader can find the word being spoken; and
/// `highlight`, `soften`, `slide` and `flash` constant from the look,
/// so a restyle keeps the same per-word behaviour instead of silently
/// dropping it.
/// The per-word staggered entrance a revealing caption takes: the
/// entrance moves word by word, not the whole line at once — CapCut's
/// captions animate word by word, and a whole-clip Pose entrance moves
/// the line as one block. Derived from the look, never stored: on
/// where the look reveals and carries an entrance, off otherwise.
/// Direction follows the entrance — slides go their own way; anything
/// else rises, the honest translation stand-in for a scale or rotation
/// entrance, which needs per-word rectangles the baked map does not
/// carry. Returns (stagger amplitude, direction 0 up / 1 down /
/// 2 left / 3 right).
fn stagger_for(look: &CaptionLook) -> (f64, f64) {
    if !look.reveal {
        return (0.0, 0.0);
    }
    let Some(enter) = look.motion.enter.as_ref() else {
        return (0.0, 0.0);
    };
    let dir = match enter.name.as_str() {
        "slide-down" => 1.0,
        "slide-left" => 2.0,
        "slide-right" => 3.0,
        _ => 0.0,
    };
    (1.0, dir)
}

fn reveal_params(
    len: TickLen,
    title: &crate::model::Title,
    look: &CaptionLook,
) -> Vec<(String, Param)> {
    let starts = timed_starts(title, len);
    let progress = if starts.is_empty() {
        reveal_keys(len)
    } else {
        reveal_keys_timed(len, &starts)
    };
    let words = title.content.split_whitespace().count().max(1) as f64;
    let (soften, slide, flash) = match look.word_fx {
        WordFx::None | WordFx::Unknown(_) => (0.0, 0.0, 0.0),
        WordFx::Soft => (0.5, 0.0, 0.0),
        WordFx::Pop => (0.5, 0.0, 1.0),
        WordFx::Slide => (0.5, 1.0, 0.0),
    };
    // Staggering carries the arrival motion, so the slide gate is
    // forced off while it runs — otherwise a word would rise twice.
    let (stagger, stagger_dir) = stagger_for(look);
    let slide = if stagger > 0.0 { 0.0 } else { slide };
    let highlight = match look.highlight {
        WordHighlight::Off | WordHighlight::Unknown(_) => 0.0,
        WordHighlight::Travel => 1.0,
        WordHighlight::Fill => 2.0,
    };
    // Reversed: words arrive last-first, the backspace gate, instead
    // of in reading order; off is the reveal as before.
    let reverse = if look.reveal_reverse { 1.0 } else { 0.0 };
    // Wiped: the picture is uncovered edge to edge instead of word by
    // word; 0 is the word gate, 1-4 the wipe directions.
    let wipe = match look.wipe {
        WipeDirection::Off | WipeDirection::Unknown(_) => 0.0,
        WipeDirection::Right => 1.0,
        WipeDirection::Left => 2.0,
        WipeDirection::Up => 3.0,
        WipeDirection::Down => 4.0,
    };
    // Grouped: how many words arrive together; 0 or 1 is one at a
    // time, as before.
    let word_group = look.word_group as f64;
    // Alternating slide: arriving words slide from alternating sides
    // instead of all from below; off is the slide as before.
    let slide_alt = if look.slide_alternate { 1.0 } else { 0.0 };
    // Wave: how far each word bobs, as a share of the frame height;
    // 0 is still.
    let wave = look.wave.clamp(0.0, 1.0);
    let constant = |value: f64| Param {
        value: Some(value),
        keys: Vec::new(),
    };
    vec![
        (
            "progress".to_owned(),
            Param {
                value: None,
                keys: progress,
            },
        ),
        ("word_step".to_owned(), constant(1.0 / words)),
        ("highlight".to_owned(), constant(highlight)),
        ("soften".to_owned(), constant(soften)),
        ("slide".to_owned(), constant(slide)),
        ("flash".to_owned(), constant(flash)),
        ("reverse".to_owned(), constant(reverse)),
        ("wipe".to_owned(), constant(wipe)),
        ("word_group".to_owned(), constant(word_group)),
        ("slide_alt".to_owned(), constant(slide_alt)),
        ("wave".to_owned(), constant(wave)),
        ("stagger".to_owned(), constant(stagger)),
        ("stagger_dir".to_owned(), constant(stagger_dir)),
    ]
}

/// The caption-reveal effect on a caption of `len`, with `id`, saying
/// `title` in `look`.
fn reveal_effect(
    id: EffectId,
    len: TickLen,
    title: &crate::model::Title,
    look: &CaptionLook,
) -> Effect {
    let mut effect = Effect::new(id, CAPTION_REVEAL);
    for (key, param) in reveal_params(len, title, look) {
        effect.params.insert(key, param);
    }
    effect
}

impl Ed<'_> {
    /// A file into the bin, or the one already there at its path.
    pub(crate) fn add_media(&mut self, media: &Media) -> Result<MediaId, CommandError> {
        if !media.path.is_empty()
            && let Some((id, _)) = self.d.media.iter().find(|(_, m)| m.path == media.path)
        {
            return Ok(id);
        }
        let id: MediaId = self.mint()?;
        self.d.media.insert(id, media.clone())?;
        Ok(id)
    }

    /// `removeMedia`.
    pub(crate) fn remove_media(&mut self, media: MediaId) -> Result<(), CommandError> {
        if !self.d.media.contains(media) {
            return Ok(());
        }
        let users: Vec<ItemId> = self.d.items.index().using_media(media).collect();
        let sequences = self.sequences_of(&users);
        for id in users {
            let Some(item) = self.d.items.get(id).cloned() else {
                continue;
            };
            if matches!(&item.content, Content::Media(cut) if cut.media == media) {
                self.take_out(id)?;
                continue;
            }
            self.update(id, |item| {
                if let Content::Media(cut) = &mut item.content
                    && cut.enhanced.as_ref().is_some_and(|e| e.copy == media)
                {
                    cut.enhanced = None;
                }
                if item.picture.background.as_ref().and_then(Background::media) == Some(media) {
                    item.picture.background = None;
                }
            })?;
        }
        let behind: Vec<SequenceId> = self
            .d
            .sequences
            .iter()
            .filter(|(_, s)| s.background.media() == Some(media))
            .map(|(id, _)| id)
            .collect();
        for id in behind {
            self.d
                .sequences
                .update(id, |s| s.background = Background::None)?;
        }
        if matches!(self.d.cover, Some(Cover::Picture { media: cover }) if cover == media) {
            self.d.cover = None;
        }
        self.d.media.remove(media)?;
        for sequence in sequences {
            self.sweep_transitions(sequence)?;
        }
        Ok(())
    }

    /// `fillSlot`.
    pub(crate) fn fill_slot(&mut self, media: MediaId, file: &Media) -> Result<(), CommandError> {
        let Some(slot) = self.d.media.get(media).cloned() else {
            return Err(CommandError::Gone {
                what: "file",
                id: media.any(),
            });
        };
        if !slot.placeholder {
            return refuse("Only a template's slot can be filled.");
        }
        let mut new = file.clone();
        new.placeholder = false;
        self.d.media.replace(media, new)?;
        let users: Vec<ItemId> = self.d.items.index().using_media(media).collect();
        for id in users {
            let name = file.name.clone();
            self.update(id, |item| {
                let offset = item.offset;
                if let Content::Media(cut) = &mut item.content
                    && cut.media == media
                {
                    if let Some(time) = with_in_point(&cut.time, offset, Tick::ZERO) {
                        cut.time = time;
                    }
                    cut.stream = None;
                    cut.enhanced = None;
                    item.name = name;
                }
            })?;
        }
        Ok(())
    }

    /// `placeCaptions`.
    pub(crate) fn place_captions(
        &mut self,
        cues: &[Cue],
        look: &CaptionLook,
        lane: Option<LaneId>,
    ) -> Result<(), CommandError> {
        let (lane, look) = match lane {
            Some(lane) => {
                let held = self
                    .d
                    .lanes
                    .get(lane)
                    .ok_or(CommandError::Gone {
                        what: "lane",
                        id: lane.any(),
                    })?
                    .captions
                    .clone();
                match held {
                    Some(look) => (lane, look),
                    None => {
                        let look = tidy_look(look);
                        let set = look.clone();
                        self.d.lanes.update(lane, |l| l.captions = Some(set))?;
                        (lane, look)
                    }
                }
            }
            None => {
                let sequence = self.showing()?;
                let lane = self.new_lane(sequence, Stack::Top)?;
                let look = tidy_look(look);
                let set = look.clone();
                self.d.lanes.update(lane, |l| l.captions = Some(set))?;
                (lane, look)
            }
        };
        let mut cues: Vec<&Cue> = cues.iter().filter(|c| !c.words.trim().is_empty()).collect();
        cues.sort_by_key(|c| c.start);
        for (n, cue) in cues.iter().enumerate() {
            let start = cue.start.max(Tick::ZERO);
            let mut end = start + cue.len;
            if let Some(next) = cues.get(n + 1)
                && next.start > start
            {
                end = end.min(next.start);
            }
            let Some(len) = (end - start).to_len() else {
                continue;
            };
            let start = if is_free(self.d, lane, start, len, &[]) {
                start
            } else {
                nearest_gap(self.d, lane, start, len, &[])
            };
            let title = look.title_for(cue.words.clone(), Vec::new(), timed_words(cue));
            let mut item = Item::new(lane, start, len, Content::Title(title.clone()));
            item.name = first_line(&cue.words);
            item.picture.offset_y.value = look.offset_y;
            item.picture.motion = look.motion.clone();
            // As in set_caption_look: a staggering caption's entrance
            // is per-word in the reveal shader, so the whole-clip Pose
            // entrance is dropped at the item.
            if stagger_for(&look).0 > 0.0 {
                item.picture.motion.enter = None;
            }
            if look.reveal {
                item.effects.push(Entry::Known(reveal_effect(
                    self.mint()?,
                    len,
                    &title,
                    &look,
                )));
            }
            self.insert_item(item)?;
        }
        self.out.created = Some(lane.any());
        Ok(())
    }

    /// `setCaptionLook`.
    pub(crate) fn set_caption_look(
        &mut self,
        lane: LaneId,
        look: Option<&CaptionLook>,
    ) -> Result<(), CommandError> {
        if !self.d.lanes.contains(lane) {
            return Ok(());
        }
        let look = look.map(tidy_look);
        self.d
            .lanes
            .update(lane, |l| l.captions.clone_from(&look))?;
        let Some(look) = look else {
            return Ok(());
        };
        let on: Vec<ItemId> = self
            .d
            .items
            .index()
            .on_lane(lane)
            .map(|(id, _, _)| id)
            .collect();
        // The captions that need a reveal effect they do not have yet:
        // minted here, since the restyle below cannot mint inside its
        // edit. One per caption, keyed on its own kept word timings
        // where it has them.
        let mut fresh: Vec<(ItemId, Effect)> = Vec::new();
        if look.reveal {
            for id in &on {
                let Some(item) = self.d.items.get(*id) else {
                    continue;
                };
                // Copied out before minting below, which borrows `self`.
                let (is_title, has, len, title) = (
                    matches!(item.content, Content::Title(_)),
                    item.effects
                        .iter()
                        .filter_map(Entry::known)
                        .any(|effect| effect.package == CAPTION_REVEAL),
                    item.len,
                    match &item.content {
                        Content::Title(title) => Some(title.clone()),
                        _ => None,
                    },
                );
                if is_title
                    && !has
                    && let Some(title) = title
                {
                    fresh.push((*id, reveal_effect(self.mint()?, len, &title, &look)));
                }
            }
        }
        for id in on {
            self.update(id, |item| {
                if let Content::Title(title) = &item.content {
                    let restyled = look.title_for(
                        title.content.clone(),
                        title.runs.clone(),
                        title.word_timings.clone(),
                    );
                    item.content = Content::Title(restyled);
                    item.picture.offset_y.value = look.offset_y;
                    item.picture.motion = look.motion.clone();
                    // A staggering caption's entrance is per-word in the
                    // reveal shader; the whole-clip Pose entrance would
                    // move the line as one block on top of it, so it is
                    // dropped at the item — the lane look still holds
                    // the entrance, so the pickers and the
                    // library-current match keep showing the pick.
                    if stagger_for(&look).0 > 0.0 {
                        item.picture.motion.enter = None;
                    }
                    if look.reveal {
                        // One already there keeps its place in the chain
                        // and is re-keyed on the caption's kept word
                        // timings, evenly only where it keeps none.
                        if let Some(effect) = item
                            .effects
                            .iter_mut()
                            .filter_map(Entry::known_mut)
                            .find(|effect| effect.package == CAPTION_REVEAL)
                        {
                            let Content::Title(title) = &item.content else {
                                return;
                            };
                            for (key, param) in reveal_params(item.len, title, &look) {
                                effect.params.insert(key, param);
                            }
                        }
                    } else {
                        // A look without reveal takes the effect off.
                        item.effects.retain(|entry| {
                            entry
                                .known()
                                .is_none_or(|effect| effect.package != CAPTION_REVEAL)
                        });
                    }
                }
            })?;
        }
        for (id, effect) in fresh {
            self.update(id, |item| item.effects.push(Entry::Known(effect)))?;
        }
        Ok(())
    }

    /// `removeTrack`.
    pub(crate) fn remove_lane(&mut self, lane: LaneId) -> Result<(), CommandError> {
        let sequence = self.sequence_of(lane)?;
        if lanes(self.d, sequence).len() <= 1 {
            return refuse("A timeline keeps at least one lane.");
        }
        let on: Vec<ItemId> = self
            .d
            .items
            .index()
            .on_lane(lane)
            .map(|(id, _, _)| id)
            .collect();
        for id in on {
            self.take_out(id)?;
        }
        self.d.lanes.remove(lane)?;
        self.sweep_transitions(sequence)
    }

    /// `setTrackFlag`.
    pub(crate) fn set_lane_flag(
        &mut self,
        lane: LaneId,
        flag: LaneFlag,
        value: bool,
    ) -> Result<(), CommandError> {
        if !self.d.lanes.contains(lane) {
            return Ok(());
        }
        self.d.lanes.update(lane, |l| match flag {
            LaneFlag::Visible => l.visible = value,
            LaneFlag::Muted => l.muted = value,
        })?;
        Ok(())
    }

    /// `addTimeline`.
    pub(crate) fn add_timeline(&mut self) -> Result<(), CommandError> {
        let highest = self
            .d
            .sequences
            .iter()
            .filter_map(|(_, s)| s.name.strip_prefix("Timeline ")?.trim().parse::<u64>().ok())
            .max()
            .unwrap_or(0);
        let frame = self
            .d
            .view
            .showing
            .and_then(|s| self.d.sequences.get(s))
            .map_or_else(Frame::hd, |s| s.frame.clone());
        let id: SequenceId = self.mint()?;
        let name = format!("Timeline {}", highest.saturating_add(1));
        self.d.sequences.insert(id, Sequence::new(name, frame))?;
        for _ in 0..4 {
            self.new_lane(id, Stack::Top)?;
        }
        self.d.view.showing = Some(id);
        self.d.view.tabs.push(id);
        self.out.created = Some(id.any());
        Ok(())
    }

    /// `removeTimeline`.
    pub(crate) fn remove_timeline(&mut self, sequence: SequenceId) -> Result<(), CommandError> {
        if !self.d.sequences.contains(sequence) {
            return Ok(());
        }
        if self.d.sequences.len() <= 1 {
            return refuse("A project keeps at least one timeline.");
        }
        if self.d.items.index().nesting(sequence).next().is_some() {
            return refuse("That timeline is placed inside another; take it out of there first.");
        }
        for lane in lanes(self.d, sequence) {
            let on: Vec<ItemId> = self
                .d
                .items
                .index()
                .on_lane(lane)
                .map(|(id, _, _)| id)
                .collect();
            for id in on {
                self.d.items.remove(id)?;
            }
            self.d.lanes.remove(lane)?;
        }
        self.d.sequences.remove(sequence)?;
        let tabs = &mut self.d.view.tabs;
        let place = tabs.iter().position(|t| *t == sequence);
        tabs.retain(|t| *t != sequence);
        if self.d.view.showing == Some(sequence) {
            let tabs = &self.d.view.tabs;
            let next = place
                .and_then(|at| {
                    tabs.get(at)
                        .or_else(|| at.checked_sub(1).and_then(|b| tabs.get(b)))
                })
                .or(tabs.first())
                .copied()
                .or_else(|| self.d.sequences.ids().next());
            self.d.view.showing = next;
        }
        Ok(())
    }

    /// `selectTimeline`.
    pub(crate) fn select_timeline(&mut self, sequence: SequenceId) -> Result<(), CommandError> {
        if !self.d.sequences.contains(sequence) {
            return Ok(());
        }
        self.d.view.showing = Some(sequence);
        if !self.d.view.tabs.contains(&sequence) {
            self.d.view.tabs.push(sequence);
        }
        Ok(())
    }

    /// `moveTimeline`.
    pub(crate) fn move_timeline(
        &mut self,
        sequence: SequenceId,
        index: usize,
    ) -> Result<(), CommandError> {
        let tabs = &mut self.d.view.tabs;
        let Some(at) = tabs.iter().position(|t| *t == sequence) else {
            return Ok(());
        };
        tabs.remove(at);
        let index = index.min(tabs.len());
        tabs.insert(index, sequence);
        Ok(())
    }
}
