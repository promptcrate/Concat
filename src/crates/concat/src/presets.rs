// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Text presets: a title's look, named, that the library's Text page
//! offers as a card. Presets are data, never code: the built-in ones are
//! folders under concat's text-presets/, embedded in the binary in the
//! same form a user's take, and their names are their authors' own and
//! are not translated. A folder of TOML files beside the app's settings
//! adds more, and a preset shared between people travels as a folder with
//! its font inside.
//!
//! A preset file, `text-presets/<anything>.toml` or
//! `text-presets/<anything>/preset.toml` under the config directory:
//!
//! ```toml
//! id = "studio.big-red"        # unique for ever: project files store it
//! name = "Big Red"
//! font = "BigRed.ttf"          # optional: a file beside this one
//! offsetY = 0.3                # optional: a frame-height fraction from centre
//! language = "Latin"           # optional: the writing it is for; Latin when absent
//! order = 10                   # optional: where it sorts; absent sorts last, by name
//! sample = "Watch this"      # optional: what its card draws; see TextPreset::sample
//!
//! [style]                      # any of a title's fields; the rest default
//! fontFamily = "Big Red"
//! fontSize = 0.1
//! fontWeight = 700
//! color = "#ff0000"
//! strokeColor = "#000000"
//! strokeWidth = 0.01
//! align = "center"
//!
//! [[style.runs]]               # optional: some words in a look of their own,
//! start = 0                    # counted in characters of `content`
//! end = 3
//! color = "#ffd400"            # and any of fontWeight, italic, underline,
//!                              # strikethrough, fontScale, strokeColor
//!
//! [animation]                  # optional: how captions in this look move,
//!                              # as inline tables; absent is still
//! enter = { move = "pop", seconds = 0.25 }   # how a caption comes on
//! exit = { move = "fade", seconds = 0.3 }    # how it goes off
//! cycle = { loop = "pulse", seconds = 1.0, amount = 1.0 }
//!                              # what it does all along; amount 0 to 2
//!
//! reveal = true                # optional: captions in this look reveal
//!                              # word by word, through the caption-reveal
//!                              # effect keyed evenly across each caption;
//!                              # absent is all at once
//!
//! highlight = "travel"         # optional: how the spoken word is
//!                              # emphasised - "off", "travel" or "fill";
//! word_fx = "slide"            # optional: what each word does as it
//!                              # arrives - "none", "soft", "pop" or
//!                              # "slide". Absent, or a name the engine
//!                              # does not know, falls back to the look's
//!                              # id: karaoke fills, highlight travels,
//!                              # other revealing looks slide in.
//!
//! A move's name is one the engine knows — `pop`, `drop`, `fade`,
//! `slide-up`, `zoom-in`, `spin` and the rest of
//! [`concat_core::motion::Move::ALL`]; a loop's is one of
//! [`concat_core::motion::Cycle::ALL`] — `pulse`, `float`, `breathe` and
//! the rest. A name the engine does not know drops only that entry, never
//! the preset. Seconds are held to 0.05–5.0, amount to 0–2.
//! ```
//!
//! The font is installed when the preset is first used, not when it is
//! read: copied once into the app's own `fonts/` folder if it is not there
//! already, and registered on the project so the title painter finds it.
//! A preset used on two machines therefore renders the same on both, and
//! a project carries the font's path the way it carries any font added by
//! hand.

use std::path::{Path, PathBuf};

use concat_core::motion::{Cycle as CoreCycle, Move as CoreMove};
use concat_doc::model::{
    Color, Loop, Motion, Move, TextAlign, TextCase, TextRun, Title, WordFx, WordHighlight,
};
use concat_doc::{Tick, TickLen};
use concat_host::AppDirs;
use serde::Deserialize;

use crate::doc_view;

