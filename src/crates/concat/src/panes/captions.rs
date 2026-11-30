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
use concat_doc::commands::{Command, Cue, WordTiming};
use concat_doc::model::{
    CaptionLook, Content, LaneId, Loop, Model, Motion, Move, Title, WipeDirection, WordFx,
    WordHighlight,
};
use concat_host::captions::{CAPTION_OFFSETS, CAPTION_SIZES, place_captions};

use crate::doc_view::{self, Kind};
use crate::srt;
use concat_speech::JobStage;
use concat_speech::transcribe::Segment;

use crate::host::{on_ui_in_project, spawn_long_in_project};
use crate::i18n::{t, tf};
use crate::panes::Msg;
use crate::panes::pace::{Pace, Stage, Timings};
use crate::panes::settings::installed;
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
    /// Asks for a SubRip file to read in.
    ImportSrt,
    /// The SubRip file chosen: its cues as captions.
    ImportSrtFrom(PathBuf),
    /// Asks where to write the captions as SubRip.
    ExportSrt,
    /// Where they go.
    ExportSrtTo(PathBuf),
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

/// The preview tile's fit, in characters: the study caption "Watch
/// this pop" (14 characters) the 58 px tile at 9 px was sized for.
/// A caption's opening words join with single spaces until the next
/// would pass it; at least the first word always shows, whole,
/// however long it is — never cut mid-word.
const PREVIEW_FIT_CHARS: usize = 14;

/// The study caption's words, the rows' fallback where there is no
/// real caption to show.
const SAMPLE_PREVIEW_WORDS: [&str; 3] = ["Watch", "this", "pop"];

/// The words the Animations tab's library rows preview with, and
/// whether they are the caption's own: the selected caption's words
/// when a caption is selected, else the first caption's on the first
/// caption lane — the lane whose look the tab already shows, so the
/// words and the motion the rows preview belong to the same caption.
/// A long caption previews its opening words only, up to
/// [`PREVIEW_FIT_CHARS`]. No caption on the lane yet, or an empty
/// one, falls back to [`SAMPLE_PREVIEW_WORDS`], and says so
/// (`false`) — sample words, never passed off as the caption's own.
pub(crate) fn preview_words(doc: &Model, sole: Option<&str>) -> (Vec<String>, bool) {
    let id = sole
        .filter(|id| is_caption(doc, id))
        .map(str::to_owned)
        .or_else(|| {
            caption_lanes(doc)
                .into_iter()
                .next()
                .and_then(|lane| first_caption_on(doc, lane))
        });
    let text = id
        .as_deref()
        .and_then(|id| doc_view::item_by(doc, id))
        .and_then(doc_view::title)
        .map(|title| title.content.as_str())
        .unwrap_or("");
    let mut words: Vec<String> = Vec::new();
    let mut len = 0usize;
    for word in text.split_whitespace() {
        let add = word.chars().count() + usize::from(!words.is_empty());
        if !words.is_empty() && len + add > PREVIEW_FIT_CHARS {
            break;
        }
        len += add;
        words.push(word.to_owned());
    }
    if words.is_empty() {
        (
            SAMPLE_PREVIEW_WORDS
                .iter()
                .map(|word| (*word).to_owned())
                .collect(),
            false,
        )
    } else {
        (words, true)
    }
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
                    Err(Halt::Failed(error)) => {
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
        }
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
            size: 1,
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
        let Some((model, megabytes)) = installed(&studio.settings.transcribers)
            .get(self.model)
            .map(|model| (model.id.clone(), model.megabytes))
        else {
            self.message = t("captions.downloadTranscriberModelFirst");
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
            stage: match self.pace.stage() {
                Some(Stage::Loading) => t("captions.loadingTheModel"),
                Some(Stage::Working) => t("captions.transcribing"),
                _ => t("captions.readingTheSound"),
            }
            .into(),
            ready: !installed(&studio.settings.transcribers).is_empty(),
            message: self.message.as_str().into(),
        }
    }
}

/// English, as the language list names it.
const ENGLISH: &str = "English";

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
/// changes something. 240 entries: the 110 that were there, plus six
/// on the new Bounce, Elastic, Stomp, Drift and Shimmer primitives,
/// plus Flip Down on the new FlipVertical move, plus 101 CapCut-port
/// In / Out / Loop DIRECT entries (Build #10, Stream A), plus
/// Backspace Out and Quick Erase on the reversed reveal gate, plus
/// seven Wipe entries on the spatial gate, plus 2 Plus 1 on the
/// grouped reveal, plus Interlace Slide and Cross Combo on the
/// alternating slide, plus ten Wave entries on the travelling wave.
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
