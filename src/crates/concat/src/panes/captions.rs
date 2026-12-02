// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The captions sheet: the tray's Captions tool, as a form and then as a
//! progress report.
//!
//! One switch says what it captions: "Use Sample Voice", on, takes
//! the words from a clip with sound, chosen in the sheet from the clips on
//! the timeline that have any; off, from a script typed in it. It opens on
//! when a clip with sound is selected, or when a clip's menu opened it on
//! that clip, and off otherwise. Either lands as one batch of title clips,
//! one undo step.
//! The transcriber runs on a worker and reports as
//! [`CaptionsMsg::Progress`], ending as [`CaptionsMsg::Finished`].
//!
//! The sheet also reads a SubRip file in as captions, with the same look,
//! and writes the timeline's captions out as one.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use concat_core::Halt;
use concat_core::motion::{Cycle as CycleKind, Move as MoveKind};
use concat_doc::commands::{ClipMove, Command, Cue, Edge, WordTiming};
use concat_doc::model::{
    CaptionLook, Content, ItemId, LaneId, Loop, Model, Motion, Move, Title, WipeDirection, WordFx,
    WordHighlight,
};
use concat_host::captions::{CAPTION_OFFSETS, CAPTION_SIZES, place_captions, split_cue};

use crate::doc_view::{self, Kind};
use crate::srt;
use concat_speech::JobStage;
use concat_speech::transcribe::Segment;

use crate::host::{on_ui_in_project, spawn_long_in_project};
use crate::i18n::{t, tf};
use crate::panes::Msg;
use crate::panes::pace::{Pace, Stage, Timings};
use crate::panes::settings::{SettingsMsg, installed};
use crate::studio::Studio;
use crate::ui::CaptionsSheetData;

/// A rough speaking rate, for a script's timing and the speech sheet's
/// estimate.
pub const CHARS_PER_SECOND: f32 = 14.0;

/// Everything that can happen to the captions sheet.
#[derive(Clone, Debug)]
pub enum CaptionsMsg {
    /// The tray's Captions tool: the selected clip's voice when it has
    /// sound, the script otherwise.
    Open,
    /// A clip's menu: the sheet on that clip's voice.
    OpenOnClip(String),
    Close,
    /// The library's Captions page came into view, or left it: a desk's
    /// home for what the phone's sheet shows.
    Shown(bool),
    /// The "Use Sample Voice" switch.
    VoiceToggled(bool),
    /// Row in the list of clips with sound.
    SourceChanged(i32),
    TextEdited(String),
    ModelChanged(i32),
    /// Row in the language list: 0 is "Auto-detect", then
    /// [`concat_speech::transcribe::LANGUAGES`] in its order.
    LanguageChanged(i32),
    PlacementChanged(i32),
    SizeChanged(i32),
    /// Run the pass the sheet describes.
    Begin,
    Cancel,
    /// The transcriber's worker reporting the stage it is in.
    Progress(JobStage),
    /// The transcriber's worker is done: what was said, or why not.
    Finished(Result<Vec<Segment>, Halt>),
    /// The Tiny model's download reporting where it is, in megabytes:
    /// the total when the server said how big the file is.
    DownloadProgress {
        fetched: f32,
        total: Option<f32>,
    },
    /// The Tiny model's download is done: the model on disk, or why not.
    /// On disk, the run it was fetched for starts.
    DownloadFinished {
        id: String,
        result: Result<(), Halt>,
    },
    /// Asks for a SubRip file to read in.
    ImportSrt,
    /// The SubRip file chosen: its cues as captions.
    ImportSrtFrom(PathBuf),
    /// Asks where to write the captions as SubRip.
    ExportSrt,
    /// Where they go.
    ExportSrtTo(PathBuf),
    /// The Captions page's list: select the row's caption.
    ListSelected(String),
    /// Play from the row's caption's start.
    ListPlayed(String),
    /// Delete the row's caption.
    ListDeleted(String),
    /// The row's words, edited in place.
    ListTextEdited(String, String),
    /// The row's span, edited in place, in seconds.
    ListTimingEdited(String, f32, f32),
    /// Add a caption after the last one, in the next 3-second slot.
    ListAdded(String),
    /// Merge the row's caption with the next one.
    ListMerged(String),
}

/// The clip a transcription is running over, as the finished segments
/// need it: where it starts on the timeline and how fast it plays.
#[derive(Clone, Debug)]
struct Subject {
    start: f64,
    speed: f64,
    /// The look chosen when the run began.
    look: (f64, f64),
    /// The transcriber model, and the thirty-second windows whisper reads
    /// the sound in: what the run's timing is kept by.
    model: String,
    windows: f32,
}

/// Seconds whisper takes over one thirty-second window, per megabyte of
/// model, before a run on the model has been timed: about a second for
/// base and ten for medium on eight cores of a recent CPU.
const WINDOW_SECONDS_PER_MB: f32 = 1.0 / 160.0;

/// The model Generate fetches when none is installed: Tiny, multilingual,
/// so the language the sheet picked still applies — and the smallest file
/// whisper offers, so the wait is the shortest. Its file is `ggml-tiny.bin`.
const DOWNLOAD_MODEL_ID: &str = "tiny";

/// The captions sheet's state.
#[derive(Default)]
pub struct CaptionsPane {
    /// The sheet is up: a phone's, or a window too narrow for the library.
    pub open: bool,
    /// The library's Captions page is up, on a desk.
    pub shown: bool,
    /// "Use Sample Voice": the words come from [`Self::clip`]'s sound
    /// when on, from [`Self::text`] when off.
    pub from_voice: bool,
    /// The clip whose voice is transcribed: one with sound, chosen from the
    /// timeline's. Kept while the switch is off, so turning it back on
    /// returns to the same clip. The panel floats over a live editor, so
    /// a clip with sound selected since is the one shown and run instead;
    /// see [`Self::subject_clip`].
    pub clip: Option<String>,
    /// The sole selection when [`Self::clip`] was chosen - opened on, or
    /// picked from the list - so a later selection can be told from it.
    chosen_with: Option<String>,
    /// The script's words.
    pub text: String,
    /// Row in the installed transcriber list.
    pub model: usize,
    /// The language the voice speaks, by whisper's code; `None` is
    /// whisper's to hear. Remembered across runs as
    /// `Preferences::caption_language`, so a person who captions in
    /// Indonesian says so once. An English-only model ignores it.
    pub language: Option<String>,
    /// 0 bottom, 1 centre, 2 top.
    pub placement: usize,
    /// 0 small, 1 medium, 2 large.
    pub size: usize,
    pub running: bool,
    /// A transcriber model is downloading for this sheet: the run under
    /// way is the download, and the transcription starts when it lands.
    downloading: bool,
    /// How far the running transcription looks.
    pub pace: Pace,
    /// Why the last run failed, when it did.
    pub message: String,
    /// The clip under the running transcription.
    subject: Option<Subject>,
    /// How long each model took this session, for the next run's bar.
    timings: Timings,
    /// What the style picker's search holds.
    pub style_query: String,
}

/// The lanes keeping a caption look, bottom first.
pub(crate) fn caption_lanes(doc: &Model) -> Vec<LaneId> {
    doc_view::lanes(doc)
        .into_iter()
        .filter(|lane| doc_view::lane(doc, *lane).is_some_and(|lane| lane.captions.is_some()))
        .collect()
}

/// Whether `id` names a caption: a title on a lane that keeps a caption look.
pub(crate) fn is_caption(doc: &Model, id: &str) -> bool {
    let Some(clip) = doc_view::item_by(doc, id) else {
        return false;
    };
    doc_view::kind(doc, clip) == Kind::Text
        && doc_view::lane(doc, clip.lane).is_some_and(|lane| lane.captions.is_some())
}

/// The first caption on `lane`, in time order, as the panels hold its id.
pub(crate) fn first_caption_on(doc: &Model, lane: LaneId) -> Option<String> {
    doc_view::on_lane(doc, lane)
        .find(|(_, clip)| doc_view::kind(doc, clip) == Kind::Text)
        .map(|(id, _)| id.to_string())
}

/// The caption under the playhead on each caption lane, bottom first:
/// the caption whose span covers the playhead, with the boundary hold —
/// at the exact instant one caption ends and the next begins on a lane,
/// the outgoing caption is still the one under the playhead, the way
/// CapCut holds its final frame there instead of switching to the
/// incoming caption's first frame. A gap after a caption ends holds
/// nothing, and a caption on another lane starting at the instant does
/// not hold this lane's. Preview only: export timing is untouched.
pub(crate) fn captions_at(doc: &Model, playhead: concat_doc::Tick) -> Vec<String> {
    let mut out = Vec::new();
    for lane in caption_lanes(doc) {
        let mut held: Option<String> = None;
        let mut ending_here: Option<String> = None;
        for (id, clip) in doc_view::on_lane(doc, lane) {
            if doc_view::kind(doc, clip) != Kind::Text {
                continue;
            }
            if clip.start <= playhead && playhead < doc_view::end(clip) {
                // The covering caption — unless it starts exactly at the
                // playhead and the caption before it ended there, in
                // which case the outgoing one is held, not this one.
                if clip.start == playhead {
                    if let Some(outgoing) = ending_here.take() {
                        held = Some(outgoing);
                        break;
                    }
                }
                held = Some(id.to_string());
                break;
            }
            if doc_view::end(clip) == playhead {
                ending_here = Some(id.to_string());
            }
            if clip.start > playhead {
                break;
            }
        }
        if let Some(id) = held {
            out.push(id);
        }
    }
    out
}

/// The caption under the playhead, for the list's teal row: the topmost
/// lane's, the one the frame shows on top where lanes overlap.
pub(crate) fn playhead_caption(doc: &Model, playhead: concat_doc::Tick) -> Option<String> {
    captions_at(doc, playhead).into_iter().last()
}