/// One look a title can be given.
pub struct TextPreset {
    /// Stable for ever; "default" is the plain title.
    pub id: String,
    pub name: String,
    /// The look, with `content` as the words the card places.
    pub style: Title,
    /// Where the title sits, as a frame-height fraction from the centre,
    /// when the preset has an opinion - a lower third does.
    pub offset_y: Option<f64>,
    /// A font file the preset brings with it, resolved to a path.
    pub font: Option<PathBuf>,
    /// The writing its face is made for, as the font libraries name it:
    /// "Latin", "Japanese", "Hebrew". What the library filters and sorts
    /// presets by; a preset file that says nothing is Latin.
    pub language: String,
    /// What its card draws in the look: the file's `sample`, else the
    /// first words of its own `content` for Latin — a card shows real
    /// words, never the typographic "Aa" — and the first two characters
    /// of its words for any other writing, so a Japanese card shows
    /// Japanese. Where the preset carries no words at all, the study
    /// caption "Watch this pop".
    pub sample: String,
    /// How captions in this look move: the entrance, exit and loop every
    /// caption placed in it takes. None is still.
    pub animation: Option<Motion>,
    /// Whether captions in this look reveal word by word, through the
    /// caption-reveal effect keyed evenly across each caption: an even
    /// split, not timed to the spoken words. False is all at once.
    pub reveal: bool,
    /// How the word being spoken is emphasised while a caption in this
    /// look plays: from the file's `highlight` key where it names one
    /// the engine knows, else from the preset's id - karaoke fills,
    /// highlight travels, other revealing looks slide in.
    pub highlight: WordHighlight,
    /// What each word does as it arrives, in the caption-reveal shader:
    /// from the file's `word_fx` key where it names one the engine
    /// knows, else from the preset's id, with `highlight`.
    pub word_fx: WordFx,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PresetFile {
    id: String,
    name: String,
    #[serde(default)]
    font: Option<String>,
    #[serde(default)]
    offset_y: Option<f64>,
    #[serde(default)]
    language: Option<String>,
    /// Where it sorts among its neighbours; absent sorts last, by name.
    #[serde(default)]
    order: Option<i64>,
    /// What the card draws; see [`TextPreset::sample`].
    #[serde(default)]
    sample: Option<String>,
    #[serde(default)]
    style: PresetStyle,
    /// How captions in this look move; see the module docs.
    #[serde(default)]
    animation: Option<PresetAnimation>,
    /// Whether captions in this look reveal word by word; see the module
    /// docs. Absent is all at once.
    #[serde(default)]
    reveal: bool,
    /// How the spoken word is emphasised, as the file writes it:
    /// "off", "travel" or "fill". Absent, or a name the engine does not
    /// know, falls back to the id mapping (see `word_behaviour`).
    #[serde(default)]
    highlight: Option<String>,
    /// What each word does as it arrives, as the file writes it:
    /// "none", "soft", "pop" or "slide". Absent, or a name the engine
    /// does not know, falls back to the id mapping with `highlight`.
    /// The alias is load-bearing: the struct's `camelCase` rename would
    /// otherwise read this key only as `wordFx`, and every shipped file
    /// writes `word_fx` — without it the key is silently ignored and
    /// the id mapping wins (caught by the preset harness, 2026-11-30).
    #[serde(default, alias = "word_fx")]
    word_fx: Option<String>,
}

/// A title's fields, every one optional, laid over the default style.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PresetStyle {
    content: Option<String>,
    font_family: Option<String>,
    font_size: Option<f64>,
    font_weight: Option<f64>,
    italic: Option<bool>,
    text_case: Option<PresetCase>,
    underline: Option<bool>,
    strikethrough: Option<bool>,
    color: Option<String>,
    align: Option<String>,
    opacity: Option<f64>,
    stroke_width: Option<f64>,
    stroke_color: Option<String>,
    shadow: Option<bool>,
    background: Option<String>,
    background_radius: Option<f64>,
    background_padding_x: Option<f64>,
    background_padding_y: Option<f64>,
    line_height: Option<f64>,
    tracking: Option<f64>,
    max_width: Option<f64>,
    max_height: Option<f64>,
    /// Some of the words in a look of their own; see `Title::runs`.
    runs: Option<Vec<PresetRun>>,
}

/// How a preset cases its words, as a preset file names it.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
enum PresetCase {
    Upper,
    Lower,
    Sentence,
    Original,
}

impl From<PresetCase> for TextCase {
    fn from(case: PresetCase) -> TextCase {
        match case {
            PresetCase::Upper => TextCase::Upper,
            PresetCase::Lower => TextCase::Lower,
            PresetCase::Sentence => TextCase::Sentence,
            PresetCase::Original => TextCase::Original,
        }
    }
}

/// Some of a preset's words in a look of their own, as a preset file
/// writes it: where, counted in characters, and any of the run's fields.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PresetRun {
    start: u32,
    end: u32,
    color: Option<String>,
    font_scale: Option<f64>,
    font_weight: Option<f64>,
    italic: Option<bool>,
    underline: Option<bool>,
    strikethrough: Option<bool>,
    stroke_color: Option<String>,
}

impl PresetRun {
    fn run(self) -> TextRun {
        let colour = |text: Option<String>| text.as_deref().and_then(doc_view::parse_hex);
        TextRun {
            start: self.start,
            end: self.end,
            color: colour(self.color),
            font_scale: self.font_scale.map(|scale| scale.clamp(0.1, 10.0)),
            font_weight: self.font_weight.map(|weight| weight.clamp(100.0, 900.0)),
            italic: self.italic,
            underline: self.underline,
            strikethrough: self.strikethrough,
            stroke_color: colour(self.stroke_color),
        }
    }
}