/// The Captions page's list: every caption on the lanes, in time order,
/// with its words and its span in seconds.
pub(crate) fn caption_entries(doc: &Model) -> Vec<crate::ui::CaptionEntryData> {
    let mut entries: Vec<crate::ui::CaptionEntryData> = Vec::new();
    for lane in caption_lanes(doc) {
        for (id, clip) in doc_view::on_lane(doc, lane) {
            if doc_view::kind(doc, clip) != Kind::Text {
                continue;
            }
            let Some(title) = doc_view::title(clip) else {
                continue;
            };
            let start = doc_view::start_s(clip);
            let len = concat_doc::TickDur::from(clip.len).display_seconds();
            entries.push(crate::ui::CaptionEntryData {
                id: id.to_string().into(),
                text: title.content.clone().into(),
                start: start as f32,
                end: (start + len) as f32,
            });
        }
    }
    entries.sort_by(|a, b| {
        a.start
            .partial_cmp(&b.start)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    entries
}

/// Whether a new sole selection asks for the Captions page's Animations
/// tab: true when the selection is a caption the panel has not already
/// been opened on, and false when it is not a caption or is the one
/// already opened on.
pub(crate) fn caption_jump(doc: &Model, sole: Option<&str>, last: Option<&str>) -> bool {
    let Some(id) = sole else {
        return false;
    };
    is_caption(doc, id) && last != Some(id)
}

impl CaptionsPane {
    /// Applies one message. The studio is the rest of the window; while
    /// this runs the studio's copy of the pane is a blank it must not read.
    pub fn update(&mut self, msg: CaptionsMsg, studio: &mut Studio) {
        match msg {
            // A run in progress is shown as it is, however the panel is
            // asked for again: closing it never stopped the run.
            CaptionsMsg::Open | CaptionsMsg::OpenOnClip(_) if self.running => {
                self.open = true;
                self.show_in_library(studio);
            }
            CaptionsMsg::Open => {
                let selected = studio.sole_selection();
                self.open_on(studio, selected, false);
                self.show_in_library(studio);
            }
            CaptionsMsg::OpenOnClip(id) => {
                self.open_on(studio, Some(id), true);
                self.show_in_library(studio);
            }
            CaptionsMsg::Close => self.open = false,
            CaptionsMsg::Shown(shown) => {
                // First shown with nothing asked for yet: the panel as the
                // tray's button would set it up, without the sheet.
                if shown
                    && !self.shown
                    && !self.open
                    && !self.running
                    && self.clip.is_none()
                    && self.text.is_empty()
                {
                    let selected = studio.sole_selection();
                    self.open_on(studio, selected, false);
                    self.open = false;
                }
                self.shown = shown;
            }
            CaptionsMsg::VoiceToggled(on) => {
                self.from_voice = on;
                self.message.clear();
                let sources = sources(studio);
                if on
                    && !self
                        .clip
                        .as_ref()
                        .is_some_and(|id| sources.iter().any(|s| &s.id == id))
                {
                    self.clip = sources.first().map(|source| source.id.clone());
                    self.chosen_with = studio.sole_selection();
                }
            }
            CaptionsMsg::SourceChanged(index) => {
                if let Some(source) = usize::try_from(index)
                    .ok()
                    .and_then(|index| sources(studio).into_iter().nth(index))
                {
                    self.clip = Some(source.id);
                    self.chosen_with = studio.sole_selection();
                    self.message.clear();
                }
            }
            CaptionsMsg::TextEdited(text) => self.text = text,
            CaptionsMsg::ModelChanged(index) => self.model = index.max(0) as usize,
            CaptionsMsg::LanguageChanged(index) => {
                self.language = language_at(index);
                studio.prefs.caption_language = self.language.clone();
                studio.prefs.save(&studio.host.dirs);
            }
            CaptionsMsg::PlacementChanged(index) => {
                self.placement = (index.max(0) as usize).min(2);
            }
            CaptionsMsg::SizeChanged(index) => self.size = (index.max(0) as usize).min(2),
            CaptionsMsg::Begin => {
                if self.from_voice {
                    self.run_sound(studio);
                } else {
                    self.run_script(studio);
                }
            }
            CaptionsMsg::Cancel => {
                studio.host.transcriber.cancel();
                if self.downloading {
                    studio.host.transcriber.cancel_download();
                    self.downloading = false;
                }
                self.running = false;
                self.open = false;
            }
            CaptionsMsg::Progress(stage) => self.pace.report(stage),
            CaptionsMsg::Finished(result) => {
                self.running = false;
                let subject = self.subject.take();
                if let (Ok(_), Some(subject)) = (&result, &subject) {
                    self.timings
                        .keep(&subject.model, self.pace.learned(subject.windows));
                }
                match result {
                    Ok(segments) => {
                        let Some(subject) = subject else {
                            return;
                        };
                        let look = subject.look;
                        let (base, font, motion, reveal, highlight, word_fx) = caption_base(studio);
                        let cues: Vec<Cue> = segments
                            .into_iter()
                            .filter(|segment| !segment.text.trim().is_empty())
                            .map(|segment| Cue {
                                start: doc_view::tick(
                                    subject.start + segment.start / subject.speed,
                                ),
                                len: doc_view::len(
                                    ((segment.end - segment.start) / subject.speed).max(0.2),
                                ),
                                words: segment.text.trim().to_owned(),
                                word_timings: segment
                                    .words
                                    .into_iter()
                                    .map(|word| WordTiming {
                                        text: word.text,
                                        start: word.start / subject.speed,
                                        end: word.end / subject.speed,
                                    })
                                    .collect(),
                            })
                            .collect();
                        // Generated captions run two to four words a
                        // line: a long stretch is cut into balanced
                        // lines before it is placed.
                        let cues: Vec<Cue> = cues.into_iter().flat_map(split_cue).collect();
                        let count = cues.len();
                        let commands: Vec<Command> = place_captions(
                            cues,
                            look,
                            base.as_ref(),
                            motion,
                            reveal,
                            highlight,
                            word_fx,
                        )
                        .into_iter()
                        .collect();
                        self.open = false;
                        if count == 0 {
                            log::info!("captions: placed none · nothing was said in the clip");
                            studio.notify(&t("captions.nothingSaidClip"), true);
                        } else {
                            log::info!(
                                "captions: placed {count} captions from {:.2} s",
                                subject.start
                            );
                            place_and_reveal(studio, font, commands);
                            studio.notify(&tf("captions.addedCaptions", &[&count]), false);
                        }
                    }
                    // Asked for: the sheet is already on its way down.
                    Err(Halt::Cancelled) => self.open = false,
                    // Closed while it ran: the panel is not there to say
                    // it, so the notice does, and the panel too next time.
                    // Failures in the model, whisper or its worker
                    // (G2/G9/G10) name the log as well: the panel text
                    // alone cannot say which DLL or line, the log can.
                    Err(Halt::Failed(error)) => {
                        let error = with_log_path(studio, error);
                        if !self.open {
                            studio.notify(&error, true);
                        }
                        self.message = error;
                    }
                }
            }
            CaptionsMsg::DownloadProgress { fetched, total } => {
                // The bar as the download says it: what has arrived of
                // what is coming, held where it is when the server kept
                // the size to itself.
                if let Some(total) = total.filter(|total| *total > 0.0) {
                    let done = (fetched / total).clamp(0.0, 1.0);
                    self.pace.floor = done;
                    self.pace.ceiling = done;
                }
                self.pace.step = 0.0;
                self.pace.left = -1.0;
            }
            CaptionsMsg::DownloadFinished { id, result } => {
                self.downloading = false;
                match result {
                    Ok(()) => {
                        log::info!("captions: downloaded the {id} model; transcribing");
                        // The run starts from the guards, so a clip taken
                        // off the timeline while its model downloaded is
                        // told so rather than captioned where it was.
                        // `running` is off until the transcription sets
                        // it, so a guard stopping it leaves no bar behind.
                        self.running = false;
                        self.run_sound(studio);
                    }
                    // Asked for: the person stopped it, and knows.
                    Err(Halt::Cancelled) => {
                        self.running = false;
                    }
                    // The download's own words, not a generic error: the
                    // host says which addresses it tried and why they
                    // failed. Closed while it ran, the notice says it.
                    Err(Halt::Failed(error)) => {
                        self.running = false;
                        if !self.open {
                            studio.notify(&error, true);
                        }
                        self.message = error;
                    }
                }
            }
            // Asked with the studio unborrowed, on a turn of its own; see
            // `host::after_dialog`.
            CaptionsMsg::ImportSrt => crate::host::pick_files_then(
                t("captions.importSrt"),
                Some((t("captions.subRipSubtitles"), &["srt"])),
                |studio, _, _, paths| {
                    if let Some(path) = paths.into_iter().next() {
                        studio.handle(Msg::Captions(CaptionsMsg::ImportSrtFrom(path)));
                    }
                },
            ),
            CaptionsMsg::ImportSrtFrom(path) => self.import_srt(studio, &path),
            CaptionsMsg::ExportSrt => self.ask_export_srt(studio),
            CaptionsMsg::ExportSrtTo(path) => self.export_srt(studio, &path),
            // The Captions page's list. Every row action first selects
            // the row's caption, so the right rail follows it and the
            // single-clip operations below have their target.
            CaptionsMsg::ListSelected(id) => self.list_play(studio, &id),
            CaptionsMsg::ListPlayed(id) => self.list_play(studio, &id),
            CaptionsMsg::ListDeleted(id) => {
                if !is_caption(studio.doc(), &id) {
                    return;
                }
                studio.selection = vec![id];
                studio.delete_selected();
            }
            CaptionsMsg::ListTextEdited(id, text) => {
                if !is_caption(studio.doc(), &id) {
                    return;
                }
                studio.selection = vec![id];
                studio.clip_set_words(&text, -1);
                studio.clip_commit();
            }
            CaptionsMsg::ListTimingEdited(id, start, end) => {
                self.list_retime(studio, &id, f64::from(start), f64::from(end));
            }
            CaptionsMsg::ListAdded(text) => self.list_add(studio, text),
            CaptionsMsg::ListMerged(id) => self.list_merge(studio, &id),
        }
    }

    /// A list row's click, and its play button: the row's caption is
    /// selected, the playhead goes to the caption's exact start — never
    /// CapCut's unexplained offset — and playback starts when it was
    /// paused, so selection, seek and canvas display happen in one click.
    fn list_play(&mut self, studio: &mut Studio, id: &str) {
        if !is_caption(studio.doc(), id) {
            return;
        }
        let Some(start) = doc_view::item_by(studio.doc(), id).map(doc_view::start_s) else {
            return;
        };
        studio.selection = vec![id.to_owned()];
        studio.seek(start as f32);
        if !studio.playing {
            studio.play_toggle();
        }
    }

    /// Retime a caption from the list's fields, in seconds: a move for
    /// the start, a tail trim for the end, one batch where both change.
    /// A span never under 0.2 s, never before zero — the fields clamp
    /// the same way, so what is typed is what lands. The trim's delta
    /// is measured after the move, so a start that moved with the end
    /// does not trim twice.
    fn list_retime(&mut self, studio: &mut Studio, id: &str, start: f64, end: f64) {
        if !is_caption(studio.doc(), id) {
            return;
        }
        let Some(item) = doc_view::parse::<ItemId>(id) else {
            return;
        };
        let Some(clip) = doc_view::item_by(studio.doc(), id) else {
            return;
        };
        let old_start = doc_view::start_s(clip);
        let old_end = old_start + concat_doc::TickDur::from(clip.len).display_seconds();
        let start = start.max(0.0);
        let end = end.max(start + 0.2);
        let moved = start - old_start;
        let mut commands = Vec::new();
        if moved.abs() > 1e-6 {
            commands.push(Command::MoveClips {
                moves: vec![ClipMove {
                    item,
                    start: doc_view::tick(start),
                    lane: None,
                }],
            });
        }
        let delta = (end - old_end) - moved;
        if delta.abs() > 1e-6 {
            commands.push(Command::TrimClip {
                item,
                edge: Edge::Tail,
                delta: doc_view::dur(delta),
                ripple: false,
            });
        }
        if commands.is_empty() {
            return;
        }
        studio.apply(Command::Batch { commands });
    }

    /// Add a caption after the last one, in the next 3-second slot, in
    /// the look the lane already has (or the sheet's, where there is no
    /// lane yet). A typed caption has no speech to time its words by,
    /// so its word timings are empty and the reveal spreads them
    /// evenly. The new caption is selected, so the right rail shows it.
    fn list_add(&mut self, studio: &mut Studio, text: String) {
        let text = text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        let lanes = caption_lanes(studio.doc());
        let (start, look) = match lanes.first() {
            Some(lane) => {
                let end = lanes
                    .iter()
                    .flat_map(|lane| {
                        doc_view::on_lane(studio.doc(), *lane)
                            .filter(|(_, clip)| doc_view::kind(studio.doc(), clip) == Kind::Text)
                            .map(|(_, clip)| {
                                doc_view::start_s(clip)
                                    + concat_doc::TickDur::from(clip.len).display_seconds()
                            })
                    })
                    .fold(0.0, f64::max);
                let look = doc_view::lane(studio.doc(), *lane)
                    .and_then(|lane| lane.captions.as_ref())
                    .map(|look| (look.offset_y, look.title.font_size))
                    .unwrap_or_else(|| self.look());
                (end, look)
            }
            None => (0.0, self.look()),
        };
        let (base, font, motion, reveal, highlight, word_fx) = caption_base(studio);
        let cue = Cue {
            start: doc_view::tick(start),
            len: doc_view::len(3.0),
            words: text,
            word_timings: Vec::new(),
        };
        let Some(command) = place_captions(
            vec![cue],
            look,
            base.as_ref(),
            motion,
            reveal,
            highlight,
            word_fx,
        ) else {
            return;
        };
        place_and_reveal(studio, font, vec![command]);
        studio.notify(&tf("captions.addedCaptions", &[&"1"]), false);
        if let Some(last) = caption_entries(studio.doc()).into_iter().last() {
            studio.selection = vec![last.id.to_string()];
        }
    }

    /// Merge a caption with the next one: the words run together with
    /// no space, the way CapCut's Merge concatenates them, over the two
    /// captions' whole span. The words go through the inspector's echo
    /// and commit, the span through one batch that removes the second
    /// first — the trim to the second's end would otherwise stop at the
    /// second's start, the clip beside it. Two undo steps, not one:
    /// there is no command that sets a title's words.
    fn list_merge(&mut self, studio: &mut Studio, id: &str) {
        if !is_caption(studio.doc(), id) {
            return;
        }
        let entries = caption_entries(studio.doc());
        let Some(at) = entries.iter().position(|entry| entry.id.as_str() == id) else {
            return;
        };
        let Some(next) = entries.get(at + 1) else {
            return;
        };
        let (first, second) = (entries[at].clone(), next.clone());
        let words = format!("{}{}", first.text, second.text);
        let Some(first_id) = doc_view::parse::<ItemId>(first.id.as_str()) else {
            return;
        };
        let Some(second_id) = doc_view::parse::<ItemId>(second.id.as_str()) else {
            return;
        };
        studio.selection = vec![first.id.to_string()];
        studio.clip_set_words(&words, -1);
        studio.clip_commit();
        studio.apply(Command::Batch {
            commands: vec![
                Command::RemoveClips {
                    items: vec![second_id],
                    ripple: false,
                },
                Command::TrimClip {
                    item: first_id,
                    edge: Edge::Tail,
                    delta: doc_view::dur(f64::from(second.end) - f64::from(first.end)),
                    ripple: false,
                },
            ],
        });
    }

    /// A SubRip file's cues as captions where the file times them, with
    /// the sheet's look: one batch, one undo step. A file that is not
    /// UTF-8 is read as best it can be.
    fn import_srt(&mut self, studio: &mut Studio, path: &Path) {
        let cues = std::fs::read(path)
            .map_err(|error| error.to_string())
            .map(|bytes| srt::parse(&String::from_utf8_lossy(&bytes)));
        let cues = match cues {
            Ok(cues) => cues,
            Err(error) => {
                log::warn!(
                    "captions: reading the subtitles in {} failed: {error}; no captions were placed",
                    crate::studio::file_name_of(&path.to_string_lossy())
                );
                self.message = tf("captions.couldNotReadSubtitles", &[&error]);
                return;
            }
        };
        let look = self.look();
        let (base, font, motion, reveal, highlight, word_fx) = caption_base(studio);
        let count = cues
            .iter()
            .filter(|cue| !cue.text.trim().is_empty())
            .count();
        let commands = srt_commands(
            cues,
            look,
            base.as_ref(),
            motion,
            reveal,
            highlight,
            word_fx,
        );
        if commands.is_empty() {
            self.message = t("captions.noSubtitlesInFile");
            return;
        }
        self.open = false;
        log::info!(
            "captions: placed {count} captions from the subtitles in {}",
            crate::studio::file_name_of(&path.to_string_lossy())
        );
        place_and_reveal(studio, font, commands);
        studio.notify(&tf("captions.addedCaptions", &[&count]), false);
    }

    /// Asks where to write the captions, offering the project's folder
    /// and its name. A phone has no such dialog: the file is written
    /// beside the project under a name nothing there has, and handed to
    /// the phone to put where its file manager shows it.
    fn ask_export_srt(&mut self, studio: &mut Studio) {
        if export_lane(studio).is_none() {
            self.message = t("captions.noCaptionsToExport");
            return;
        }
        let name = format!("{}.srt", file_stem(studio));
        // No project, no project folder: Documents, as anywhere else a
        // file is written with nothing better to offer.
        let folder = studio
            .session
            .as_ref()
            .map(|session| PathBuf::from(session.path()))
            .unwrap_or_else(|| PathBuf::from(crate::studio::home_folder("Documents")));
        let title = t("captions.exportSrt");
        let family = t("captions.subRipSubtitles");
        crate::host::after_dialog(
            move || {
                let chosen = crate::platform::save_file(
                    &title,
                    &folder,
                    &name,
                    (family.as_str(), &["srt"]),
                )?;
                Some(
                    if chosen
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("srt"))
                    {
                        chosen
                    } else {
                        chosen.with_extension("srt")
                    },
                )
            },
            |studio, _, _, path| studio.handle(Msg::Captions(CaptionsMsg::ExportSrtTo(path))),
        );
    }

    /// Writes the captions to `path` as SubRip, and says how many and
    /// where.
    fn export_srt(&mut self, studio: &mut Studio, path: &Path) {
        let Some(lane) = export_lane(studio) else {
            self.message = t("captions.noCaptionsToExport");
            return;
        };
        let cues = srt::title_cues(studio.doc(), Some(lane.lane));
        if let Err(error) = std::fs::write(path, srt::write(&cues)) {
            log::warn!(
                "captions: writing the subtitles to {} failed: {error}; nothing was exported",
                crate::studio::file_name_of(&path.to_string_lossy())
            );
            self.message = tf("captions.couldNotWriteSubtitles", &[&error]);
            return;
        }
        log::info!(
            "captions: exported {} captions to {}",
            cues.len(),
            crate::studio::file_name_of(&path.to_string_lossy())
        );
        self.open = false;
        let count = cues.len();
        // Which lane was written goes without saying when it was the
        // selected title's, or the only lane with titles; otherwise the
        // notice says it was the busiest, and how to pick another.
        let busiest = lane.busiest && srt::title_lanes(studio.doc()) > 1;
        // Each key spelled out where it is used: scripts/locales.py finds
        // the strings the source asks for by reading it.
        let place = path.display().to_string();
        let said = if busiest {
            tf("captions.exportedBusiestLane", &[&count, &place])
        } else {
            tf("captions.exportedCaptions", &[&count, &place])
        };
        studio.notify(&said, false);
    }

    /// The sheet opened afresh. `clip` is the clip it was opened on, if
    /// any: the switch starts on when that clip has sound, or when a clip's
    /// menu asked for its voice (`voice`), in which case a clip without
    /// sound falls to the first clip that has some.
    /// On a desk the panel is the library's Captions page, not a sheet:
    /// the library is put in the dock if it was taken out, and turned to
    /// that page. A phone, or a window too narrow for the library beside
    /// the work, keeps the sheet.
    fn show_in_library(&mut self, studio: &mut Studio) {
        if studio.meters.phone || studio.compact {
            return;
        }
        self.open = false;
        if !studio.dock.contains(crate::ui::PaneKind::Media) {
            crate::add_pane(studio, crate::ui::PaneKind::Media);
            studio.remember_layout_soon();
        }
        studio.captions_jump += 1;
    }

    fn open_on(&mut self, studio: &Studio, clip: Option<String>, voice: bool) {
        let installed = installed(&studio.settings.transcribers);
        let model = installed.iter().position(|model| model.active).unwrap_or(0);
        let sources = sources(studio);
        let sounding = clip.filter(|id| sources.iter().any(|source| &source.id == id));
        let from_voice = voice || sounding.is_some();
        let clip = sounding.or_else(|| {
            from_voice
                .then(|| sources.first().map(|source| source.id.clone()))
                .flatten()
        });
        *self = CaptionsPane {
            open: true,
            from_voice,
            clip,
            chosen_with: studio.sole_selection(),
            model,
            // A code the list no longer has is heard instead.
            language: studio
                .prefs
                .caption_language
                .clone()
                .filter(|code| language_row(Some(code)) > 0),
            placement: 0,
            // Large: generated captions default to the large row — the
            // heavy bold look reads at large, not medium.
            size: 2,
            timings: std::mem::take(&mut self.timings),
            shown: self.shown,
            ..CaptionsPane::default()
        };
    }

    /// The clip the panel transcribes, and the one its list shows - the
    /// same answer for both, so it never runs a clip it is not showing.
    /// The editor stays live under the panel: a clip with sound selected
    /// since the panel's clip was chosen is the one meant now, and is
    /// taken. Otherwise the chosen clip while it is still on the timeline
    /// with sound, and none - nothing to run - when it is not.
    fn subject_clip(&self, studio: &Studio, sources: &[Source]) -> Option<String> {
        follow_selection(
            studio.sole_selection(),
            self.chosen_with.as_deref(),
            self.clip.as_deref(),
            |id| sources.iter().any(|source| source.id == id),
        )
    }

    /// A caption's look, by the sheet's rows: where it sits and its size.
    fn look(&self) -> (f64, f64) {
        (
            CAPTION_OFFSETS[self.placement.min(2)],
            CAPTION_SIZES[self.size.min(2)],
        )
    }

    /// The script as titles, one after another from the playhead.
    fn run_script(&mut self, studio: &mut Studio) {
        let lines = script_captions(&self.text);
        if lines.is_empty() {
            self.message = t("captions.nothingToCaptionYet");
            return;
        }
        let look = self.look();
        let mut at = f64::from(studio.playhead);
        let (base, font, motion, reveal, highlight, word_fx) = caption_base(studio);
        let cues: Vec<Cue> = lines
            .into_iter()
            .map(|(text, seconds)| {
                let cue = Cue {
                    start: doc_view::tick(at),
                    len: doc_view::len(seconds),
                    words: text,
                    // A typed script was never heard, so it carries no
                    // timings and its reveal keys evenly.
                    word_timings: Vec::new(),
                };
                at += seconds;
                cue
            })
            .collect();
        let count = cues.len();
        let commands: Vec<Command> = place_captions(
            cues,
            look,
            base.as_ref(),
            motion,
            reveal,
            highlight,
            word_fx,
        )
        .into_iter()
        .collect();
        self.open = false;
        log::info!(
            "captions: placed {count} captions from a script, from {:.2} s",
            studio.playhead
        );
        place_and_reveal(studio, font, commands);
        studio.notify(&tf("captions.addedCaptions", &[&count]), false);
    }

    /// No transcriber model is installed: fetch Tiny on a worker — the
    /// same download Settings runs, Hugging Face first with the mirror
    /// after it — and transcribe when it lands. Its reports come back as
    /// [`CaptionsMsg::DownloadProgress`], its end as
    /// [`CaptionsMsg::DownloadFinished`]; Settings hears the end too, so
    /// its lists see the model before the run after it looks for one.
    fn download_model_then_run(&mut self, studio: &Studio) {
        // A second Generate while one is already fetching: the button is
        // gone while a run shows, but the library's page could ask again.
        if self.downloading {
            return;
        }
        let id = DOWNLOAD_MODEL_ID.to_owned();
        let dirs = studio.host.dirs.clone();
        let transcriber = Arc::clone(&studio.host.transcriber);
        self.downloading = true;
        self.running = true;
        self.pace = Pace::default();
        self.message.clear();
        let epoch = crate::host::project_epoch();
        spawn_long_in_project(
            move || {
                let report = move |progress: concat_speech::DownloadProgress| {
                    on_ui_in_project(epoch, move |studio, _, _| {
                        studio.handle(Msg::Captions(CaptionsMsg::DownloadProgress {
                            fetched: progress.received as f32 / 1_000_000.0,
                            total: (progress.total > 0)
                                .then(|| progress.total as f32 / 1_000_000.0),
                        }));
                    });
                };
                let result = transcriber.download_model(&dirs, &id, report);
                (id, result)
            },
            |studio, _, _, (id, result)| {
                studio.handle(Msg::Settings(SettingsMsg::ModelFinished {
                    id: id.clone(),
                    result: result.clone(),
                }));
                studio.handle(Msg::Captions(CaptionsMsg::DownloadFinished { id, result }));
            },
        );
    }

    /// The sheet's clip through the transcriber on a worker, reporting into
    /// the sheet as it goes.
    fn run_sound(&mut self, studio: &mut Studio) {
        // The clip the panel shows, and no other: see `subject_clip`.
        let Some(clip) = self
            .subject_clip(studio, &sources(studio))
            .and_then(|id| studio.clip(&id))
            .cloned()
        else {
            self.message = t("captions.clipNoLongerTimeline");
            return;
        };
        let Some(media) = doc_view::media_of(studio.committed(), &clip).cloned() else {
            self.message = t("captions.clipHasNoFile");
            return;
        };
        let stream = match &clip.content {
            concat_doc::model::Content::Media(cut) => cut.stream,
            _ => None,
        };
        let speed = doc_view::speed(&clip);
        let window = doc_view::covered(&clip).map_or_else(
            || doc_view::len_s(&clip) * speed.abs(),
            |(_, span)| doc_view::dur_secs(span).abs(),
        );
        // The sheet's row, or the first installed model when the row went
        // stale under it — a model removed while the sheet was open.
        // Nothing installed at all fetches Tiny first, and runs after it.
        let installed = installed(&studio.settings.transcribers);
        let Some((model, megabytes)) = installed
            .get(self.model)
            .or(installed.first())
            .map(|model| (model.id.clone(), model.megabytes))
        else {
            self.download_model_then_run(studio);
            return;
        };
        let request = concat_speech::transcribe::TranscribeRequest {
            path: media.path.clone(),
            audio_stream: stream,
            source_start: doc_view::in_point_s(&clip),
            window,
            model_id: model.clone(),
            language: (!concat_speech::transcribe::english_only(&model))
                .then(|| self.language.clone())
                .flatten(),
        };
        let dirs = studio.host.dirs.clone();
        let transcriber = Arc::clone(&studio.host.transcriber);
        // The run as the bar lays it out: the sound read in at a few
        // hundred times its length, the model loaded unless it still is,
        // and whisper a window at a time - at the pace the last run on
        // this model measured, or the estimate by its size.
        let windows = (request.window / 30.0).ceil().max(1.0) as f32;
        let learned = self.timings.get(&model);
        let loaded = studio.host.transcriber.loaded_model().as_deref() == Some(model.as_str());
        let load = if loaded {
            0.0
        } else {
            learned.load.unwrap_or(0.5 + megabytes / 400.0)
        };
        let per_window = learned
            .per_unit
            .unwrap_or(0.3 + megabytes * WINDOW_SECONDS_PER_MB);
        self.pace = Pace::new(vec![
            (Stage::Reading, 0.2 + request.window as f32 / 400.0),
            (Stage::Loading, load),
            (Stage::Working, windows * per_window),
        ]);
        self.subject = Some(Subject {
            start: doc_view::start_s(&clip),
            speed,
            look: self.look(),
            model,
            windows,
        });
        self.running = true;
        self.message.clear();
        let epoch = crate::host::project_epoch();
        spawn_long_in_project(
            move || {
                let report = move |stage: JobStage| {
                    on_ui_in_project(epoch, move |studio, _, _| {
                        studio.handle(Msg::Captions(CaptionsMsg::Progress(stage)));
                    });
                };
                // In a process of its own where the machine can start one:
                // whisper failing there costs the captions one run and never
                // the editor (#673, #736, #715). CONCAT_TRANSCRIBE_IN_PROCESS
                // keeps it here.
                if std::env::var_os("CONCAT_TRANSCRIBE_IN_PROCESS").is_none()
                    && let Ok(program) = std::env::current_exe()
                    && let Some(heard) =
                        concat_speech::apart::transcribe(&program, &dirs, &request, report)
                {
                    return heard;
                }
                transcriber.transcribe(&dirs, &request, report)
            },
            |studio, _, _, result| studio.handle(Msg::Captions(CaptionsMsg::Finished(result))),
        );
    }

    /// Whether the model the sheet has chosen hears only English.
    fn english_only(&self, studio: &Studio) -> bool {
        installed(&studio.settings.transcribers)
            .get(self.model)
            .is_some_and(|model| concat_speech::transcribe::english_only(&model.id))
    }

    /// The sheet's language list: "Auto-detect", then every language
    /// whisper knows by its own name. An English-only model hears English
    /// and nothing else, so its list is English alone, and is not a choice.
    /// Empty while the sheet is closed, which is most of the time.
    pub fn language_rows(&self, studio: &Studio) -> Vec<slint::SharedString> {
        if !self.open && !self.shown {
            return Vec::new();
        }
        if self.english_only(studio) {
            return vec![ENGLISH.into()];
        }
        std::iter::once(t("captions.autoDetect").into())
            .chain(
                concat_speech::transcribe::LANGUAGES
                    .iter()
                    .map(|(_, name)| (*name).into()),
            )
            .collect()
    }

    /// The sheet as Slint shows it.
    pub fn data(&self, studio: &Studio) -> CaptionsSheetData {
        let sources = if self.open || self.shown {
            sources(studio)
        } else {
            Vec::new()
        };
        let source = self
            .subject_clip(studio, &sources)
            .and_then(|id| sources.iter().position(|source| source.id == id))
            .map_or(-1, |index| index as i32);
        let labels: Vec<slint::SharedString> = sources
            .into_iter()
            .map(|source| source.label.into())
            .collect();
        let english_only = self.english_only(studio);
        CaptionsSheetData {
            open: self.open,
            from_voice: self.from_voice,
            sources: std::rc::Rc::new(slint::VecModel::from(labels)).into(),
            source,
            text: self.text.as_str().into(),
            model: self.model as i32,
            language: if english_only {
                0
            } else {
                language_row(self.language.as_deref()) as i32
            },
            language_fixed: english_only,
            placement: self.placement as i32,
            size: self.size as i32,
            running: self.running,
            progress: self.pace.floor,
            ceiling: self.pace.ceiling,
            step: self.pace.step,
            left: self.pace.left,
            stage: if self.downloading {
                t("captions.downloadingModel")
            } else {
                match self.pace.stage() {
                    Some(Stage::Loading) => t("captions.loadingTheModel"),
                    Some(Stage::Working) => t("captions.transcribing"),
                    _ => t("captions.readingTheSound"),
                }
            }
            .into(),
            ready: !installed(&studio.settings.transcribers).is_empty(),
            message: self.message.as_str().into(),
        }
    }
}

/// English, as the language list names it.
const ENGLISH: &str = "English";

/// Whether a Generate failure needs the log named alongside it: the model
/// would not load, whisper would not run, or its worker stopped (G2/G9/
/// G10) — the panel text alone cannot say which DLL or line, the log can.
/// The guards (G5) and the no-speech answer (G7) already say what is
/// wrong in one line, and gain nothing from it.
fn needs_log_path(error: &str) -> bool {
    [
        "whisper",
        "CPU kernels",
        "could not load the model",
        "could not start transcribing",
        "transcription failed",
        "stopped",
        "transcriber state poisoned",
        "could not hear the language",
    ]
    .iter()
    .any(|mark| error.contains(mark))
}

/// A Generate failure with the log's folder named after it, when it is
/// one that needs the log (see [`needs_log_path`]).
fn with_log_path(studio: &Studio, error: String) -> String {
    if !needs_log_path(&error) {
        return error;
    }
    let path = concat_host::logs::folder(&studio.host.dirs)
        .display()
        .to_string();
    format!("{error} — {}", tf("captions.logPath", &[&path]))
}

/// The language list's row for `code`: 0, "Auto-detect", for none and
/// for a code the list does not have.
fn language_row(code: Option<&str>) -> usize {
    code.and_then(|code| {
        concat_speech::transcribe::LANGUAGES
            .iter()
            .position(|(known, _)| *known == code)
    })
    .map_or(0, |index| index + 1)
}

/// The language at row `index` of the list; `None` for "Auto-detect" and
/// for a row past its end.
fn language_at(index: i32) -> Option<String> {
    usize::try_from(index)
        .ok()
        .and_then(|row| row.checked_sub(1))
        .and_then(|row| concat_speech::transcribe::LANGUAGES.get(row))
        .map(|(code, _)| (*code).to_owned())
}

/// Applies the captions' edit, then opens the first caption placed on
/// the Captions page's Animations tab: selected, and the library jumped
/// there. Nothing is selected or jumped when the edit placed no
/// caption - an empty batch, or a lane with no title on it.
fn place_and_reveal(studio: &mut Studio, font: Option<Command>, commands: Vec<Command>) {
    let before = caption_lanes(studio.doc());
    let _told = crate::studio::Asked::told();
    studio.apply(Command::Batch {
        commands: font.into_iter().chain(commands).collect(),
    });
    let Some(lane) = caption_lanes(studio.doc())
        .into_iter()
        .find(|lane| !before.contains(lane))
    else {
        return;
    };
    let Some(first) = first_caption_on(studio.doc(), lane) else {
        return;
    };
    studio.selection = vec![first.clone()];
    studio.animate_jump_selection = Some(first);
    studio.captions_anim_jump += 1;
}

/// Imported cues keep the file's timing, including captions shorter than
/// generated speech segments. The title command applies the engine's minimum
/// clip duration where needed.
fn srt_commands(
    cues: Vec<srt::Cue>,
    look: (f64, f64),
    base: Option<&Title>,
    motion: Motion,
    reveal: bool,
    highlight: WordHighlight,
    word_fx: WordFx,
) -> Vec<Command> {
    let cues = cues
        .into_iter()
        .filter(|cue| !cue.text.trim().is_empty())
        .map(|cue| Cue {
            start: cue.start,
            len: (cue.end - cue.start)
                .to_len()
                .unwrap_or(concat_doc::commands::MIN_LEN),
            words: cue.text.trim().to_owned(),
            // An imported file carries no word timings, so its reveal
            // keys evenly.
            word_timings: Vec::new(),
        })
        .collect();
    place_captions(cues, look, base, motion, reveal, highlight, word_fx)
        .into_iter()
        .collect()
}

/// The lane an SRT export writes out.
struct ExportLane {
    lane: LaneId,
    /// Chosen as the lane with the most titles, not by a selected title.
    busiest: bool,
}

/// The lane whose titles are written out as captions: the selected
/// title's; or with no title selected, the lane with the most titles -
/// captions come many to a lane, a title card one or two, and nothing
/// else in the document tells them apart (see `srt::busiest_title_lane`).
/// None when the timeline has no title.
fn export_lane(studio: &Studio) -> Option<ExportLane> {
    let selected = studio
        .sole_selection()
        .and_then(|id| studio.clip(&id))
        .filter(|clip| studio.kind(clip) == Kind::Text)
        .map(|clip| clip.lane);
    match selected {
        Some(lane) => Some(ExportLane {
            lane,
            busiest: false,
        }),
        None => srt::busiest_title_lane(studio.doc()).map(|lane| ExportLane {
            lane,
            busiest: true,
        }),
    }
}

/// The name an export is offered under: the project's, as one file name,
/// or "captions" with no project or no usable name.
fn file_stem(studio: &Studio) -> String {
    let name = studio
        .session
        .as_ref()
        .map(|session| session.name().to_owned())
        .unwrap_or_default();
    let stem: String = name
        .trim()
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let stem = stem.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if stem.is_empty() {
        "captions".to_owned()
    } else {
        stem.to_owned()
    }
}

/// [`CaptionsPane::subject_clip`] with the studio taken out: `selected`
/// the sole selection, `chosen_with` the selection when `clip` was chosen,
/// and `sounds` whether a clip is on the timeline with sound.
fn follow_selection(
    selected: Option<String>,
    chosen_with: Option<&str>,
    clip: Option<&str>,
    sounds: impl Fn(&str) -> bool,
) -> Option<String> {
    if let Some(selected) = selected.filter(|id| sounds(id))
        && Some(selected.as_str()) != chosen_with
    {
        return Some(selected);
    }
    clip.filter(|id| sounds(id)).map(str::to_owned)
}

/// A clip on the timeline whose voice can be captioned, as the sheet's
/// list shows it.
struct Source {
    id: String,
    label: String,
}

/// The clips on the current timeline that have sound, in the order they
/// play: an audio clip, or a video whose file has an audio stream.
fn sources(studio: &Studio) -> Vec<Source> {
    let doc = studio.doc();
    let mut clips: Vec<_> = doc_view::items(doc)
        .into_iter()
        .filter(|(_, clip)| studio.clip_has_sound(clip))
        .map(|(id, clip)| {
            let name = doc_view::media_of(doc, clip)
                .map_or(clip.name.as_str(), |media| media.name.as_str());
            (clip.start, id, name.to_owned())
        })
        .collect();
    clips.sort_by_key(|(start, id, _)| (*start, *id));
    clips
        .into_iter()
        .map(|(start, id, name)| Source {
            id: id.to_string(),
            label: source_label(&name, doc_view::secs(start)),
        })
        .collect()
}

/// A clip as the list names it: its file and where it starts on the
/// timeline, so two clips of one file are told apart.
fn source_label(name: &str, start: f64) -> String {
    let seconds = start.max(0.0).floor() as u64;
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{name} · {hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{name} · {minutes}:{seconds:02}")
    }
}

/// The look captions are set in, before their own size and place: the
/// text preset picked on the sheet (`Preferences::caption_style`), with
/// the font it brings registered on the project in the same undo step;
/// or, for the plain preset or none, the look a title was kept as. The
/// motion is the picked preset's animation, or still; the reveal is
/// whether its captions reveal word by word, or all at once. A
/// revealing preset also brings the read-along behaviour its name
/// promises: karaoke presets fill and stay lit, highlight presets let
/// the emphasis travel, and other revealing presets slide their words
/// in as they are spoken.
fn caption_base(
    studio: &Studio,
) -> (
    Option<Title>,
    Option<Command>,
    Motion,
    bool,
    WordHighlight,
    WordFx,
) {
    let picked = studio
        .prefs
        .caption_style
        .as_deref()
        .filter(|id| *id != "default")
        .and_then(|id| studio.text_presets.iter().find(|preset| preset.id == id));
    match picked {
        Some(preset) => {
            let (highlight, word_fx) = (preset.highlight.clone(), preset.word_fx.clone());
            (
                Some(preset.style.clone()),
                crate::presets::install_font(&studio.host.dirs, preset)
                    .map(|(family, path)| Command::AddFont { family, path }),
                preset.animation.clone().unwrap_or_default(),
                preset.reveal,
                highlight,
                word_fx,
            )
        }
        None => (
            studio
                .prefs
                .title_look
                .as_ref()
                .map(crate::prefs::TitleLook::to_title),
            None,
            Motion::default(),
            false,
            WordHighlight::Off,
            WordFx::None,
        ),
    }
}

/// The preset the sheet shows as picked: the one remembered, while it is
/// still on the list, else the plain one.
pub fn caption_style_id(studio: &Studio) -> &str {
    studio
        .prefs
        .caption_style
        .as_deref()
        .filter(|id| studio.text_presets.iter().any(|preset| preset.id == *id))
        .unwrap_or("default")
}

/// One named caption animation in the library: a combo of an entrance,
/// an exit and a loop, with the word-by-word reveal, under its family.
/// The motion is only what the renderer can do - moves and loops, no
/// blur - so the names say what is visibly there, never a look the
/// engine cannot draw. `highlight` and `word_fx` are the per-word
/// behaviour the whole-clip moves cannot express: how the word being
/// spoken is emphasised, and what each word does as it arrives, in the
/// caption-reveal shader. `reveal_reverse`, `wipe`, `word_group`,
/// `slide_alternate` and `wave` are the reveal gates the shader offers
/// past the plain word-by-word arrival: last-first, edge-to-edge,
/// grouped, alternating-slide and travelling-wave.
pub(crate) struct CaptionAnimationEntry {
    pub name: &'static str,
    pub family: &'static str,
    pub enter: Option<MoveKind>,
    pub exit: Option<MoveKind>,
    pub repeat: Option<CycleKind>,
    pub reveal: bool,
    pub highlight: WordHighlight,
    pub word_fx: WordFx,
    pub reveal_reverse: bool,
    pub wipe: WipeDirection,
    pub word_group: u32,
    pub slide_alternate: bool,
    pub wave: f64,
}

/// The library the Captions page's Animations tab browses: every entry
/// differs from every other by name and by combo, so a pick always
/// changes something. 420 entries: the 110 that were there, plus six
/// on the new Bounce, Elastic, Stomp, Drift and Shimmer primitives,
/// plus Flip Down on the new FlipVertical move, plus 101 CapCut-port
/// In / Out / Loop DIRECT entries (Build #10, Stream A), plus
/// Backspace Out and Quick Erase on the reversed reveal gate, plus
/// seven Wipe entries on the spatial gate, plus 2 Plus 1 on the
/// grouped reveal, plus Interlace Slide and Cross Combo on the
/// alternating slide, plus ten Wave entries on the travelling wave,
/// plus 72 CapCut-port DIRECT entries (Build #12), plus 17 Pass-8
/// Captions-tab names (Build #13, Stream B): 14 on new reveal
/// behaviours, and Word By Word, Flashback 3 and End Color Change on
/// the Fill+Pop behaviour Karaoke Word Fill already carries, so those
/// three share its Captions-tab row, plus 66 Pass-8 In / Out / Loop
/// entries (Build #13, Stream C) on the new Tilt, Whirl, Glitch, Sweep,
/// Tremble, Tumble, SwayIn, Lunge and HalfTurn moves and Bounce, Glitch,
/// Shake, Stretch, Flip, Flap, Scroll, Drop, Flash, Ripple and Orbit loops,
/// plus 25 Build #14, Stream E entries: 8 on the new Dissolve, Roll, Sink,
/// Expand, Contract, Cartwheel, Unfold and Unroll moves, and 17 on the new
/// Wave, Wobble, Tremble, Hop, Turn, Swell, Blink, Shrink, Lift, Pump, Dip,
/// Roll, Lean, Glide, Vibrate, PixelHop and Rock loops.
/// Families: Bright, Word by Word, Flow, Glitch and Showcase, then Pop,
/// Bounce, Slide, Zoom, Spin and Fade, then Viral Pop & Bounce, Kinetic
/// & Smooth, Karaoke & Highlight, Flip & Turn, Glitch & FX,
/// Cinematic & Reveal, Wipe and Wave.
pub(crate) static CAPTION_ANIMATIONS: &[CaptionAnimationEntry] = &[
    // Glow: the neon-outline looks, on gentle entrances and a pulse.
    CaptionAnimationEntry {
        name: "Bright Fade",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Bright Pop",
        family: "Bright",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Bright Rise",
        family: "Bright",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flicker Fade",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Soft Bright",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Bright Spin",
        family: "Bright",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word: the reveal, on a different entrance each.
    CaptionAnimationEntry {
        name: "Word Pop",
        family: "Word by Word",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Fade",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Slide",
        family: "Word by Word",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideLeft),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Rise",
        family: "Word by Word",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Bounce",
        family: "Word by Word",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Zoom",
        family: "Word by Word",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flow: the slow loops - float, sway, breathe.
    CaptionAnimationEntry {
        name: "Gentle Float",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slow Sway",
        family: "Flow",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Sway),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Deep Breathe",
        family: "Flow",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Rise),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Floating Rise",
        family: "Flow",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Rise),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Ocean Sway",
        family: "Flow",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideRight),
        repeat: Some(CycleKind::Sway),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Cloud Drift",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideUp),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch: jitter and flicker, the failing-signal look.
    CaptionAnimationEntry {
        name: "Glitch Twitch",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Signal Flicker",
        family: "Glitch",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Burst Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch Slide",
        family: "Glitch",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideRight),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Broken Signal",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jitter Pop",
        family: "Glitch",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Premium: the showcase combos, a label only - no paywall, no gating.
    CaptionAnimationEntry {
        name: "Centre Zoom",
        family: "Showcase",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Grand Entrance",
        family: "Showcase",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Cinematic Fade",
        family: "Showcase",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Showstopper",
        family: "Showcase",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Spin),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slow Rise",
        family: "Showcase",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Encore",
        family: "Showcase",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop.
    CaptionAnimationEntry {
        name: "Pop In",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Double Pop",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Pop Drop",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Pop Zoom",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Popcorn",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bounce: drop and squash, the springy moves.
    CaptionAnimationEntry {
        name: "Bounce In",
        family: "Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Squash Bounce",
        family: "Bounce",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Squash),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Spring Up",
        family: "Bounce",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Rubber Band",
        family: "Bounce",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Bouncy Pop",
        family: "Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide.
    CaptionAnimationEntry {
        name: "Slide Left",
        family: "Slide",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideLeft),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slide Right",
        family: "Slide",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::SlideRight),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slide Up",
        family: "Slide",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::SlideUp),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slide Down",
        family: "Slide",
        enter: Some(MoveKind::SlideDown),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Cross Slide",
        family: "Slide",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideRight),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Zoom.
    CaptionAnimationEntry {
        name: "Zoom In",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Zoom Pop",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Pop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Zoom Spin",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Spin),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Deep Zoom",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomIn),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Zoom Fade",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Spin.
    CaptionAnimationEntry {
        name: "Spin In",
        family: "Spin",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Full Spin",
        family: "Spin",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Spin),
        repeat: Some(CycleKind::Spin),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flip Spin",
        family: "Spin",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Spin),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade.
    CaptionAnimationEntry {
        name: "Soft Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Fade Rise",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Rise),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Gentle Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Viral Pop",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Reel Bounce In",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Spring Overshoot",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Rubberband Snap",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Squash),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Elastic Slam",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Stomp Impact",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Stomp),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Drop & Squash",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::Squash),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Weightless Float",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Pop & Tilt",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Sway),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jelly Wiggle",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Heartbeat Pulse",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Bouncy Jump",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Smooth Fade Up",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Soft Zoom In",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Fast Pan Slide",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::SlideLeft),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slide Word Reveal",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Liquid Stretch",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Squash),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Spread Word Reveal",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideUp),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glide Left",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glide Right",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Zoom Punch In",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Zoom Pull Out",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::ZoomOut),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Squeeze In",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Soft Float Rise",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::SlideUp),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Karaoke Word Fill",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideLeft),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Active Word Brighten",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Highlight Travel",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Active Word Flash",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Steady Reveal",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Active Word Shine",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Active Word Emphasis",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Active Word Pulse",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flip Up",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flat Spin",
        family: "Flip & Turn",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Spin),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Card Tilt",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Flip),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Swing Pendulum",
        family: "Flip & Turn",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Sway),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Card Fold",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Double Spin",
        family: "Flip & Turn",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Spin),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Unfold",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch Swing",
        family: "Glitch & FX",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flicker Zoom",
        family: "Glitch & FX",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Shaky Zoom",
        family: "Glitch & FX",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Drop Jitter",
        family: "Glitch & FX",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jitter Slide",
        family: "Glitch & FX",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::SlideLeft),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Fade Out Zoom",
        family: "Glitch & FX",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Pulse Zoom",
        family: "Glitch & FX",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flicker Swing",
        family: "Glitch & FX",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Typewriter",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Cinematic Rise",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Stagger Wave",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Rising Wave",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Outline Word Reveal",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Downward Reveal",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::SlideDown),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Rise & Fall",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, on the new moves: each word bounces, rings or
    // stomps in as it is spoken, with the travelling highlight.
    CaptionAnimationEntry {
        name: "Bouncy Words",
        family: "Word by Word",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Pulse),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Elastic Words",
        family: "Word by Word",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Stomp Words",
        family: "Word by Word",
        enter: Some(MoveKind::Stomp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flow, drifting level: the new Drift loop, no turn to it.
    CaptionAnimationEntry {
        name: "Slow Drift",
        family: "Flow",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, shimmering: the new Shimmer loop, a ripple of brightness.
    CaptionAnimationEntry {
        name: "Shimmer Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Karaoke & Highlight, the fill that stays lit: spoken words keep
    // their light as the phrase fills across.
    CaptionAnimationEntry {
        name: "Sing-Along Fill",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flip & Turn, upside down: the card turns over about its flat,
    // the height squashing where Flip squashes the width.
    CaptionAnimationEntry {
        name: "Flip Down",
        family: "Flip & Turn",
        enter: Some(MoveKind::FlipVertical),
        exit: Some(MoveKind::FlipVertical),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    }, // CapCut port (Build #10, Stream A): In DIRECT entries —
    // CapCut-named animations whose defining motion is an existing
    // Cupcat primitive; skin words (glow, sparkle, colour) dropped
    // from the names. Captions-tab effects landed as presets (see CAPTIONS-TAB-COVERAGE.md)
    // and NP-primitive entries, not in these blocks — third report (Part 4) is in.
    CaptionAnimationEntry {
        name: "Spring",
        family: "Bounce",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Elastic Rise",
        family: "Bounce",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Spin Zoom In",
        family: "Spin",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Fade Down",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch Zoom",
        family: "Glitch",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch Lock",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch Assemble",
        family: "Glitch",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Faulty Flicker",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jolt Pop",
        family: "Glitch",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flutter Swing",
        family: "Glitch",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Fault Flip",
        family: "Glitch",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Text Jolt",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Soft Typewriter",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Gather",
        family: "Word by Word",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Shards",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Sector Reveal",
        family: "Word by Word",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Comb Reveal",
        family: "Word by Word",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Block Build",
        family: "Word by Word",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Word Flash",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flip Jump",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Throw In",
        family: "Bounce",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::Bounce),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Rise",
        family: "Slide",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Shimmer Sweep",
        family: "Slide",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Sweep",
        family: "Slide",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // CapCut port (Build #10, Stream A): Out DIRECT entries —
    // CapCut-named animations whose defining motion is an existing
    // Cupcat primitive; skin words (glow, sparkle, colour) dropped
    // from the names. Captions-tab effects landed as presets (see CAPTIONS-TAB-COVERAGE.md)
    // and NP-primitive entries, not in these blocks — third report (Part 4) is in.
    CaptionAnimationEntry {
        name: "Slide Out Right",
        family: "Slide",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideRight),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slide Out Left",
        family: "Slide",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideLeft),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slide Out Down",
        family: "Slide",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Spin Out",
        family: "Spin",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Spin),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Fade Up",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideUp),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Bounce Out",
        family: "Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Bounce),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Spring Out",
        family: "Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Elastic),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Blow Away",
        family: "Slide",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideRight),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Wave Out",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Rise),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Roll Out",
        family: "Spin",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideRight),
        repeat: Some(CycleKind::Spin),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Fly Out",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideUp),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Pop Down",
        family: "Pop",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Pop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Elastic Out",
        family: "Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Elastic),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Rotate Out",
        family: "Spin",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Spin),
        repeat: Some(CycleKind::Spin),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Hyperzoom",
        family: "Zoom",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jump Back",
        family: "Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Throw Back",
        family: "Slide",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideLeft),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flip Shrink",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Abstract Spin",
        family: "Spin",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Spin),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Float Up",
        family: "Flow",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::SlideUp),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch Out",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flutter Out",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Swing),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flip Out",
        family: "Flip & Turn",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Flip),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Trail Fade",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Sunset Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Vrille Spin",
        family: "Spin",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Spin),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Slingshot",
        family: "Bounce",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::SlideRight),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Faulty Fade",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Collapse",
        family: "Zoom",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // CapCut port (Build #10, Stream A): Loop DIRECT entries —
    // CapCut-named animations whose defining motion is an existing
    // Cupcat primitive; skin words (glow, sparkle, colour) dropped
    // from the names. Captions-tab effects landed as presets (see CAPTIONS-TAB-COVERAGE.md)
    // and NP-primitive entries, not in these blocks — third report (Part 4) is in.
    CaptionAnimationEntry {
        name: "Wobble",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Wobble 2",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Sway),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Wobble 3",
        family: "Flow",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Dance",
        family: "Flow",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jiggle",
        family: "Flow",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jiggly",
        family: "Flow",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Rotate",
        family: "Spin",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Spin),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Donut Spin",
        family: "Spin",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Spin),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Random Bounce",
        family: "Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Pixel Bounce",
        family: "Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Text Jump",
        family: "Bounce",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jubilant Loop",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Beat Pulse",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Pop),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Random Flash",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Data Distortion",
        family: "Glitch",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Static",
        family: "Glitch",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Signal Glitch",
        family: "Glitch",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Raster Flicker",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideUp),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Static Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Pixel Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Electric Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Stomp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Glitch",
        family: "Glitch",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Current Fault",
        family: "Glitch",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Shake",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideLeft),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Text Rift",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideRight),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Torn Text",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Distortion",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Spin),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Warp",
        family: "Flow",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Shout Out",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Warped Beats",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Jump Pieces",
        family: "Bounce",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Blocks",
        family: "Glitch",
        enter: Some(MoveKind::SlideDown),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Converge",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Space Type",
        family: "Flow",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Retro Jumps",
        family: "Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flip",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Spin),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Oblique Glide",
        family: "Flow",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Scrolling",
        family: "Flow",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Space Flip",
        family: "Flip & Turn",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Flip),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Offset Float",
        family: "Flow",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Float),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Throw Down",
        family: "Bounce",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Shimmer Pass",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideUp),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Arc Flicker",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Flicker",
        family: "Glitch",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Text Warp",
        family: "Flow",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Sway),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    CaptionAnimationEntry {
        name: "Bounce",
        family: "Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, backwards: the words arrive last-first, the
    // backspace gate, with the travelling highlight.
    CaptionAnimationEntry {
        name: "Backspace Out",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, backwards and plain: the words arrive last-first
    // with no highlight, a quick erase in reverse.
    CaptionAnimationEntry {
        name: "Quick Erase",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe: the picture is uncovered edge to edge instead of word by
    // word, left to right.
    CaptionAnimationEntry {
        name: "Wipe Right",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Right,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, the other way: uncovered right to left.
    CaptionAnimationEntry {
        name: "Wipe Left",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Left,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, top to bottom.
    CaptionAnimationEntry {
        name: "Wipe Up",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Up,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, unfurling across while the line rises a little: the
    // ribbon unroll.
    CaptionAnimationEntry {
        name: "Unroll",
        family: "Wipe",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Right,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, bottom to top in one band: the slat close, a single band
    // standing in for the slatted reveal.
    CaptionAnimationEntry {
        name: "Slat Close",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Down,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, erasing to the left on the way out.
    CaptionAnimationEntry {
        name: "Wipe Erase Left",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideLeft),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Left,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, erasing to the right on the way out.
    CaptionAnimationEntry {
        name: "Wipe Erase Right",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideRight),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Right,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, two at a time: the words arrive in pairs, the
    // last one alone where the count is odd.
    CaptionAnimationEntry {
        name: "2 Plus 1",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, interlaced: even words slide up from below, odd
    // words drop from above, with the travelling highlight.
    CaptionAnimationEntry {
        name: "Interlace Slide",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: true,
        wave: 0.0,
    },
    // Word by Word, crossing: the line slides in from the side while
    // its words slide from alternating sides.
    CaptionAnimationEntry {
        name: "Cross Combo",
        family: "Word by Word",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: true,
        wave: 0.0,
    },
    // Wave: the words arrive on a bob that travels down the line.
    CaptionAnimationEntry {
        name: "Wave",
        family: "Wave",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // Wave, rising in softly.
    CaptionAnimationEntry {
        name: "Wave 2",
        family: "Wave",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // Wave, filling across as it travels.
    CaptionAnimationEntry {
        name: "Wave 3",
        family: "Wave",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // Wave, popping in.
    CaptionAnimationEntry {
        name: "Super Wavy",
        family: "Wave",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // Wave, zooming in.
    CaptionAnimationEntry {
        name: "Super Wavy 2",
        family: "Wave",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // Wave, sliding up as it travels.
    CaptionAnimationEntry {
        name: "Text Wave",
        family: "Wave",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // Wave, shallow, under a shimmer.
    CaptionAnimationEntry {
        name: "Wavy Shimmer",
        family: "Wave",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.5,
    },
    // Wave, swaying level as it travels.
    CaptionAnimationEntry {
        name: "Seaweed Dance",
        family: "Wave",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Sway),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // Wave, shallow and soft: the ripple.
    CaptionAnimationEntry {
        name: "Ripple",
        family: "Wave",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.5,
    },
    // Wave, sweeping in from the side.
    CaptionAnimationEntry {
        name: "Waveform Sweep",
        family: "Wave",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 1.0,
    },
    // CapCut port (Build #12): DIRECT rows the 240-entry library did not
    // yet carry — In sparkle skeletons, Out fades, Loop glitch/glow stand-ins
    // and Captions-tab word behaviours — each under its honest Cupcat name,
    // skin words (glow, sparkle, colour, blur, particles) dropped from the
    // names, and each combo mechanically deduped against the 240 above.
    // Word by Word, CapCut port (Build #12).
    // Word by Word, popping in and dropping out below: the sparkle build, skin dropped.
    CaptionAnimationEntry {
        name: "Word Build",
        family: "Word by Word",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, rising softly under a shimmer: the crystal build, skin dropped.
    CaptionAnimationEntry {
        name: "Crystal Rise",
        family: "Word by Word",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, zooming in and dropping out below: the prism build, skin dropped.
    CaptionAnimationEntry {
        name: "Prism Build",
        family: "Word by Word",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, sliding in from the left and out below: the crystal sweep, skin dropped.
    CaptionAnimationEntry {
        name: "Crystal Sweep",
        family: "Word by Word",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, rising with a pop arrival: the spark rise, skin dropped.
    CaptionAnimationEntry {
        name: "Spark Rise",
        family: "Word by Word",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, rising softly and zooming out: the gift rise, skin dropped.
    CaptionAnimationEntry {
        name: "Gift Rise",
        family: "Word by Word",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, rising with the fill staying lit: the golden rise, skin dropped.
    CaptionAnimationEntry {
        name: "Golden Rise",
        family: "Word by Word",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, zooming in softly on a slow breathe: the bloom rise, skin dropped.
    CaptionAnimationEntry {
        name: "Bloom Rise",
        family: "Word by Word",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, zooming in and sliding down: the spark gather, skin dropped.
    CaptionAnimationEntry {
        name: "Spark Gather",
        family: "Word by Word",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, sliding up softly: the ice rise, skin dropped.
    CaptionAnimationEntry {
        name: "Ice Rise",
        family: "Word by Word",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, bouncing in with a pop arrival under a shimmer: the shard build, skin dropped.
    CaptionAnimationEntry {
        name: "Shard Build",
        family: "Word by Word",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, popping in softly under a shimmer: the glitter gather, skin dropped.
    CaptionAnimationEntry {
        name: "Glitter Gather",
        family: "Word by Word",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, rising with the fill staying lit, softly: the laurel rise, skin dropped.
    CaptionAnimationEntry {
        name: "Laurel Rise",
        family: "Word by Word",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, sliding up and out below: the bracket typing, brackets dropped (no per-word frame).
    CaptionAnimationEntry {
        name: "Bracket Typing",
        family: "Word by Word",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, popping in on a heartbeat: the beats, tempo locking dropped (no audio channel).
    CaptionAnimationEntry {
        name: "Beat Words",
        family: "Word by Word",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, appearing whole with no arrival effect: the teleport, honestly instant.
    CaptionAnimationEntry {
        name: "Word Jump",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, CapCut port (Build #12).
    // Slide, sweeping in from the right under a shimmer, words sliding: the glint sweep, skin dropped.
    CaptionAnimationEntry {
        name: "Glint Sweep",
        family: "Slide",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, streaming in from the left under a shimmer, words sliding: the star stream, skin dropped.
    CaptionAnimationEntry {
        name: "Star Stream",
        family: "Slide",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, trailing in from the right under a shimmer: the gold trail, skin dropped.
    CaptionAnimationEntry {
        name: "Gold Trail",
        family: "Slide",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, trailing in from the left, drifting, words sliding: the star trail, skin dropped.
    CaptionAnimationEntry {
        name: "Star Trail",
        family: "Slide",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, sweeping in from the right, flickering, words popping: the ember sweep, skin dropped.
    CaptionAnimationEntry {
        name: "Ember Sweep",
        family: "Slide",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, trailing down under a shimmer: the shimmer trail (Sparkle Trail), skin dropped.
    CaptionAnimationEntry {
        name: "Shimmer Trail",
        family: "Slide",
        enter: Some(MoveKind::SlideDown),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, scrolling up, words sliding in as spoken: the caption scroll.
    CaptionAnimationEntry {
        name: "Caption Scroll",
        family: "Slide",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop, CapCut port (Build #12).
    // Pop, popping in and zooming out under a shimmer: the spark pop, skin dropped.
    CaptionAnimationEntry {
        name: "Spark Pop",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop, popping in and swinging out: the wing pop, skin dropped.
    CaptionAnimationEntry {
        name: "Wing Pop",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Swing),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop, popping in under a shimmer, words popping: the particle pop, particles dropped.
    CaptionAnimationEntry {
        name: "Particle Pop",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop, popping in and dropping out, words popping: the ink print, ink dropped.
    CaptionAnimationEntry {
        name: "Ink Pop",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop, zooming in big with the fill staying lit: the big firm words.
    CaptionAnimationEntry {
        name: "Big Firm",
        family: "Pop",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, CapCut port (Build #12).
    // Wipe, uncovered left to right under a shimmer: the crystal wipe, blur dropped.
    CaptionAnimationEntry {
        name: "Crystal Wipe",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Right,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, uncovered right to left under a shimmer: the dust wipe, blur dropped.
    CaptionAnimationEntry {
        name: "Dust Wipe",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Left,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, uncovered left to right on a pulse: the spark wipe, blur dropped.
    CaptionAnimationEntry {
        name: "Spark Wipe",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Right,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, uncovered top to bottom under a shimmer: the glint wipe, blur dropped.
    CaptionAnimationEntry {
        name: "Glint Wipe",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Up,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wipe, uncovered left to right with the travelling highlight, words sliding: the highlight slide bar, honestly a wipe.
    CaptionAnimationEntry {
        name: "Highlight Slide",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Right,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wave, CapCut port (Build #12).
    // Wave, a second ripple: the same travelling wave as Ripple, words popping instead of soft.
    CaptionAnimationEntry {
        name: "Ripple II",
        family: "Wave",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.5,
    },
    // Glitch, CapCut port (Build #12).
    // Glitch, jittering with words arriving whole: the channel shift, channel split dropped.
    CaptionAnimationEntry {
        name: "Jitter Shift",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, zooming in and jittering, words flashing in: the colour glitch, colour dropped.
    CaptionAnimationEntry {
        name: "Glitch Flash",
        family: "Glitch",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, jittering with words sliding in: the icy scatter, ice dropped.
    CaptionAnimationEntry {
        name: "Ice Scatter",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, zooming in and jittering, words arriving whole: the scatter fade, ice dropped.
    CaptionAnimationEntry {
        name: "Scatter Fade",
        family: "Glitch",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, popping in and sliding down, jittering: the rose jitter, colour dropped.
    CaptionAnimationEntry {
        name: "Rose Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, zooming in and sliding down, jittering: the aqua glitch, colour dropped.
    CaptionAnimationEntry {
        name: "Aqua Glitch",
        family: "Glitch",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, dropping in and zooming out, jittering: the amber glitch, colour dropped.
    CaptionAnimationEntry {
        name: "Amber Glitch",
        family: "Glitch",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, swinging in and zooming out, jittering: the prism glitch, colour dropped.
    CaptionAnimationEntry {
        name: "Prism Glitch",
        family: "Glitch",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Jitter),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, jittering with the fill staying lit, words arriving whole: the ghosting, echo copies dropped.
    CaptionAnimationEntry {
        name: "Ghost Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, flickering with words arriving whole: the terminal cursor, cursor glyph dropped.
    CaptionAnimationEntry {
        name: "Cursor Blink",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, jittering and zooming out, words sliding in: the VHS look, tracking artefacts dropped.
    CaptionAnimationEntry {
        name: "VHS Jitter",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, sliding in from the left and jittering, words popping: the glitch shift, RGB split dropped.
    CaptionAnimationEntry {
        name: "Glitch Shift",
        family: "Glitch",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, sliding in from the right and jittering, words popping: the shake left and right.
    CaptionAnimationEntry {
        name: "Side Shake",
        family: "Glitch",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Jitter),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch, sliding in from the right, flickering: the flame streak, flame dropped.
    CaptionAnimationEntry {
        name: "Streak Flicker",
        family: "Glitch",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, CapCut port (Build #12).
    // Fade, fading in and zooming out, words softening in: the RGB settle, channel split dropped.
    CaptionAnimationEntry {
        name: "Settle Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, shrinking in on a slow breathe: the dilute, fading out thin.
    CaptionAnimationEntry {
        name: "Dilute",
        family: "Fade",
        enter: Some(MoveKind::ZoomOut),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, fading in and dropping out under a shimmer: the rain fade.
    CaptionAnimationEntry {
        name: "Rain Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, fading in and sliding down under a shimmer: the golden dissolve, gold dropped.
    CaptionAnimationEntry {
        name: "Golden Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, fading in under a shimmer, words popping: the spark fade.
    CaptionAnimationEntry {
        name: "Spark Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, fading in and sliding down, drifting: the echo fade, echo copies dropped.
    CaptionAnimationEntry {
        name: "Echo Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, fading in on a slow breathe, words arriving whole: the ink blur, blur dropped.
    CaptionAnimationEntry {
        name: "Blur Fade",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Breathe),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, sliding in from the left under a shimmer, words arriving whole: the scan glow, glow dropped.
    CaptionAnimationEntry {
        name: "Scan Pass",
        family: "Fade",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, zooming in under a shimmer, words arriving whole: the glint pass, gold dropped.
    CaptionAnimationEntry {
        name: "Glint Pass",
        family: "Fade",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, popping in under a shimmer: the shine pass, gold dropped.
    CaptionAnimationEntry {
        name: "Shine Pass",
        family: "Fade",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, fading in and sliding down, words flashing in: the flashback.
    CaptionAnimationEntry {
        name: "Flash Back",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Zoom, CapCut port (Build #12).
    // Zoom, zooming in on a heartbeat, words popping: the star converge, skin dropped.
    CaptionAnimationEntry {
        name: "Star Converge",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Heartbeat),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Zoom, zooming in and out on a slow breathe: the gold shell-out, gold dropped.
    CaptionAnimationEntry {
        name: "Shell Out",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Breathe),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Zoom, zooming in and out with the fill staying lit, words popping: the zoom and colour up, colour dropped.
    CaptionAnimationEntry {
        name: "Zoom & Brighten",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Zoom, starting large and zooming out, words softening in: the zoom out, per-word shrink dropped.
    CaptionAnimationEntry {
        name: "Zoom Out",
        family: "Zoom",
        enter: Some(MoveKind::ZoomOut),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flip & Turn, CapCut port (Build #12).
    // Flip & Turn, flipping in, words sliding with the travelling highlight: the flip discoloration, colour dropped.
    CaptionAnimationEntry {
        name: "Flip Travel",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flip & Turn, swinging in and resting flat: the twist, held tilt dropped (no static rotation).
    CaptionAnimationEntry {
        name: "Tilted Line",
        family: "Flip & Turn",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flip & Turn, flipping in on a pulse: the 3D text flip, true 3D dropped.
    CaptionAnimationEntry {
        name: "Flat Flip Loop",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bright, CapCut port (Build #12).
    // Bright, rising under a shimmer: the satin glow, glow dropped.
    CaptionAnimationEntry {
        name: "Satin Shimmer",
        family: "Bright",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bright, fading in under a shimmer, words softening in: the iridescent glow, rainbow dropped.
    CaptionAnimationEntry {
        name: "Iridescent Shimmer",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bright, zooming in under a shimmer, words popping: the ember glow, glow dropped.
    CaptionAnimationEntry {
        name: "Ember Shimmer",
        family: "Bright",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flow, CapCut port (Build #12).
    // Flow, sliding down under a shimmer: the liquid glow, glow dropped.
    CaptionAnimationEntry {
        name: "Liquid Shimmer",
        family: "Flow",
        enter: Some(MoveKind::SlideDown),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Karaoke & Highlight, CapCut port (Build #12).
    // Karaoke & Highlight, sliding down with the travelling highlight, words arriving whole: the line-by-line discoloration, yellow dropped.
    CaptionAnimationEntry {
        name: "Line Discoloration",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::SlideDown),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Spin, CapCut port (Build #12).
    // Spin, spinning in and bouncing out, words popping: the spin and bounce.
    CaptionAnimationEntry {
        name: "Spin Bounce",
        family: "Spin",
        enter: Some(MoveKind::Spin),
        exit: Some(MoveKind::Bounce),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // CapCut port (Build #13, Stream B): the Pass-8 Captions-tab
    // names (CAPCUT-FIRSTHAND-ANALYSIS.md Pass 8) the library did not
    // yet carry — played behaviours where Pass 8 played them, the
    // name's own reading where it only listed them. Every row's fields
    // are existing engine behaviour only: no new knobs, no blur, no
    // per-word colour, frame or font. Four Pass-8 names are NOT here:
    // Multi Fonts (font swap, baked at paint), Word Frame (per-word
    // frame), Hierarchy (per-word size) and Underscore (underline) —
    // each IS its missing channel, and Underscore's stand-in already
    // exists as Steady Reveal. Bounce Out, Caption Scroll, Cross Combo
    // and Bracket Typing were already in the library and are untouched.
    // Zoom, phrase by phrase: two words at a time, the phrase zooming
    // in. The whole-line ZoomIn is the stand-in for the per-phrase
    // zoom, and the reveal is cumulative — CapCut shows only the
    // current phrase, the engine cannot hide earlier ones.
    CaptionAnimationEntry {
        name: "Phrase Zoom In 2",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bright, phrase by phrase: two words at a time, fading in softly.
    // The blurred smear sharpening into white with a halo is
    // impossible (no blur), so the soft fade stands in for the smear
    // resolving; Fill keeps the phrases lit — Travel-vs-Fill is
    // unresolved by the observation, which does not say whether
    // earlier phrases stay visible.
    CaptionAnimationEntry {
        name: "Glow",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bright, the second glow variant, unplayed: phrases fading in
    // softly two at a time with no travelling emphasis, so the glow
    // reads uniform across the phrase.
    CaptionAnimationEntry {
        name: "Glow 2",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, played: the spoken word bright white, the next dim
    // grey, unspoken hidden. Spoken words stay lit (Fill) and each pops
    // in white (Pop); the next-word pre-appear is impossible — the
    // engine hides unarrived words outright — so this shares the
    // Fill+Pop Captions-tab row with Karaoke Word Fill. No entrance of
    // its own, the first entry with none: the words arrive where they
    // sit, one at a time.
    CaptionAnimationEntry {
        name: "Word By Word",
        family: "Word by Word",
        enter: None,
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Showcase, not played: the collage look (cream plate, red/pink
    // type) is a style no entry can set, so the arrival stands in for
    // it — pieces of two words popping in, no travelling emphasis.
    CaptionAnimationEntry {
        name: "Vintage Collage",
        family: "Showcase",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, across the lines: two words at a time, sliding in
    // with the travelling highlight. Line-by-line gating needs the
    // unbuilt line_step; fixed pairs stand in for lines.
    CaptionAnimationEntry {
        name: "Multiline",
        family: "Word by Word",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Karaoke & Highlight, played (Pass 8): revealed words black on a
    // white plate, unrevealed hidden. The plate is preview-only (a
    // white wash in highlight_color); the render keeps revealed words
    // lit (Fill) and slides them in. Part 4 saw a travelling yellow
    // word instead — the sessions disagree, the Pass 8 reading is taken.
    CaptionAnimationEntry {
        name: "Highlighting",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Word by Word, a combo per line: pairs popping in and staying lit
    // stand in for it — per-line combos need the unbuilt line_step, and
    // the pairs are fixed, not lines.
    CaptionAnimationEntry {
        name: "Multiline Combo",
        family: "Word by Word",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Fade, words flashing in and earlier words flashing back, all
    // staying lit in white (Part 4) — Fill, not Travel — with the Pop
    // arrival flash; shares the Fill+Pop Captions-tab row with Karaoke
    // Word Fill. The exit mirrors Flash Back's slide down.
    CaptionAnimationEntry {
        name: "Flashback 3",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flow, unplayed: light flowing down the line — the travelling wave
    // carries the flow and the shimmer loop ripples the brightness,
    // words staying lit; a real travelling light band is unbuilt.
    CaptionAnimationEntry {
        name: "Light Flow 3",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.5,
    },
    // Bounce, unplayed: words dropping in one at a time — the SlideDown
    // entrance staggers them from above — and the line bouncing out.
    // Per-word bounce is impossible, the bounce is the whole-line exit,
    // and no travelling emphasis, so the drop reads.
    CaptionAnimationEntry {
        name: "Drop Bounce",
        family: "Bounce",
        enter: Some(MoveKind::SlideDown),
        exit: Some(MoveKind::Bounce),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flow, unplayed: words fading in softly on a travelling bob,
    // drifting side to side — no per-word falling flakes, the wave and
    // the drift stand in for the flutter.
    CaptionAnimationEntry {
        name: "Snow fluttering",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.5,
    },
    // Zoom, unplayed: the line zooming out from its centre, words fading
    // in softly; no travelling emphasis, so the zoom carries it — the
    // zoom-out half is what sets it apart from Zoom Out (Travel+Soft).
    CaptionAnimationEntry {
        name: "Center Zoom-out",
        family: "Zoom",
        enter: Some(MoveKind::ZoomOut),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Soft,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slide, unplayed: words sliding in from the left, one after
    // another — the SlideLeft entrance staggers them — with no
    // travelling emphasis, so the slide reads.
    CaptionAnimationEntry {
        name: "Slide in",
        family: "Slide",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Karaoke & Highlight, the end word turning yellow in CapCut —
    // impossible, no per-word colour channel — so the landed preset's
    // Fill stand-in is mirrored here: fade in with no exit, spoken
    // words staying lit, the last arriving brightest on its flash;
    // shares the Fill+Pop Captions-tab row with Karaoke Word Fill.
    // The first entry with no exit, like its preset.
    CaptionAnimationEntry {
        name: "End Color Change",
        family: "Karaoke & Highlight",
        enter: Some(MoveKind::Fade),
        exit: None,
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Showcase, unplayed: the arcade layout (arrangement and look) is
    // not expressible, so pairs of words appearing whole stand in for
    // blocks of the layout slotting in, no travelling emphasis.
    CaptionAnimationEntry {
        name: "Arcade Layout",
        family: "Showcase",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 2,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop, unplayed: words popping in one at a time, casually — no
    // travelling emphasis, the pop is the whole effect.
    CaptionAnimationEntry {
        name: "Casual Pops",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Pop,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Swing Land: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Swing Land",
        family: "Flip & Turn",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Stomp),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Random Fall: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Random Fall",
        family: "Bounce",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::Drop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Magnify and Shake: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Magnify and Shake",
        family: "Glitch",
        enter: Some(MoveKind::Tremble),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch Sweep: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Glitch Sweep",
        family: "Glitch",
        enter: Some(MoveKind::Glitch),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Whirlwind: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Whirlwind",
        family: "Spin",
        enter: Some(MoveKind::Whirl),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pop Up: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Pop Up",
        family: "Pop",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Pop),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flash 2: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Flash 2",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Flash),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glide: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Glide",
        family: "Slide",
        enter: Some(MoveKind::Sweep),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch Block: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Glitch Block",
        family: "Glitch",
        enter: Some(MoveKind::Glitch),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Glitch),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Quirky Cartoon: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Quirky Cartoon",
        family: "Pop",
        enter: Some(MoveKind::Elastic),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slim Pop: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Slim Pop",
        family: "Pop",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Stretch),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Projection Stretch: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Projection Stretch",
        family: "Cinematic & Reveal",
        enter: Some(MoveKind::Squash),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Stretch),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch Slices: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Glitch Slices",
        family: "Glitch",
        enter: Some(MoveKind::Glitch),
        exit: Some(MoveKind::ZoomOut),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Showing Left: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Showing Left",
        family: "Slide",
        enter: Some(MoveKind::SlideRight),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Satellite: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Satellite",
        family: "Spin",
        enter: Some(MoveKind::Whirl),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Orbit),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Slanted: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Slanted",
        family: "Flip & Turn",
        enter: Some(MoveKind::Tilt),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Dissonant Slam: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Dissonant Slam",
        family: "Bounce",
        enter: Some(MoveKind::Stomp),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Glitch II: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Glitch II",
        family: "Glitch",
        enter: Some(MoveKind::Glitch),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Broken Code: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Broken Code",
        family: "Glitch",
        enter: Some(MoveKind::Glitch),
        exit: Some(MoveKind::SlideLeft),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Offset Swing: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Offset Swing",
        family: "Slide",
        enter: Some(MoveKind::SwayIn),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Extended Lunge: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Extended Lunge",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::Lunge),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bracket Cursor: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Bracket Cursor",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Slide,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Cursor Delete: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Cursor Delete",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::Pop,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Retro Typer: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Retro Typer",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flicker Vanish: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Flicker Vanish",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Glitch),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Upside Down: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Upside Down",
        family: "Flip & Turn",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::HalfTurn),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Backspace: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Backspace",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Pop,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Shrink and Shake: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Shrink and Shake",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Shake),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Knock Out: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Knock Out",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Tumble),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flash Eraser: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Flash Eraser",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Glitch),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Untype: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Untype",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Fill,
        word_fx: WordFx::Pop,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Jelly Wobble: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Jelly Wobble",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Tremble),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Chalk Eraser: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Chalk Eraser",
        family: "Wipe",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Sweep),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Typewriter Out: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Typewriter Out",
        family: "Word by Word",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: None,
        reveal: true,
        highlight: WordHighlight::Travel,
        word_fx: WordFx::Slide,
        reveal_reverse: true,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Expand: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Expand",
        family: "Zoom",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomIn),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Snake Orbit: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Snake Orbit",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Orbit),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Floodlight: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Floodlight",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Ripple),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Heartbeat: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Heartbeat",
        family: "Viral Pop & Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Heartbeat),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Tiny Bounce: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Tiny Bounce",
        family: "Bounce",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Bounce),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Embrace Chaos: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Embrace Chaos",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Glitch),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wing Beats: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Wing Beats",
        family: "Flip & Turn",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flap),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Page Turning: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Page Turning",
        family: "Flip & Turn",
        enter: Some(MoveKind::Flip),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flip),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Shine: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Shine",
        family: "Bright",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Dynamic Jump: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Dynamic Jump",
        family: "Bounce",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Bounce),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Steady Hops: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Steady Hops",
        family: "Bounce",
        enter: Some(MoveKind::Bounce),
        exit: Some(MoveKind::Bounce),
        repeat: Some(CycleKind::Bounce),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pulse: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Pulse",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::SlideDown),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Text Drops: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Text Drops",
        family: "Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Drop),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Doodle: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Doodle",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Wiggle),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Dual Flicker: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Dual Flicker",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Watery Tension: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Watery Tension",
        family: "Wave",
        enter: Some(MoveKind::Rise),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Ripple),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Welding Shimmer: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Welding Shimmer",
        family: "Bright",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideLeft),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Bounce Drift: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Bounce Drift",
        family: "Bounce",
        enter: Some(MoveKind::SlideLeft),
        exit: Some(MoveKind::SlideRight),
        repeat: Some(CycleKind::Bounce),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Persistent Stretch: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Persistent Stretch",
        family: "Kinetic & Smooth",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Stretch),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flipping Words: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Flipping Words",
        family: "Flip & Turn",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flip),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Swing Bounce: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Swing Bounce",
        family: "Bounce",
        enter: Some(MoveKind::Swing),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Bounce),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Small Jumps: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Small Jumps",
        family: "Bounce",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::Drop),
        repeat: Some(CycleKind::Bounce),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Scroll Up: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Scroll Up",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Scroll),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Unsteady: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Unsteady",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shake),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Wavy: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Wavy",
        family: "Wave",
        enter: Some(MoveKind::SlideUp),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Ripple),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Rave: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Rave",
        family: "Bright",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flash),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flame Flicker: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Flame Flicker",
        family: "Glitch",
        enter: Some(MoveKind::Drop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flicker),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flip Flap: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Flip Flap",
        family: "Flip & Turn",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flap),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Flash: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Flash",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Flash),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Silver Shimmer: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Silver Shimmer",
        family: "Bright",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Shimmer),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Arcade Pulse: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Arcade Pulse",
        family: "Bright",
        enter: Some(MoveKind::Pop),
        exit: Some(MoveKind::ZoomOut),
        repeat: Some(CycleKind::Pulse),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Enlarge: Pass 8, Build #13.
    CaptionAnimationEntry {
        name: "Enlarge",
        family: "Zoom",
        enter: Some(MoveKind::ZoomIn),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Ripple),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Step Dissolve: Build #14, Stream E - fades through in steps.
    CaptionAnimationEntry {
        name: "Step Dissolve",
        family: "Fade",
        enter: Some(MoveKind::Dissolve),
        exit: Some(MoveKind::Dissolve),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Roll: Build #14, Stream E - rolls in from the side, turning.
    CaptionAnimationEntry {
        name: "Roll",
        family: "Spin",
        enter: Some(MoveKind::Roll),
        exit: Some(MoveKind::Roll),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Sink: Build #14, Stream E - sinks half a frame while fading.
    CaptionAnimationEntry {
        name: "Sink",
        family: "Fade",
        enter: Some(MoveKind::Sink),
        exit: Some(MoveKind::Sink),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Grow From Half: Build #14, Stream E - grows from half size.
    CaptionAnimationEntry {
        name: "Grow From Half",
        family: "Zoom",
        enter: Some(MoveKind::Expand),
        exit: Some(MoveKind::Expand),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Contract: Build #14, Stream E - shrinks from half again its size.
    CaptionAnimationEntry {
        name: "Contract",
        family: "Zoom",
        enter: Some(MoveKind::Contract),
        exit: Some(MoveKind::Contract),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Cartwheel: Build #14, Stream E - turns a whole turn in the air.
    CaptionAnimationEntry {
        name: "Cartwheel",
        family: "Spin",
        enter: Some(MoveKind::Cartwheel),
        exit: Some(MoveKind::Cartwheel),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Side Unfold: Build #14, Stream E - unfolds sideways from a sliver.
    CaptionAnimationEntry {
        name: "Side Unfold",
        family: "Flip & Turn",
        enter: Some(MoveKind::Unfold),
        exit: Some(MoveKind::Unfold),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Drop Unroll: Build #14, Stream E - unrolls down from a flat strip.
    CaptionAnimationEntry {
        name: "Drop Unroll",
        family: "Flip & Turn",
        enter: Some(MoveKind::Unroll),
        exit: Some(MoveKind::Unroll),
        repeat: None,
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Rolling Wave: Build #14, Stream E - undulates in a travelling wave.
    CaptionAnimationEntry {
        name: "Rolling Wave",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wave),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Jelly Tilt: Build #14, Stream E - wobbles like jelly.
    CaptionAnimationEntry {
        name: "Jelly Tilt",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Wobble),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Tremble Loop: Build #14, Stream E - trembles fast and tiny.
    CaptionAnimationEntry {
        name: "Tremble Loop",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Tremble),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Hop: Build #14, Stream E - hops cleanly, once a lap.
    CaptionAnimationEntry {
        name: "Hop",
        family: "Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Hop),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Turn: Build #14, Stream E - turns upside down and back, once a lap.
    CaptionAnimationEntry {
        name: "Turn",
        family: "Spin",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Turn),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Swell: Build #14, Stream E - swells slowly past its size.
    CaptionAnimationEntry {
        name: "Swell",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Swell),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Blink: Build #14, Stream E - blinks off half of every lap.
    CaptionAnimationEntry {
        name: "Blink",
        family: "Fade",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Blink),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Shrink Loop: Build #14, Stream E - shrinks a little and returns.
    CaptionAnimationEntry {
        name: "Shrink Loop",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Shrink),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Lift: Build #14, Stream E - rises and fades, every lap.
    CaptionAnimationEntry {
        name: "Lift",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Lift),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pump: Build #14, Stream E - pumps past rest both ways.
    CaptionAnimationEntry {
        name: "Pump",
        family: "Bright",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Pump),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Dip: Build #14, Stream E - dips down and back, once a lap.
    CaptionAnimationEntry {
        name: "Dip",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Dip),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Roll Loop: Build #14, Stream E - rolls along, turning as it goes.
    CaptionAnimationEntry {
        name: "Roll Loop",
        family: "Spin",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Roll),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Lean: Build #14, Stream E - leans to one side and back.
    CaptionAnimationEntry {
        name: "Lean",
        family: "Flip & Turn",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Lean),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Diagonal Drift: Build #14, Stream E - glides diagonally and back.
    CaptionAnimationEntry {
        name: "Diagonal Drift",
        family: "Flow",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Glide),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Vibrate: Build #14, Stream E - vibrates very fast, barely moving.
    CaptionAnimationEntry {
        name: "Vibrate",
        family: "Glitch",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Vibrate),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Pixel Hop: Build #14, Stream E - hops in four hard steps.
    CaptionAnimationEntry {
        name: "Pixel Hop",
        family: "Bounce",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::PixelHop),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
    // Rock: Build #14, Stream E - rocks slowly side to side.
    CaptionAnimationEntry {
        name: "Rock",
        family: "Flip & Turn",
        enter: Some(MoveKind::Fade),
        exit: Some(MoveKind::Fade),
        repeat: Some(CycleKind::Rock),
        reveal: false,
        highlight: WordHighlight::Off,
        word_fx: WordFx::None,
        reveal_reverse: false,
        wipe: WipeDirection::Off,
        word_group: 0,
        slide_alternate: false,
        wave: 0.0,
    },
];

/// The motion a library entry spells, at the pickers' own lengths: half
/// a second in and out, a one-second lap at full strength. Kept for
/// callers with no caption in hand; a pick on a real lane uses
/// [`animation_motion_for`], which scales the lengths to the caption.
pub(crate) fn animation_motion(entry: &CaptionAnimationEntry) -> Motion {
    animation_motion_for(entry, 2.0, 3)
}

/// The lengths an entrance, an exit and a loop lap take on a caption
/// `clip_len_secs` seconds long saying `words` words.
///
/// A duration set after a tile pick governs both ends: CapCut's one
/// "In and out motion duration" is a single length for the entrance
/// and the exit. Where none is set, the proportional timing scales
/// them to the caption instead: an entrance about a third of the
/// caption, held to 0.15–0.5 s; an exit quick, about a fifth, held to
/// 0.1–0.25 s, because a slow exit makes the next phrase feel late. A
/// revealing entrance also grows with the word count, up to the 0.5 s
/// cap, so its words have room to arrive. Together the entrance and
/// the exit never take more than 70% of the caption, so a short one
/// still has a still moment in the middle — a long user duration is
/// scaled down to fit rather than refused. A loop's lap is the
/// caption's own length, held to 0.3–2.0 s, or the set loop duration
/// where one is set, so a sub-second caption still sees a whole lap
/// and a long one does not crawl.
fn animation_lengths(
    clip_len_secs: f64,
    words: usize,
    reveal: bool,
    in_out_duration: Option<f64>,
    loop_duration: Option<f64>,
) -> (f64, f64, f64) {
    let len = clip_len_secs.max(0.0);
    let mut enter = match in_out_duration {
        Some(set) => set.clamp(0.05, 10.0),
        None => {
            let mut enter = (0.35 * len).clamp(0.15, 0.5);
            if reveal {
                enter = enter.max((0.12 * words as f64).min(0.5));
            }
            enter
        }
    };
    let mut exit = match in_out_duration {
        Some(set) => set.clamp(0.05, 10.0),
        None => (0.2 * len).clamp(0.1, 0.25),
    };
    if enter + exit > 0.7 * len && enter + exit > 0.0 {
        let fit = 0.7 * len / (enter + exit);
        enter *= fit;
        exit *= fit;
    }
    let lap = match loop_duration {
        Some(set) => set.clamp(0.1, 20.0),
        None => len.clamp(0.3, 2.0),
    };
    (enter, exit, lap)
}

/// The motion a set of moves spells on a caption, at the lengths
/// [`animation_lengths`] gives it: the shared builder behind a library
/// pick and a re-time, so the two never drift apart.
fn motion_for_parts(
    enter: Option<MoveKind>,
    exit: Option<MoveKind>,
    repeat: Option<CycleKind>,
    reveal: bool,
    clip_len_secs: f64,
    words: usize,
    in_out_duration: Option<f64>,
    loop_duration: Option<f64>,
) -> Motion {
    let (enter_len, exit_len, lap) =
        animation_lengths(clip_len_secs, words, reveal, in_out_duration, loop_duration);
    Motion {
        enter: enter.map(|kind| Move {
            name: kind.name().to_owned(),
            len: doc_view::len(enter_len),
        }),
        exit: exit.map(|kind| Move {
            name: kind.name().to_owned(),
            len: doc_view::len(exit_len),
        }),
        repeat: repeat.map(|kind| Loop {
            name: kind.name().to_owned(),
            lap: doc_view::len(lap),
            amount: 1.0,
        }),
    }
}

/// The motion a library entry spells on a caption `clip_len_secs`
/// seconds long saying `words` words: the lengths scale with the
/// caption, so a short caption is not crushed by fixed timings and a
/// loop always completes at least one lap. See [`animation_lengths`]
/// for the lengths, and [`animation_motion_for_durations`] for the
/// same motion under the durations the Animations tab holds.
pub(crate) fn animation_motion_for(
    entry: &CaptionAnimationEntry,
    clip_len_secs: f64,
    words: usize,
) -> Motion {
    animation_motion_for_durations(entry, clip_len_secs, words, None, None)
}

/// The motion a library entry spells on a caption, under the user
/// durations the lane look holds: `in_out_duration` is one length for
/// the entrance and the exit, `loop_duration` one loop cycle, each
/// `None` where no duration is set and the proportional timing rules
/// instead.
pub(crate) fn animation_motion_for_durations(
    entry: &CaptionAnimationEntry,
    clip_len_secs: f64,
    words: usize,
    in_out_duration: Option<f64>,
    loop_duration: Option<f64>,
) -> Motion {
    motion_for_parts(
        entry.enter,
        entry.exit,
        entry.repeat,
        entry.reveal,
        clip_len_secs,
        words,
        in_out_duration,
        loop_duration,
    )
}

/// The lane look's motion re-timed to the durations it holds, or to
/// the proportional timing where it holds none: a move pick or a
/// duration set changes lengths, never the moves.
pub(crate) fn retime_caption_motion(
    look: &CaptionLook,
    clip_len_secs: f64,
    words: usize,
) -> Motion {
    let (enter, exit, lap) = animation_lengths(
        clip_len_secs,
        words,
        look.reveal,
        look.in_out_duration,
        look.loop_duration,
    );
    let mut motion = look.motion.clone();
    if let Some(held) = motion.enter.as_mut() {
        held.len = doc_view::len(enter);
    }
    if let Some(held) = motion.exit.as_mut() {
        held.len = doc_view::len(exit);
    }
    if let Some(held) = motion.repeat.as_mut() {
        held.lap = doc_view::len(lap);
    }
    motion
}

/// The library row a clip's motion spells, by its entrance, exit and
/// loop names alone — the place in [`CAPTION_ANIMATIONS`] the clip
/// inspector's Animate panel shows as picked for a text clip. A plain
/// title carries no reveal, highlight, word effect or reveal gates:
/// those live on a caption lane's look ([`CaptionLook`]), not on a
/// clip's motion — so the reveal half is not matched here, two rows
/// sharing one motion triple read as the first of them, and a motion
/// matching no triple reads as none. This is the motion-only half of
/// the Animations tab's `library-current` match (in `studio::keyframes`,
/// which also matches the lane look's reveal and gates); the two must
/// agree on the motion names.
pub(crate) fn motion_entry_index(motion: &Motion) -> i32 {
    CAPTION_ANIMATIONS
        .iter()
        .position(|entry| {
            entry.enter.map(|kind| kind.name()) == motion.enter.as_ref().map(|m| m.name.as_str())
                && entry.exit.map(|kind| kind.name())
                    == motion.exit.as_ref().map(|m| m.name.as_str())
                && entry.repeat.map(|kind| kind.name())
                    == motion.repeat.as_ref().map(|m| m.name.as_str())
        })
        .map_or(-1, |index| index as i32)
}

/// The library rows one Animations sub-tab shows, as their places in
/// [`CAPTION_ANIMATIONS`]: one row per distinct value the tab's
/// behaviour takes, the first row carrying each value, in library
/// order. Rows repeat a behaviour across combos — dozens of rows would
/// all set the same Fade entrance — so a tab shows each value once,
/// under the first row that carries it.
///
/// The four tabs are browse lists only, one animation per caption:
/// a pick applies the row's whole combo (see
/// [`crate::studio::Studio::apply_caption_animation`]). CapCut's third observation
/// pass found In + Loop + Captions do not visibly combine — the In
/// effect's output is what is seen, Loop and Captions suppressed even
/// after the entrance finishes — so there is no per-slot merge.
/// The entry's fixed highlight colour for the library row's preview,
/// with whether it is a wash behind the live word rather than the
/// word's own colour: CapCut's yellow/green active word, and the black
/// bar of Highlight Slide. From the firsthand study's sampled stills
/// (CAPCUT-CAPTIONS-TAB-SPEC.md §46 / CAPTIONS-TAB-COVERAGE.md): the
/// active word is yellow in Word Fade (Yellow Shell), Highlight Travel,
/// Interlace Slide, Cross Combo and Word Zoom; green in Karaoke Word
/// Fill, Word Pop and Sing-Along Fill (Karaoke Pop); and Highlight
/// Slide is a sliding black bar with white words. Highlighting (Pass 8)
/// is black words on a white plate — a white wash behind the live word,
/// the word reading black on it. Nothing else in the library carries an
/// observed colour, so the rest get `None` and the row keeps its indigo
/// stand-in. PREVIEW ONLY: the render has no
/// per-word colour channel and still brightens/dims the live word —
/// the colour is what the tile shows, the way CapCut's tiles show it.
/// The hues are the app's own yellow/green standing in for CapCut's.
pub(crate) fn highlight_color(entry: &CaptionAnimationEntry) -> Option<(slint::Color, bool)> {
    let yellow = slint::Color::from_rgb_u8(255, 214, 10);
    let green = slint::Color::from_rgb_u8(48, 209, 88);
    let black = slint::Color::from_rgb_u8(0, 0, 0);
    let white = slint::Color::from_rgb_u8(255, 255, 255);
    match entry.name {
        "Word Fade" | "Highlight Travel" | "Interlace Slide" | "Cross Combo" | "Word Zoom" => {
            Some((yellow, false))
        }
        "Karaoke Word Fill" | "Word Pop" | "Sing-Along Fill" => Some((green, false)),
        "Highlight Slide" => Some((black, true)),
        "Highlighting" => Some((white, true)),
        _ => None,
    }
}

fn browse_entries(
    carries: impl Fn(&CaptionAnimationEntry) -> bool,
    same_value: impl Fn(&CaptionAnimationEntry, &CaptionAnimationEntry) -> bool,
) -> Vec<usize> {
    let mut rows: Vec<usize> = Vec::new();
    for (index, entry) in CAPTION_ANIMATIONS.iter().enumerate() {
        if !carries(entry) {
            continue;
        }
        let seen = rows
            .iter()
            .any(|held| same_value(&CAPTION_ANIMATIONS[*held], entry));
        if !seen {
            rows.push(index);
        }
    }
    rows
}

/// The In tab's rows: one per distinct entrance, under the first row
/// carrying it.
pub(crate) fn in_entries() -> Vec<usize> {
    browse_entries(
        |entry| entry.enter.is_some(),
        |other, entry| other.enter == entry.enter,
    )
}

/// The Out tab's rows: one per distinct exit, under the first row
/// carrying it.
pub(crate) fn out_entries() -> Vec<usize> {
    browse_entries(
        |entry| entry.exit.is_some(),
        |other, entry| other.exit == entry.exit,
    )
}

/// The Loop tab's rows: one per distinct loop, under the first row
/// carrying it.
pub(crate) fn loop_entries() -> Vec<usize> {
    browse_entries(
        |entry| entry.repeat.is_some(),
        |other, entry| other.repeat == entry.repeat,
    )
}

/// The Captions tab's rows: one per distinct word-by-word behaviour,
/// under the first revealing row carrying it.
pub(crate) fn captions_entries() -> Vec<usize> {
    browse_entries(
        |entry| entry.reveal,
        |other, entry| {
            other.highlight == entry.highlight
                && other.word_fx == entry.word_fx
                && other.reveal_reverse == entry.reveal_reverse
                && other.wipe == entry.wipe
                && other.word_group == entry.word_group
                && other.slide_alternate == entry.slide_alternate
                && other.wave == entry.wave
        },
    )
}

/// The read-along behaviour a revealing preset brings, by its id:
/// karaoke presets fill and stay lit, highlight presets let the
/// emphasis travel, and other revealing presets slide their words in
/// as they are spoken. A preset without reveal brings none of it.
/// A caption lane's typical caption: the median length in seconds and
/// word count of the titles on it, so a library pick scales its motion
/// to the captions it lands on rather than to a fixed half second.
/// (2.0 s, 3 words) when the lane holds no titles yet.
pub(crate) fn caption_lane_typical(doc: &Model, lane: LaneId) -> (f64, usize) {
    let mut lens: Vec<f64> = Vec::new();
    let mut words: Vec<usize> = Vec::new();
    for (_, item) in doc_view::on_lane(doc, lane) {
        if let Content::Title(title) = &item.content {
            lens.push(doc_view::len_secs(item.len));
            words.push(title.content.split_whitespace().count());
        }
    }
    if lens.is_empty() {
        return (2.0, 3);
    }
    lens.sort_by(f64::total_cmp);
    words.sort_unstable();
    let mid = lens.len() / 2;
    (lens[mid], words[mid])
}

/// The caption lanes and the look each keeps, bottom first.
pub(crate) fn caption_lane_looks(studio: &Studio) -> Vec<(LaneId, CaptionLook)> {
    caption_lanes(studio.doc())
        .into_iter()
        .filter_map(|lane| {
            doc_view::lane(studio.doc(), lane)
                .and_then(|lane| lane.captions.clone())
                .map(|look| (lane, look))
        })
        .collect()
}

/// Restyles every caption lane in the picked preset's look: the preset's
/// style, animation and reveal, keeping each lane's place, with the
/// preset's font registered in the same undo step. A pick with no
/// captions yet does nothing here - the preference alone is enough, and
/// the next generation takes it.
pub(crate) fn restyle_caption_lanes_to_preset(studio: &mut Studio) {
    let (base, font, motion, reveal, highlight, word_fx) = caption_base(studio);
    let lanes = caption_lane_looks(studio);
    if lanes.is_empty() {
        return;
    }
    let mut commands: Vec<Command> = font.into_iter().collect();
    for (lane, look) in lanes {
        let title = base.clone().unwrap_or_else(|| look.title.clone());
        commands.push(Command::SetCaptionLook {
            lane,
            look: Some(CaptionLook {
                title,
                offset_y: look.offset_y,
                motion: motion.clone(),
                reveal,
                highlight: highlight.clone(),
                word_fx: word_fx.clone(),
                // A preset says nothing about the reveal gates, so a
                // restyle keeps the lane's own.
                reveal_reverse: look.reveal_reverse,
                wipe: look.wipe.clone(),
                word_group: look.word_group,
                slide_alternate: look.slide_alternate,
                wave: look.wave,
                // A preset says nothing about the durations either.
                in_out_duration: look.in_out_duration,
                loop_duration: look.loop_duration,
            }),
        });
    }
    studio.apply(Command::Batch { commands });
}

/// Longest a caption line gets before it is wrapped: about what two lines
/// of broadcast subtitle hold, and what a reader takes in at a glance.
const CAPTION_CHARS: usize = 42;

/// A script as caption lines, each with how long it stays up: a line's
/// reading time at [`CHARS_PER_SECOND`], held to one second at least so
/// a short word is not a flicker, and seven at most so a long line does
/// not hang. A line break in the script is a break the author asked for;
/// within a paragraph a sentence is a caption, and a long sentence wraps
/// at its words.
fn script_captions(text: &str) -> Vec<(String, f64)> {
    text.lines()
        .flat_map(sentences)
        .flat_map(|sentence| wrap_caption(&sentence))
        .map(|line| {
            let seconds =
                (line.chars().count() as f64 / f64::from(CHARS_PER_SECOND)).clamp(1.0, 7.0);
            (line, seconds)
        })
        .collect()
}

/// A paragraph's sentences. A full stop, question or exclamation mark ends
/// one when it is followed by space or by the end - so "3.5" and "e.g." hold
/// together - and the CJK marks end one on their own.
fn sentences(paragraph: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = paragraph.chars().peekable();
    while let Some(ch) = chars.next() {
        current.push(ch);
        let ends = match ch {
            '。' | '！' | '？' => true,
            '.' | '!' | '?' => chars.peek().is_none_or(|next| next.is_whitespace()),
            _ => false,
        };
        if ends {
            let sentence = current.trim();
            if !sentence.is_empty() {
                out.push(sentence.to_owned());
            }
            current.clear();
        }
    }
    let rest = current.trim();
    if !rest.is_empty() {
        out.push(rest.to_owned());
    }
    out
}

/// A sentence in lines of at most [`CAPTION_CHARS`], broken between words;
/// a word longer than a line, or a run of CJK with no spaces, is broken
/// where it must be.
fn wrap_caption(sentence: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut line_chars = 0;
    for word in sentence.split_whitespace() {
        let word_chars = word.chars().count();
        if line_chars > 0 && line_chars + 1 + word_chars > CAPTION_CHARS {
            lines.push(std::mem::take(&mut line));
            line_chars = 0;
        }
        if word_chars > CAPTION_CHARS {
            let mut piece = String::new();
            for ch in word.chars() {
                piece.push(ch);
                if piece.chars().count() == CAPTION_CHARS {
                    lines.push(std::mem::take(&mut piece));
                }
            }
            line = piece;
            line_chars = line.chars().count();
            continue;
        }
        if line_chars > 0 {
            line.push(' ');
            line_chars += 1;
        }
        line.push_str(word);
        line_chars += word_chars;
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::{script_captions, source_label};

    /// Every entry the highlight-colour map names is really in the
    /// library: a renamed entry must not silently lose its colour.
    #[test]
    fn highlight_colors_name_real_entries() {
        for name in [
            "Word Fade",
            "Highlight Travel",
            "Interlace Slide",
            "Cross Combo",
            "Word Zoom",
            "Karaoke Word Fill",
            "Word Pop",
            "Sing-Along Fill",
            "Highlight Slide",
            "Highlighting",
        ] {
            let entry = super::CAPTION_ANIMATIONS
                .iter()
                .find(|entry| entry.name == name);
            assert!(entry.is_some(), "{name} is in the library");
            assert!(
                super::highlight_color(entry.expect("in the library")).is_some(),
                "{name} has a highlight colour"
            );
        }
    }

    #[test]
    fn pass_eight_library_counts() {
        assert_eq!(super::CAPTION_ANIMATIONS.len(), 420);
        assert_eq!(super::in_entries().len(), 33, "distinct entrances");
        assert_eq!(super::out_entries().len(), 31, "distinct exits");
        assert_eq!(super::loop_entries().len(), 39, "distinct loops");
        let mut combos = std::collections::HashSet::new();
        for entry in super::CAPTION_ANIMATIONS {
            let combo = format!(
                "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{}",
                entry.enter,
                entry.exit,
                entry.repeat,
                entry.reveal,
                entry.highlight,
                entry.word_fx,
                entry.reveal_reverse,
                entry.wipe,
                entry.word_group,
                entry.slide_alternate,
                entry.wave,
            );
            assert!(combos.insert(combo), "{} shares a combo", entry.name);
        }
    }

    /// A file's cues land as one edit, a short one and a two-line one
    /// kept as they were, and the captions written out read back as the
    /// file's own cues.
    #[test]
    fn imported_srt_preserves_short_cues_and_multiline_text() {
        let cues = crate::srt::parse(
            "1\n00:00:01,000 --> 00:00:01,100\nOlá\nAção\n\n2\n00:00:02,000 --> 00:00:03,000\nFim\n",
        );
        let commands = super::srt_commands(
            cues.clone(),
            (0.35, 0.04),
            None,
            concat_doc::model::Motion::default(),
            true,
            super::WordHighlight::Travel,
            super::WordFx::Slide,
        );
        assert_eq!(commands.len(), 1, "one edit, so one undo takes them all");
        let [concat_doc::commands::Command::PlaceCaptions { look, .. }] = commands.as_slice()
        else {
            panic!("one PlaceCaptions");
        };
        assert!(look.reveal, "the reveal flag rides into the look");
        let mut bench = crate::doc_view::bench::Bench::new();
        bench.apply(&concat_doc::commands::Command::Batch { commands });
        let exported = crate::srt::write(&crate::srt::title_cues(bench.doc(), None));
        assert_eq!(crate::srt::parse(&exported), cues);
        assert_eq!(crate::srt::title_cues(bench.doc(), None).len(), 2);
    }

    /// The panel floats over a live editor: a clip with sound selected
    /// since the panel's clip was chosen is the one it shows and runs; a
    /// pick from its list holds until the selection moves again; and a
    /// chosen clip gone from the timeline is not run unseen.
    #[test]
    fn the_captioned_clip_follows_a_new_selection_of_a_clip_with_sound() {
        let sounds = |id: &str| ["a", "b", "c"].contains(&id);
        let follow = |selected: Option<&str>, chosen_with: Option<&str>, clip: Option<&str>| {
            super::follow_selection(selected.map(str::to_owned), chosen_with, clip, sounds)
        };
        // Opened on A, A still selected: A.
        assert_eq!(
            follow(Some("a"), Some("a"), Some("a")).as_deref(),
            Some("a")
        );
        // B selected on the timeline since: B.
        assert_eq!(
            follow(Some("b"), Some("a"), Some("a")).as_deref(),
            Some("b")
        );
        // C picked from the list with B selected: C, until the selection moves.
        assert_eq!(
            follow(Some("b"), Some("b"), Some("c")).as_deref(),
            Some("c")
        );
        // A title selected - no sound - leaves the choice alone.
        assert_eq!(
            follow(Some("t"), Some("b"), Some("c")).as_deref(),
            Some("c")
        );
        // The chosen clip deleted: nothing to run, rather than a clip unseen.
        assert_eq!(follow(None, None, Some("gone")), None);
    }

    /// Row 0 is "Auto-detect", and a language's row reads back as the
    /// same language; a code the list lacks, or a row past it, is heard.
    #[test]
    fn a_language_row_reads_back_as_its_code() {
        assert_eq!(super::language_row(None), 0);
        assert_eq!(super::language_row(Some("klingon")), 0);
        assert_eq!(super::language_at(0), None);
        assert_eq!(super::language_at(-1), None);
        assert_eq!(super::language_at(100_000), None);
        let row = super::language_row(Some("id"));
        assert!(row > 0);
        assert_eq!(super::language_at(row as i32).as_deref(), Some("id"));
        assert_eq!(
            concat_speech::transcribe::LANGUAGES[row - 1].1,
            "Bahasa Indonesia"
        );
    }

    #[test]
    fn imported_srt_ignores_empty_captions() {
        let cues = vec![crate::srt::Cue {
            start: concat_doc::Tick::ZERO,
            end: crate::doc_view::tick(1.0),
            text: "  ".into(),
        }];
        assert!(
            super::srt_commands(
                cues,
                (0.35, 0.04),
                None,
                concat_doc::model::Motion::default(),
                false,
                super::WordHighlight::Off,
                super::WordFx::None
            )
            .is_empty()
        );
    }

    /// A clip in the voice list is its file and where it starts, in
    /// minutes and seconds, with hours once there are any.
    #[test]
    fn a_voice_is_named_by_its_file_and_where_it_starts() {
        assert_eq!(source_label("Interview.mp4", 0.0), "Interview.mp4 · 0:00");
        assert_eq!(source_label("Interview.mp4", 72.9), "Interview.mp4 · 1:12");
        assert_eq!(source_label("Talk.wav", 3_725.0), "Talk.wav · 1:02:05");
        assert_eq!(source_label("Talk.wav", -1.0), "Talk.wav · 0:00");
    }

    /// A script becomes one caption per sentence, a hand line break is
    /// kept, a long sentence wraps at its words, and each line is held for
    /// its reading time within one to seven seconds.
    #[test]
    fn a_script_is_cut_into_readable_lines() {
        let lines = script_captions(
            "Hello there. This is version 3.5, mind!\n\nA sentence that runs on for far \
             longer than a caption line has any business running on for. Ok?",
        );
        let text: Vec<&str> = lines.iter().map(|(line, _)| line.as_str()).collect();
        assert_eq!(
            text,
            [
                "Hello there.",
                "This is version 3.5, mind!",
                "A sentence that runs on for far longer",
                "than a caption line has any business",
                "running on for.",
                "Ok?",
            ]
        );
        assert!(
            lines
                .iter()
                .all(|(_, seconds)| (1.0..=7.0).contains(seconds))
        );
        assert_eq!(lines[0].1, 1.0);
        assert!(lines[2].1 > lines[0].1);
        assert!(script_captions("  \n ").is_empty());
        assert_eq!(script_captions("你好。再见！").len(), 2);
    }

    /// Placing captions makes a caption lane, and the jump a new selection
    /// of one of them asks for is the Captions page's Animations tab -
    /// once, not again while the same caption stays selected, but again
    /// for the next caption; a plain title or a video clip asks for
    /// nothing.
    #[test]
    fn selecting_a_caption_asks_for_its_animations_tab() {
        use concat_doc::commands::Command;
        let mut bench = crate::doc_view::bench::Bench::new();
        assert!(super::caption_lanes(bench.doc()).is_empty());
        assert!(!super::caption_jump(bench.doc(), None, None));
        // A video clip is not a caption.
        let media = bench.add_media("take.mov", concat_doc::model::MediaKind::Video, 10.0);
        let video = bench.add_clip(media, bench.main_lane(), 0.0).to_string();
        assert!(!super::is_caption(bench.doc(), &video));
        assert!(!super::caption_jump(bench.doc(), Some(&video), None));
        // A plain title, on a lane of its own, is not a caption either.
        bench.apply(&Command::AddTextClip {
            start: crate::doc_view::tick(0.0),
            len: None,
            lane: None,
            above: true,
            offset_y: None,
            title: None,
            motion: None,
        });
        let titles: Vec<String> = crate::doc_view::items(bench.doc())
            .into_iter()
            .filter(|(_, item)| {
                crate::doc_view::kind(bench.doc(), item) == crate::doc_view::Kind::Text
            })
            .map(|(id, _)| id.to_string())
            .collect();
        assert_eq!(titles.len(), 1);
        assert!(!super::is_caption(bench.doc(), &titles[0]));
        assert!(!super::caption_jump(bench.doc(), Some(&titles[0]), None));
        // Two captions placed: one new caption lane, two titles on it.
        let cues = crate::srt::parse(
            "1\n00:00:01,000 --> 00:00:01,100\nOlá\nAção\n\n2\n00:00:02,000 --> 00:00:03,000\nFim\n",
        );
        let commands = super::srt_commands(
            cues,
            (0.35, 0.04),
            None,
            concat_doc::model::Motion::default(),
            true,
            super::WordHighlight::Travel,
            super::WordFx::Slide,
        );
        bench.apply(&Command::Batch { commands });
        let lanes = super::caption_lanes(bench.doc());
        assert_eq!(lanes.len(), 1);
        let captions: Vec<String> = crate::doc_view::on_lane(bench.doc(), lanes[0])
            .map(|(id, _)| id.to_string())
            .collect();
        assert_eq!(captions.len(), 2);
        assert_eq!(
            super::first_caption_on(bench.doc(), lanes[0]).as_deref(),
            Some(captions[0].as_str()),
            "the first caption is the earliest one"
        );
        for id in &captions {
            assert!(super::is_caption(bench.doc(), id));
            assert!(super::caption_jump(bench.doc(), Some(id), None));
        }
        // The same caption held: no jump again; the next caption: a jump.
        assert!(!super::caption_jump(
            bench.doc(),
            Some(&captions[0]),
            Some(&captions[0])
        ));
        assert!(super::caption_jump(
            bench.doc(),
            Some(&captions[1]),
            Some(&captions[0])
        ));
    }
}