/// How a preset moves its captions, as its file writes it: inline
/// tables under `[animation]` — `enter = { move = "pop", seconds = 0.25 }`,
/// `exit` the same, `cycle = { loop = "pulse", seconds = 1.0, amount = 1.0 }`.
/// Every entry optional; seconds and amount have their own defaults.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PresetAnimation {
    enter: Option<PresetMove>,
    exit: Option<PresetMove>,
    cycle: Option<PresetCycle>,
}

/// An entrance or an exit, as a preset file writes it.
#[derive(Deserialize)]
struct PresetMove {
    /// The move's name: `pop`, `fade`, `slide-up`, ...
    #[serde(rename = "move")]
    name: String,
    /// Seconds it takes; held to 0.05–5.0.
    #[serde(default = "default_move_seconds")]
    seconds: f64,
}

fn default_move_seconds() -> f64 {
    0.5
}

/// A loop, as a preset file writes it.
#[derive(Deserialize)]
struct PresetCycle {
    /// The loop's name: `pulse`, `float`, `breathe`, ...
    #[serde(rename = "loop")]
    name: String,
    /// Seconds a lap takes; held to 0.05–5.0.
    #[serde(default = "default_cycle_seconds")]
    seconds: f64,
    /// How much of it, 1 as designed; held to 0–2.
    #[serde(default = "default_cycle_amount")]
    amount: f64,
}

fn default_cycle_seconds() -> f64 {
    1.0
}

fn default_cycle_amount() -> f64 {
    1.0
}

impl PresetAnimation {
    /// The motion this animation spells, or none when it spells nothing
    /// the engine knows: a name the engine does not know drops only that
    /// entry, never the preset, and an animation with nothing left in it
    /// is no animation at all, so `Some` here always moves.
    fn motion(self) -> Option<Motion> {
        let len = |seconds: f64| {
            Tick::from_display_seconds(seconds.clamp(0.05, 5.0))
                .and_then(|tick| TickLen::try_from(tick.get()).ok())
                .unwrap_or(TickLen::ONE)
        };
        let moving = |entry: PresetMove| {
            CoreMove::parse(&entry.name).map(|kind| Move {
                name: kind.name().to_owned(),
                len: len(entry.seconds),
            })
        };
        let motion = Motion {
            enter: self.enter.and_then(&moving),
            exit: self.exit.and_then(&moving),
            repeat: self.cycle.and_then(|entry| {
                CoreCycle::parse(&entry.name).map(|kind| Loop {
                    name: kind.name().to_owned(),
                    lap: len(entry.seconds),
                    amount: entry.amount.clamp(0.0, 2.0),
                })
            }),
        };
        (motion != Motion::default()).then_some(motion)
    }
}

/// The `highlight` a file's word names, or none when it names nothing
/// the engine knows: "off", "travel", "fill" (case-insensitive).
fn parse_highlight(text: &str) -> Option<WordHighlight> {
    match text.trim().to_ascii_lowercase().as_str() {
        "off" => Some(WordHighlight::Off),
        "travel" => Some(WordHighlight::Travel),
        "fill" => Some(WordHighlight::Fill),
        _ => None,
    }
}

/// The `word_fx` a file's word names, or none when it names nothing the
/// engine knows: "none", "soft", "pop", "slide" (case-insensitive).
fn parse_word_fx(text: &str) -> Option<WordFx> {
    match text.trim().to_ascii_lowercase().as_str() {
        "none" => Some(WordFx::None),
        "soft" => Some(WordFx::Soft),
        "pop" => Some(WordFx::Pop),
        "slide" => Some(WordFx::Slide),
        _ => None,
    }
}

/// The read-along behaviour a revealing preset brings, by its id: the
/// same rule `preset_word_behaviour` in `panes/captions.rs` spells for
/// presets that carry no `highlight`/`word_fx` keys of their own.
/// Karaoke presets fill and stay lit, highlight presets let the
/// emphasis travel, and other revealing presets slide their words in
/// as they are spoken. A preset without reveal brings none of it.
/// Kept here, rather than calling across to the captions pane, so the
/// preset module stays the one place a preset file is read.
fn word_behaviour(id: &str, reveal: bool) -> (WordHighlight, WordFx) {
    if !reveal {
        return (WordHighlight::Off, WordFx::None);
    }
    if id.contains("karaoke") {
        (WordHighlight::Fill, WordFx::Pop)
    } else if id.contains("highlight") {
        (WordHighlight::Travel, WordFx::Pop)
    } else {
        (WordHighlight::Travel, WordFx::Slide)
    }
}

/// Runs as a title keeps them: in order, each inside the words and after
/// the one before it, none empty. A run that starts inside the one before
/// starts where that one ends.
pub fn tidy_runs(mut runs: Vec<TextRun>, words: &str) -> Vec<TextRun> {
    let length = u32::try_from(words.chars().count()).unwrap_or(u32::MAX);
    runs.sort_by_key(|run| (run.start, run.end));
    let mut tidy: Vec<TextRun> = Vec::with_capacity(runs.len());
    for mut run in runs {
        let floor = tidy.last().map_or(0, |before| before.end);
        run.start = run.start.max(floor).min(length);
        run.end = run.end.min(length);
        if run.end > run.start {
            tidy.push(run);
        }
    }
    tidy
}

impl PresetStyle {
    fn over(self, name: &str) -> Title {
        let base = Title::default();
        let colour = |text: Option<String>, fallback: Color| {
            text.as_deref()
                .and_then(doc_view::parse_hex)
                .unwrap_or(fallback)
        };
        let content = self.content.unwrap_or_else(|| name.to_owned());
        let runs = self
            .runs
            .unwrap_or_default()
            .into_iter()
            .map(PresetRun::run)
            .collect();
        Title {
            runs: tidy_runs(runs, &content),
            content,
            font_family: self
                .font_family
                .unwrap_or_else(|| "Hanken Grotesk".to_owned()),
            font_size: self.font_size.unwrap_or(base.font_size).clamp(0.005, 1.0),
            font_weight: self
                .font_weight
                .unwrap_or(base.font_weight)
                .clamp(100.0, 900.0),
            italic: self.italic.unwrap_or(false),
            case: self.text_case.map_or(TextCase::Original, TextCase::from),
            underline: self.underline.unwrap_or(false),
            strikethrough: self.strikethrough.unwrap_or(false),
            color: colour(self.color, base.color),
            align: match self.align.as_deref() {
                Some("left") => TextAlign::Left,
                Some("right") => TextAlign::Right,
                _ => TextAlign::Center,
            },
            opacity: self.opacity.unwrap_or(1.0).clamp(0.0, 1.0),
            stroke_width: self.stroke_width.unwrap_or(0.0).max(0.0),
            stroke_color: colour(self.stroke_color, base.stroke_color),
            shadow: self.shadow.unwrap_or(true),
            plate: self.background.as_deref().and_then(doc_view::parse_hex),
            plate_radius: self.background_radius.unwrap_or(base.plate_radius).max(0.0),
            plate_padding_x: self
                .background_padding_x
                .unwrap_or(base.plate_padding_x)
                .max(0.0),
            plate_padding_y: self
                .background_padding_y
                .unwrap_or(base.plate_padding_y)
                .max(0.0),
            line_height: self.line_height.unwrap_or(base.line_height).max(0.5),
            tracking: self.tracking.unwrap_or(0.0),
            max_width: self.max_width.unwrap_or(0.0).max(0.0),
            max_height: self.max_height.unwrap_or(0.0).max(0.0),
            // A preset carries no per-word times; a caption in its look
            // keeps none, and its reveal keys evenly.
            word_timings: Vec::new(),
        }
    }
}

/// Where the user's presets live.
pub fn dir(dirs: &AppDirs) -> PathBuf {
    dirs.config.join("text-presets")
}

/// The caption styles ship: twenty-eight looks a caption lane can
/// take — eight in the consumer-editor set and six in the
/// word-highlight set, plus the fourteen Pass-8 styles (Build #13,
/// Stream A) — each one carrying the animation its look moves with,
/// or none where the look is still by design (see
/// CAPCUT-REDESIGN-NOTES.md). The Pass-8 styles carry no `runs`:
/// a caption lane's look strips them, so a style that needs one
/// would not survive being picked. The Styles grid shows exactly
/// these, in the library's order — not the whole 660-preset shelf.
pub const CAPTION_STYLE_IDS: [&str; 28] = [
    "concat.karaoke-pop",
    "concat.word-pop",
    "concat.bounce",
    "concat.typewriter",
    "concat.neon-glow",
    "concat.highlight",
    "concat.bold-pop",
    "concat.wave",
    "concat.hormozi-pill",
    "concat.mrbeast-bold",
    "concat.karaoke-highlight",
    "concat.keyword-colour",
    "concat.clean-minimal",
    "concat.emphasis-supersize",
    "concat.caption-white-on-black",
    "concat.caption-black-on-white",
    "concat.caption-black-white-stroke",
    "concat.caption-white-black-stroke",
    "concat.caption-white-on-purple",
    "concat.caption-black-on-yellow",
    "concat.caption-blue-light-outline",
    "concat.caption-black-white-outline",
    "concat.caption-mint-on-black",
    "concat.caption-pink-white-outline",
    "concat.caption-black-green-stroke",
    "concat.caption-orange-yellow-outline",
    "concat.caption-black-yellow-stroke",
    "concat.caption-sky-white-outline",
];

/// Whether a preset id is one of the 28 caption looks the Styles grid
/// shows.
pub fn is_caption_style(id: &str) -> bool {
    CAPTION_STYLE_IDS.contains(&id)
}

/// The presets that ship with the app: the files under text-presets/,
/// embedded at build time (see build.rs), read exactly as a user's are.
/// In the order their files ask for, then by name.
pub fn builtin() -> Vec<TextPreset> {
    mod embedded {
        include!(concat!(env!("OUT_DIR"), "/text_presets.rs"));
    }
    let mut presets: Vec<(i64, TextPreset)> = embedded::BUILTIN
        .iter()
        .filter_map(|text| parse(text, None))
        .collect();
    presets.sort_by(|(a_order, a), (b_order, b)| {
        a_order.cmp(b_order).then_with(|| a.name.cmp(&b.name))
    });
    presets.into_iter().map(|(_, preset)| preset).collect()
}

/// The presets in the user's folder. A file that does not parse is
/// skipped: one broken preset should not empty the page.
pub fn user(dirs: &AppDirs) -> Vec<TextPreset> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir(dirs)) else {
        return found;
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter_map(|path| {
            if path.is_dir() {
                let inner = path.join("preset.toml");
                inner.is_file().then_some(inner)
            } else {
                (path.extension().and_then(|e| e.to_str()) == Some("toml")).then_some(path)
            }
        })
        .collect();
    paths.sort();
    for path in paths {
        if let Some(preset) = read(&path) {
            found.push(preset);
        }
    }
    found
}

fn read(path: &Path) -> Option<TextPreset> {
    let text = std::fs::read_to_string(path).ok()?;
    parse(&text, path.parent()).map(|(_, preset)| preset)
}

/// One preset file's text, and where it sorts. `folder` is where a font
/// it names is looked for; a built-in preset has none and brings no font.
fn parse(text: &str, folder: Option<&Path>) -> Option<(i64, TextPreset)> {
    let file: PresetFile = toml::from_str(text).ok()?;
    let id = file.id.trim().to_owned();
    if id.is_empty() {
        return None;
    }
    let font = file
        .font
        .filter(|name| !name.trim().is_empty())
        .and_then(|name| folder.map(|folder| folder.join(name.trim())));
    let order = file.order.unwrap_or(i64::MAX);
    let language = file
        .language
        .map(|language| language.trim().to_owned())
        .filter(|language| !language.is_empty())
        .unwrap_or_else(|| "Latin".to_owned());
    let style = file.style.over(&file.name);
    let animation = file.animation.and_then(PresetAnimation::motion);
    // The file's own word behaviour where it names both halves; one
    // half unknown, or both absent, falls back to the id mapping, so
    // every preset shipped before these keys existed keeps the
    // behaviour its id already promised.
    let (highlight, word_fx) = match (
        file.highlight.as_deref().and_then(parse_highlight),
        file.word_fx.as_deref().and_then(parse_word_fx),
    ) {
        (Some(highlight), Some(word_fx)) => (highlight, word_fx),
        _ => word_behaviour(&id, file.reveal),
    };
    let sample = file
        .sample
        .map(|sample| sample.trim().to_owned())
        .filter(|sample| !sample.is_empty())
        .unwrap_or_else(|| {
            if language.eq_ignore_ascii_case("latin") {
                // Real words, never "Aa": the preset's own first words,
                // else the study caption the caption rows already use.
                let words: Vec<&str> = style.content.split_whitespace().take(2).collect();
                if words.is_empty() {
                    "Watch this pop".to_owned()
                } else {
                    words.join(" ")
                }
            } else {
                style
                    .content
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .take(2)
                    .collect()
            }
        });
    Some((
        order,
        TextPreset {
            name: if file.name.trim().is_empty() {
                id.clone()
            } else {
                file.name.trim().to_owned()
            },
            id,
            style,
            offset_y: file.offset_y,
            font,
            language,
            sample,
            animation,
            reveal: file.reveal,
            highlight,
            word_fx,
        },
    ))
}

/// Every preset the page offers: the built-in ones, then the user's. A
/// user preset with a built-in id replaces it, which is how a look can be
/// overridden without a second card for it.
pub fn all(dirs: &AppDirs) -> Vec<TextPreset> {
    let mut presets = builtin();
    for preset in user(dirs) {
        match presets.iter().position(|held| held.id == preset.id) {
            Some(index) => presets[index] = preset,
            None => presets.push(preset),
        }
    }
    presets
}

/// Where the app keeps fonts: the ones presets brought, and the ones the
/// user imported from the Text inspector. A font here outlives the project
/// it was imported into - it is offered to every title, and registered on
/// a project the moment a title in it is set in the face.
pub fn fonts_dir(dirs: &AppDirs) -> PathBuf {
    dirs.config.join("fonts")
}

/// Copies a font file into [`fonts_dir`], unless one of that name is there
/// already, and says where it landed. None when it cannot be copied.
pub fn install_font_file(dirs: &AppDirs, source: &Path) -> Option<PathBuf> {
    let name = source.file_name()?;
    let fonts = fonts_dir(dirs);
    let installed = fonts.join(name);
    if !installed.is_file() {
        std::fs::create_dir_all(&fonts).ok()?;
        std::fs::copy(source, &installed).ok()?;
    }
    Some(installed)
}

/// Every family in [`fonts_dir`], with the file that carries it: what the
/// font picker offers beyond the bundled face and the system's, in the
/// order the files are found. A file that is not a font is passed over.
pub fn installed_fonts(dirs: &AppDirs) -> Vec<(String, String)> {
    let Ok(entries) = std::fs::read_dir(fonts_dir(dirs)) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    paths.sort();
    let mut out = Vec::new();
    for path in paths {
        let file = path.to_string_lossy().into_owned();
        for family in concat_text::families_in(&path) {
            out.push((family, file.clone()));
        }
    }
    out
}

/// Puts the preset's font where the app keeps fonts, if it is not there
/// already, and says how to register it: the family the style names and
/// the installed file. None for a preset that brings no font, or whose
/// file cannot be read.
pub fn install_font(dirs: &AppDirs, preset: &TextPreset) -> Option<(String, String)> {
    let source = preset.font.as_ref().filter(|path| path.is_file())?;
    let installed = install_font_file(dirs, source)?;
    let family = preset.style.font_family.trim().trim_matches('"').to_owned();
    if family.is_empty() {
        return None;
    }
    Some((family, installed.to_string_lossy().into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_ids_are_unique_and_the_plain_title_is_first() {
        let presets = builtin();
        assert_eq!(presets[0].id, "default");
        for (index, preset) in presets.iter().enumerate() {
            assert!(
                !presets[..index].iter().any(|held| held.id == preset.id),
                "{} twice",
                preset.id
            );
        }
    }

    /// The 28 caption looks all ship, and the fourteen Pass-8 styles
    /// carry no `runs` and sample CapCut's word "Text".
    #[test]
    fn the_caption_styles_ship() {
        assert_eq!(CAPTION_STYLE_IDS.len(), 28);
        let presets = builtin();
        let ids: Vec<&str> = presets.iter().map(|preset| preset.id.as_str()).collect();
        for id in CAPTION_STYLE_IDS {
            assert!(ids.contains(&id), "{id} is missing");
        }
        // The Pass-8 styles are the second half of the list.
        for id in CAPTION_STYLE_IDS[14..].iter().copied() {
            let preset = presets
                .iter()
                .find(|preset| preset.id == id)
                .unwrap_or_else(|| panic!("{id} is missing"));
            assert!(
                preset.style.runs.is_empty(),
                "{id} carries runs a caption lane strips"
            );
            assert_eq!(preset.sample, "Text", "{id} samples CapCut's word");
        }
    }

    /// A file under text-presets/ that does not parse would be skipped
    /// without a word, and its card would simply be missing.
    #[test]
    fn every_shipped_preset_file_parses() {
        mod embedded {
            include!(concat!(env!("OUT_DIR"), "/text_presets.rs"));
        }
        for text in embedded::BUILTIN {
            assert!(parse(text, None).is_some(), "does not parse:\n{text}");
        }
        assert_eq!(builtin().len(), embedded::BUILTIN.len());
    }

    /// Every built-in preset's words are drawn in the face it names, from
    /// the faces the app carries alone: a language preset whose letters
    /// came from a fallback, or were boxes on a machine without the
    /// script, would not be the look its card shows (#675).
    #[test]
    fn every_built_in_preset_is_drawn_in_its_own_face() {
        let fonts = concat_text::Fonts::bundled();
        // The check sees a gap where there is one: Abril Fatface is Latin.
        assert_eq!(fonts.missing("Abril Fatface", 400, "Ж"), vec!['Ж']);
        let mut wrong = Vec::new();
        for preset in builtin() {
            let style = &preset.style;
            let missing = fonts.missing(
                &style.font_family,
                style.font_weight.round() as u16,
                &style.content,
            );
            if !missing.is_empty() {
                wrong.push(format!(
                    "{} ({} {}): {missing:?}",
                    preset.id, style.font_family, style.font_weight
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "letters their face lacks:\n{}",
            wrong.join("\n")
        );
    }

    #[test]
    fn a_partial_style_lays_over_the_default() {
        let file: PresetFile = toml::from_str(
            r##"
            id = "t.red"
            name = "Red"
            offsetY = 0.3
            [style]
            color = "#ff0000"
            align = "left"
            "##,
        )
        .expect("parses");
        let style = file.style.over(&file.name);
        assert_eq!(style.color, Color::rgb(255, 0, 0));
        assert_eq!(style.align, TextAlign::Left);
        assert_eq!(style.content, "Red");
        assert_eq!(style.font_weight, Title::default().font_weight);
        assert_eq!(style.plate, None);
        assert_eq!(file.offset_y, Some(0.3));
        assert!(style.runs.is_empty());
    }

    /// A preset can give some of its words a look of their own, written
    /// as a table per run; one that runs past the words is held to them.
    #[test]
    fn a_preset_carries_its_styled_words() {
        let file: PresetFile = toml::from_str(
            r##"
            id = "t.breaking"
            name = "Breaking"
            [style]
            content = "BREAKING news"
            [[style.runs]]
            start = 0
            end = 8
            color = "#ff0000"
            fontWeight = 900
            [[style.runs]]
            start = 9
            end = 99
            italic = true
            "##,
        )
        .expect("parses");
        let style = file.style.over(&file.name);
        assert_eq!(style.runs.len(), 2);
        assert_eq!(style.runs[0].color, Some(Color::rgb(255, 0, 0)));
        assert_eq!(style.runs[0].font_weight, Some(900.0));
        assert_eq!((style.runs[1].start, style.runs[1].end), (9, 13));
    }

    /// Runs written out of order, on top of each other or empty come out
    /// in order, apart, and each with something in it.
    #[test]
    fn runs_are_tidied_into_order() {
        let run = |start, end| TextRun {
            start,
            end,
            ..TextRun::default()
        };
        let tidy = tidy_runs(
            vec![run(4, 8), run(0, 6), run(3, 3), run(9, 20)],
            "0123456789",
        );
        let spans: Vec<(u32, u32)> = tidy.iter().map(|run| (run.start, run.end)).collect();
        assert_eq!(spans, vec![(0, 6), (6, 8), (9, 10)]);
    }

    /// A plate's colour is read from the file, alpha and all.
    #[test]
    fn a_preset_background_is_the_plate() {
        let file: PresetFile = toml::from_str(
            r##"
            id = "t.plate"
            name = "Plate"
            [style]
            background = "#0d1117e6"
            textCase = "upper"
            "##,
        )
        .expect("parses");
        let style = file.style.over(&file.name);
        assert_eq!(
            style.plate,
            Some(Color {
                r: 0x0d,
                g: 0x11,
                b: 0x17,
                a: 0xe6
            })
        );
        assert_eq!(style.case, TextCase::Upper);
    }

    fn secs(len: TickLen) -> f64 {
        concat_doc::TickDur::from(len).display_seconds()
    }

    /// An `[animation]` table parses to the motion its captions take:
    /// the move's name and how long it lasts, and the loop with its lap
    /// and amount.
    #[test]
    fn an_animation_table_parses_to_its_moves() {
        let (_, preset) = parse(
            r##"
            id = "t.animated"
            name = "Animated"
            [animation]
            enter = { move = "pop", seconds = 0.25 }
            exit = { move = "fade", seconds = 0.3 }
            cycle = { loop = "pulse", seconds = 1.0, amount = 1.0 }
            "##,
            None,
        )
        .expect("parses");
        let motion = preset.animation.expect("moves");
        let enter = motion.enter.expect("an entrance");
        assert_eq!(enter.name, "pop");
        assert_eq!(secs(enter.len), 0.25);
        let exit = motion.exit.expect("an exit");
        assert_eq!(exit.name, "fade");
        assert_eq!(secs(exit.len), 0.3);
        let repeat = motion.repeat.expect("a loop");
        assert_eq!(repeat.name, "pulse");
        assert_eq!(secs(repeat.lap), 1.0);
        assert_eq!(repeat.amount, 1.0);
    }

    /// A `reveal = true` key marks a preset's captions as word by word;
    /// absent is all at once.
    #[test]
    fn a_reveal_key_marks_a_preset_word_by_word() {
        let (_, revealing) = parse(
            r##"
            id = "t.revealing"
            name = "Revealing"
            reveal = true
            "##,
            None,
        )
        .expect("parses");
        assert!(revealing.reveal);
        let (_, plain) = parse(
            r##"
            id = "t.plain"
            name = "Plain"
            "##,
            None,
        )
        .expect("parses");
        assert!(!plain.reveal);
    }

    /// A move name the engine does not know drops only that entry: the
    /// preset still parses, and the move it does know still lands.
    #[test]
    fn an_unknown_move_name_drops_only_that_entry() {
        let (_, preset) = parse(
            r##"
            id = "t.unknown"
            name = "Unknown"
            [animation]
            enter = { move = "wobble", seconds = 0.25 }
            exit = { move = "fade", seconds = 0.3 }
            "##,
            None,
        )
        .expect("parses");
        let motion = preset.animation.expect("the known exit still moves");
        assert!(motion.enter.is_none(), "the unknown entrance is dropped");
        assert_eq!(motion.exit.as_ref().map(|m| m.name.as_str()), Some("fade"));
        // Nothing known at all is no animation, not an empty one.
        let (_, still) = parse(
            r##"
            id = "t.still"
            name = "Still"
            [animation]
            enter = { move = "wobble", seconds = 0.25 }
            "##,
            None,
        )
        .expect("parses");
        assert!(still.animation.is_none(), "an empty motion is none");
    }

    /// A loop parses with its amount held to 0–2 and its lap held to
    /// 0.05–5.0 seconds.
    #[test]
    fn a_cycle_parses_with_its_amount_clamped() {
        let (_, preset) = parse(
            r##"
            id = "t.cycle"
            name = "Cycle"
            [animation]
            cycle = { loop = "breathe", seconds = 99.0, amount = 5.0 }
            "##,
            None,
        )
        .expect("parses");
        let repeat = preset.animation.expect("moves").repeat.expect("a loop");
        assert_eq!(repeat.name, "breathe");
        assert_eq!(secs(repeat.lap), 5.0);
        assert_eq!(repeat.amount, 2.0);
    }

    /// `highlight` / `word_fx` keys in the file spell the preset's own
    /// read-along behaviour, instead of the id mapping.
    #[test]
    fn word_keys_in_the_file_spell_the_behaviour() {
        let (_, preset) = parse(
            r##"
            id = "t.plain-words"
            name = "Plain Words"
            reveal = true
            highlight = "travel"
            word_fx = "soft"
            "##,
            None,
        )
        .expect("parses");
        assert_eq!(preset.highlight, WordHighlight::Travel);
        assert_eq!(preset.word_fx, WordFx::Soft);
        // A fill that stays lit, spelled the same way.
        let (_, fill) = parse(
            r##"
            id = "t.fill-words"
            name = "Fill Words"
            reveal = true
            highlight = "fill"
            word_fx = "pop"
            "##,
            None,
        )
        .expect("parses");
        assert_eq!(fill.highlight, WordHighlight::Fill);
        assert_eq!(fill.word_fx, WordFx::Pop);
    }

    /// A file with no word keys keeps the behaviour its id promises:
    /// karaoke fills, highlight travels, other revealing looks slide
    /// in, and a still look brings none of it.
    #[test]
    fn missing_word_keys_fall_back_to_the_id_mapping() {
        let (_, karaoke) =
            parse("id = \"t.karaoke-x\"\nname = \"K\"\nreveal = true\n", None).expect("parses");
        assert_eq!(karaoke.highlight, WordHighlight::Fill);
        assert_eq!(karaoke.word_fx, WordFx::Pop);
        let (_, highlight) = parse(
            "id = \"t.highlight-x\"\nname = \"H\"\nreveal = true\n",
            None,
        )
        .expect("parses");
        assert_eq!(highlight.highlight, WordHighlight::Travel);
        assert_eq!(highlight.word_fx, WordFx::Pop);
        let (_, other) =
            parse("id = \"t.other\"\nname = \"O\"\nreveal = true\n", None).expect("parses");
        assert_eq!(other.highlight, WordHighlight::Travel);
        assert_eq!(other.word_fx, WordFx::Slide);
        let (_, still) = parse("id = \"t.still\"\nname = \"S\"\n", None).expect("parses");
        assert_eq!(still.highlight, WordHighlight::Off);
        assert_eq!(still.word_fx, WordFx::None);
    }

    /// A word the engine does not know falls back to the id mapping,
    /// the same way an unknown move name drops only that entry.
    #[test]
    fn an_unknown_word_key_falls_back_to_the_id_mapping() {
        let (_, preset) = parse(
            r##"
            id = "t.karaoke-y"
            name = "K"
            reveal = true
            highlight = "green"
            word_fx = "sparkle"
            "##,
            None,
        )
        .expect("parses");
        assert_eq!(preset.highlight, WordHighlight::Fill);
        assert_eq!(preset.word_fx, WordFx::Pop);
    }
}
