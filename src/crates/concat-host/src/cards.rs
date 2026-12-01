// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Effect cards: every picture package's still, drawn by the package.
//!
//! A card is one reference picture through a package at its defaults,
//! drawn by the same shader and the same compositor a clip's frames go
//! through, so a card shows what the effect does and cannot drift from it.
//! An effect or a look treats the picture; a text effect treats a title set
//! over it; a transition cuts from the picture to a mirrored, hue-turned
//! copy of it, partway through. A package with no shader - someone's own
//! format 1 package - is drawn through its FFmpeg chain. Whatever a card
//! leaves transparent - a mask, a key - shows a checkerboard. A package
//! whose defaults show little on a card says what its card shows in its
//! manifest's `[card]` table: knob values, the moment, the point of the
//! cut, a screen behind the picture for a key to take out.
//!
//! Cards are drawn once and kept as JPEGs in a folder, each named after its
//! package and a fingerprint of everything it was drawn from: the shader,
//! the knobs' defaults, the table, and how cards are drawn. A package whose
//! shader or defaults change has a new name and so a new card, and the old
//! one is swept away ([`prune`]). The window reads what is there as it opens
//! and draws the rest on a thread of its own ([`Painter`]).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use concat_core::frame::Frame;
use concat_core::shader::{RevealMap, ShaderPass, TransitionPass};
use concat_core::time::Rational;
use concat_effects::{At, Catalogue, Package};
use concat_media::{DecodeOptions, Decoder, FrameSource};
use concat_render::{Compositor, FramePlan, PlannedLayer, WgpuCompositor, detached_clip};

/// A card's width in pixels: square, and twice the widest a card is
/// shown, for a high-density screen.
pub const WIDTH: u32 = 360;

/// A card's height in pixels.
pub const HEIGHT: u32 = 360;

/// The picture an effect or a filter card is drawn from, square like
/// the cards: the user in a green kurta, arms crossed, against a dark
/// grey background, so a look has skin, saturated colour, edges, shadow
/// and highlight to work on.
pub const STILL: &[u8] = include_bytes!("../assets/card-still.jpg");

/// The picture a transition's card cuts from, square like the cards:
/// two young men against a red brick wall. Its turned copy is the
/// picture it cuts to.
pub const TRANSITION_STILL: &[u8] = include_bytes!("../assets/transition-still.jpg");

/// The picture a text effect's card sets its title over, square like
/// the cards: a young girl in a maroon hoodie making a peace sign.
pub const TITLE_STILL: &[u8] = include_bytes!("../assets/title-still.jpg");

/// Bumped whenever the way a card is drawn changes - the still, the moment,
/// the title, the size, the encoding - so every kept card is drawn again.
const EDITION: u64 = 4;

/// The instant a card shows, in seconds into its clip: late enough that a
/// reveal is under way and a pulse is lit, early enough that a one-shot
/// look has not finished.
const MOMENT: f64 = 0.9;

/// How far through its cut a transition's card shows: both pictures in
/// view, the incoming one not yet past the middle.
const CUT_AT: f32 = 0.4;

/// How many frames a transition's animated card holds: the cut from
/// progress 0 — all outgoing — to 1 — all incoming — in this many steps,
/// a thirtieth of a second apart on the shelf, so one loop is just under
/// half a second. The still at CUT_AT is not one of them: it stays the
/// card's resting picture and its fallback.
pub const TRANSITION_FRAMES: usize = 12;

/// How many frames an effect's animated card holds: the same twelve as
/// a transition's, a thirtieth of a second apart on the shelf, so one
/// loop is just under half a second.
pub const EFFECT_FRAMES: usize = 12;

/// The seconds of clip time an effect's frames sample: one second, in
/// `EFFECT_FRAMES` steps of a twelfth — so the last frame sits at
/// 11/12 s, one step short of a whole second. A whole second would land
/// the last frame on the next beat for the 120 BPM defaults (beat-pulse,
/// zoom-pulse and beat-shake all beat at 120), and the card would open
/// and close on the same hit.
const EFFECT_SPAN: f64 = 1.0;

/// The effects whose cards animate: the time-based families only, each
/// by id — a grade has no motion to show, and animating one would be
/// fake, so nothing here is guessed from a name: every id below reads
/// `frame.time` or `frame.clip_time` in its shader, and its look visibly
/// changes across the span at its defaults.
///
/// Left still on purpose:
/// - one-shot bursts (`concat.flash`, `concat.impact`): their motion is
///   a single decay from the clip's start, so a looping card would show
///   the burst firing again every half second, which the effect never
///   does on a clip;
/// - `concat.film-grain`: its grain shivers, but the look is a static
///   grade — the card stays a still;
/// - `concat.adjust`: time feeds only its dither hash, so the look does
///   not move;
/// - every grade, mono and vignette: no time input at all.
///
/// There is no shimmer package in the catalogue today, so that family
/// has no frames; one lands here with its id when it does.
const TIME_BASED: &[&str] = &[
    // Beat: a hit on every beat from the clip's start.
    "concat.beat-pulse",
    "concat.beat-shake",
    // Pulse: the picture breathes on a cycle.
    "concat.bloom-pulse",
    "concat.zoom-pulse",
    // Glitch: the signal re-dealt several times a second.
    "concat.glitch",
    // Flicker, and the unsteady-playback family around it.
    "concat.flicker",
    "concat.old-film",
    "concat.vhs-tracking",
    // Ripple-motion: the picture itself moves — shaken, falling, turning,
    // drifting.
    "concat.shake",
    "concat.prism-shake",
    "concat.falling-dust",
    "concat.kaleidoscope",
    "concat.light-leak",
    // Strobe-like: flashes at a steady speed.
    "concat.strobe",
    "concat.rgb-flash",
];

/// The words a text effect's card sets over the still.
const TITLE: &str = "Big Title";

/// The quality cards are written at: FFmpeg's JPEG quantiser, 2 the best.
const QUALITY: u8 = 3;

/// What a card draws.
#[derive(Clone, Debug)]
enum Drawing {
    /// The still through a pass, over a checkerboard; before a screen of
    /// the colour given, for a key.
    Picture {
        pass: ShaderPass,
        screen: Option<[u8; 3]>,
    },
    /// A title over the still, the pass on the title.
    Title(ShaderPass),
    /// A cut from the still to its turned copy.
    Cut(TransitionPass),
}

/// One package's card: where it is kept, and what it draws.
#[derive(Clone, Debug)]
pub struct Card {
    /// The package's id.
    pub id: String,
    /// The JPEG the card is kept in; see [`Card::is_drawn`].
    pub path: PathBuf,
    drawing: Drawing,
    /// Seconds into the clip the card shows.
    moment: f64,
}

impl Card {
    /// The card `package` has, kept under `dir`, or None for a package
    /// with nothing to draw: a sound, or a package with no shader.
    pub fn of(catalogue: &Catalogue, package: &Package, dir: &Path) -> Option<Card> {
        if !package.kind().is_visual() {
            return None;
        }
        let settings = package.manifest.card.clone().unwrap_or_default();
        let mut set = package.params_at(At::Default);
        set.extend(settings.params.clone());
        let moment = settings.moment.unwrap_or(MOMENT);
        let drawing = if package.transition().is_some() {
            Drawing::Cut(catalogue.transition_pass(
                package.id(),
                &settings.params,
                settings.progress.unwrap_or(f64::from(CUT_AT)),
            )?)
        } else {
            let pass = package.pass(&set, None)?;
            if package.category().eq_ignore_ascii_case("Text") {
                Drawing::Title(pass)
            } else {
                Drawing::Picture {
                    pass,
                    screen: settings.screen_rgb(),
                }
            }
        };
        let name = format!(
            "{}-{:016x}.jpg",
            package.id(),
            fingerprint(&drawing, moment)
        );
        Some(Card {
            id: package.id().to_owned(),
            path: dir.join(name),
            drawing,
            moment,
        })
    }

    /// Whether this card is a transition's cut.
    pub fn is_transition(&self) -> bool {
        matches!(self.drawing, Drawing::Cut(_))
    }

    /// Whether this card is one of the time-based effects: its id is in
    /// `TIME_BASED` and its drawing is a picture through a pass — a
    /// transition's cut and a title are never effect frames, whatever
    /// their id. A grade has no motion to show, so anything not listed
    /// here is not time-based, and its card stays a still.
    pub fn is_time_based(&self) -> bool {
        matches!(self.drawing, Drawing::Picture { .. }) && TIME_BASED.contains(&self.id.as_str())
    }

    /// The frames of an effect's animated card, kept under `dir`: the
    /// effect at `EFFECT_FRAMES` moments from the clip's start, a twelfth
    /// of a second apart, each named after the moment it draws —
    /// `<id>-<fingerprint>-f<NN>.jpg` — so a frame is never mistaken for
    /// the still, whose moment is `MOMENT` (or the package's `[card]`
    /// moment) and whose name carries no `-f<NN>` tail. The moments are
    /// the clip's own time: a beat, a pulse, a glitch deal and a strobe
    /// are all counted from the clip's start, and the card renders at
    /// that time, so the frames are the motion itself, not a re-timing
    /// of it. Anything but a time-based effect has no frames.
    pub fn effect_frames(&self, dir: &Path) -> Vec<Card> {
        if !self.is_time_based() {
            return Vec::new();
        }
        (0..EFFECT_FRAMES)
            .map(|step| {
                let moment = step as f64 * EFFECT_SPAN / EFFECT_FRAMES as f64;
                let name = format!(
                    "{}-{:016x}-f{:02}.jpg",
                    self.id,
                    fingerprint(&self.drawing, moment),
                    step
                );
                Card {
                    id: self.id.clone(),
                    path: dir.join(name),
                    drawing: self.drawing.clone(),
                    moment,
                }
            })
            .collect()
    }

    /// Whether the card is drawn and kept.
    pub fn is_drawn(&self) -> bool {
        self.path.is_file()
    }

    /// The frames of a transition's animated card, kept under `dir`: the
    /// cut at `TRANSITION_FRAMES` steps from progress 0 to 1, each named
    /// after the step it draws — `<id>-<fingerprint>-f<NN>.jpg` — so a
    /// frame is never mistaken for the still, whose fingerprint is drawn
    /// at CUT_AT. Anything but a transition has no frames.
    pub fn frames(&self, dir: &Path) -> Vec<Card> {
        let Drawing::Cut(cut) = &self.drawing else {
            return Vec::new();
        };
        (0..TRANSITION_FRAMES)
            .map(|step| {
                let progress = step as f32 / (TRANSITION_FRAMES - 1) as f32;
                let mut pass = cut.clone();
                pass.progress = progress;
                let drawing = Drawing::Cut(pass);
                let name = format!(
                    "{}-{:016x}-f{:02}.jpg",
                    self.id,
                    fingerprint(&drawing, self.moment),
                    step
                );
                Card {
                    id: self.id.clone(),
                    path: dir.join(name),
                    drawing,
                    moment: self.moment,
                }
            })
            .collect()
    }
}

/// Every card the catalogue's picture packages have, kept under `dir`.
pub fn cards(catalogue: &Catalogue, dir: &Path) -> Vec<Card> {
    catalogue
        .packages()
        .filter_map(|package| Card::of(catalogue, package, dir))
        .collect()
}

/// Every transition's animated frames, kept under `dir`: what a shelf
/// reads to play a transition's cut, and what [`prune`] keeps beside the
/// stills. The stills themselves come from [`cards`].
pub fn transition_frames(catalogue: &Catalogue, dir: &Path) -> Vec<Card> {
    cards(catalogue, dir)
        .iter()
        .flat_map(|card| card.frames(dir))
        .collect()
}

/// Every time-based effect's animated frames, kept under `dir`: what a
/// shelf reads to play an effect's motion, and what [`prune`] keeps
/// beside the stills. The stills themselves come from [`cards`].
pub fn effect_frames(catalogue: &Catalogue, dir: &Path) -> Vec<Card> {
    cards(catalogue, dir)
        .iter()
        .flat_map(|card| card.effect_frames(dir))
        .collect()
}

/// Removes every kept card under `dir` that is not one of `cards`: an
/// older drawing of a package that has changed, or the card of one that
/// is gone. A transition's frames are kept with its still, and a stale
/// frame is swept with it, and the same holds for an effect's frames.
/// Anything in the folder that is not named like a card is left.
pub fn prune(dir: &Path, cards: &[Card]) {
    let mut keep: HashSet<PathBuf> = cards.iter().map(|card| card.path.clone()).collect();
    keep.extend(
        cards
            .iter()
            .flat_map(|card| card.frames(dir))
            .map(|frame| frame.path),
    );
    keep.extend(
        cards
            .iter()
            .flat_map(|card| card.effect_frames(dir))
            .map(|frame| frame.path),
    );
    let keep: HashSet<&Path> = keep.iter().map(PathBuf::as_path).collect();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let named = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(is_card_name);
        if named && !keep.contains(path.as_path()) {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Whether `name` is a kept card's file name: `<id>-<16 hex>.jpg`, or a
/// transition frame's `<id>-<16 hex>-f<NN>.jpg`.
fn is_card_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".jpg") else {
        return false;
    };
    // A frame's `-f<NN>` tail, if it has one: two digits, so an id that
    // happens to hold "-f" — `concat.flash-…` — is not mistaken for one.
    let stem = match stem.rsplit_once("-f") {
        Some((base, step)) if step.len() == 2 && step.bytes().all(|byte| byte.is_ascii_digit()) => {
            base
        }
        _ => stem,
    };
    stem.rsplit_once('-')
        .is_some_and(|(_, print)| print.len() == 16 && print.chars().all(|c| c.is_ascii_hexdigit()))
}

/// FNV-1a over everything a card is drawn from, so its name is the same on
/// every run and every build: a kept card is found again, and a changed
/// package is not mistaken for its old self.
fn fingerprint(drawing: &Drawing, moment: f64) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // A separator, so two fields cannot run into one another.
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    };
    feed(&EDITION.to_le_bytes());
    feed(&WIDTH.to_le_bytes());
    feed(&HEIGHT.to_le_bytes());
    feed(&moment.to_le_bytes());
    let pass = |feed: &mut dyn FnMut(&[u8]), pass: &ShaderPass| {
        feed(pass.key.as_bytes());
        feed(&pass.params);
        feed(&pass.intensity.to_le_bytes());
        feed(&pass.lut.as_ref().map_or(0, |lut| lut.id).to_le_bytes());
        // A package drawn in several passes: the size of each picture is
        // the manifest's, not the shader's, so it is fed on its own.
        for stage in &pass.stages {
            feed(stage.entry.as_bytes());
            feed(&stage.shrink[0].to_le_bytes());
            feed(&stage.shrink[1].to_le_bytes());
        }
    };
    match drawing {
        Drawing::Picture {
            pass: drawn,
            screen,
        } => {
            feed(b"picture");
            feed(&screen.map_or([0; 4], |[r, g, b]| [1, r, g, b]));
            pass(&mut feed, drawn);
        }
        Drawing::Title(drawn) => {
            feed(b"title");
            feed(TITLE.as_bytes());
            pass(&mut feed, drawn);
        }
        Drawing::Cut(cut) => {
            feed(b"cut");
            feed(cut.key.as_bytes());
            feed(&cut.params);
            feed(&cut.progress.to_le_bytes());
            feed(&cut.lut.as_ref().map_or(0, |lut| lut.id).to_le_bytes());
        }
    }
    hash
}

/// What draws cards: a compositor, and the pictures every card starts from,
/// made once - the still at the card's size, its turned copy, the
/// checkerboard, the title.
pub struct Painter {
    compositor: WgpuCompositor,
    still: Arc<Frame>,
    /// The picture a transition cuts from, and the turned copy it cuts
    /// to: the two men against the brick wall, not the effects still.
    transition: Arc<Frame>,
    transition_turned: Arc<Frame>,
    /// The picture a text effect's card sets its title over: the girl
    /// making a peace sign, not the effects still.
    title_still: Arc<Frame>,
    checker: Arc<Frame>,
    title: Option<(Arc<Frame>, Arc<RevealMap>)>,
}

impl Painter {
    /// A painter on `compositor`, drawing from the picture at `still`
    /// scaled to `width` by `height`. The transition and title stills
    /// are read from beside it when they are there — [`draw_all`] writes
    /// them into the cards folder — and the effects still stands in for
    /// either when they are not, so a painter on a lone picture still
    /// draws every card.
    pub fn new(
        compositor: WgpuCompositor,
        still: &Path,
        width: u32,
        height: u32,
    ) -> Result<Painter, String> {
        let dir = still.parent().unwrap_or(Path::new("."));
        let mut decoder = Decoder::open(still, &DecodeOptions::default().scaled_to(width, height))
            .map_err(|error| error.to_string())?;
        let still = decoder
            .next_frame()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("{} holds no picture", still.display()))?;
        let transition = load_still(&dir.join("transition-still.jpg"), width, height)
            .unwrap_or_else(|| still.clone());
        let transition_turned = turned(&transition);
        let title_still = load_still(&dir.join("title-still.jpg"), width, height)
            .unwrap_or_else(|| still.clone());
        let checker = checker(still.width(), still.height());
        Ok(Painter {
            compositor,
            still: Arc::new(still),
            transition: Arc::new(transition),
            transition_turned: Arc::new(transition_turned),
            title_still: Arc::new(title_still),
            checker: Arc::new(checker),
            title: None,
        })
    }

    /// Draws `card` and writes it to its path, whole or not at all.
    pub fn draw(&mut self, card: &Card) -> Result<(), String> {
        let frame = self.frame(card)?;
        write_card(&frame, &card.path)
    }

    /// Draws `card` and writes it to `path` instead of its own.
    pub fn draw_to(&mut self, card: &Card, path: &Path) -> Result<(), String> {
        let frame = self.frame(card)?;
        write_card(&frame, path)
    }

    /// `card` drawn, as an opaque frame the still's size.
    pub fn frame(&mut self, card: &Card) -> Result<Frame, String> {
        let (width, height) = (self.still.width(), self.still.height());
        let moment = Rational::approximate(card.moment).ok_or("the moment is not a time")?;
        let frame = match &card.drawing {
            Drawing::Picture { pass, screen } => {
                let subject = match screen {
                    Some(colour) => Arc::new(screened(&self.still, *colour)),
                    None => Arc::clone(&self.still),
                };
                let ground = PlannedLayer::picture(detached_clip(), Arc::clone(&self.checker));
                let mut picture = PlannedLayer::picture(detached_clip(), subject);
                picture.track = 1;
                picture.effects = vec![pass.clone()];
                self.compositor.render(&FramePlan {
                    time: moment,
                    layers: vec![ground, picture],
                    ..FramePlan::empty(width, height)
                })
            }
            Drawing::Title(pass) => {
                let (title, reveal) = self.title(width, height)?;
                let ground = PlannedLayer::picture(detached_clip(), Arc::clone(&self.title_still));
                let overscan = (title.width() as f32 / width as f32)
                    .max(title.height() as f32 / height as f32);
                let mut words = PlannedLayer::picture(detached_clip(), title);
                words.track = 1;
                words.overscan = overscan;
                let mut pass = pass.clone();
                pass.reveal_map = Some(reveal);
                words.effects = vec![pass];
                self.compositor.render(&FramePlan {
                    time: moment,
                    layers: vec![ground, words],
                    ..FramePlan::empty(width, height)
                })
            }
            Drawing::Cut(cut) => self.cut_frame(cut, card.moment as f32)?,
        };
        if self.compositor.lost() {
            return Err("the GPU device was lost".to_owned());
        }
        Ok(frame)
    }

    /// The cut between the transition still and its turned copy at
    /// `cut`'s progress, through the same combine a clip's transition
    /// goes through.
    fn cut_frame(&mut self, cut: &TransitionPass, moment: f32) -> Result<Frame, String> {
        let (width, height) = (self.transition.width(), self.transition.height());
        self.compositor
            .combine(
                width,
                height,
                moment,
                &self.transition,
                &self.transition_turned,
                cut,
            )
            .ok_or("the transition's shader would not run".to_owned())
    }

    /// Draws `card`'s cut at `progress` — one frame of its animated card —
    /// and writes it to `path`. Only a transition card has frames.
    pub fn draw_cut_at(&mut self, card: &Card, progress: f32, path: &Path) -> Result<(), String> {
        let Drawing::Cut(cut) = &card.drawing else {
            return Err(format!("{} is not a transition card", card.id));
        };
        let mut step = cut.clone();
        step.progress = progress.clamp(0.0, 1.0);
        let frame = self.cut_frame(&step, card.moment as f32)?;
        if self.compositor.lost() {
            return Err("the GPU device was lost".to_owned());
        }
        write_card(&frame, path)
    }

    /// Draws every frame of a transition card under `dir` and returns
    /// their paths, in play order. Only a transition card has frames.
    pub fn draw_frames(&mut self, card: &Card, dir: &Path) -> Result<Vec<PathBuf>, String> {
        let frames = card.frames(dir);
        if frames.is_empty() {
            return Err(format!("{} is not a transition card", card.id));
        }
        let mut paths = Vec::with_capacity(frames.len());
        for frame in &frames {
            let Drawing::Cut(cut) = &frame.drawing else {
                continue;
            };
            self.draw_cut_at(card, cut.progress, &frame.path)?;
            paths.push(frame.path.clone());
        }
        Ok(paths)
    }

    /// Draws every frame of an effect card under `dir` and returns their
    /// paths, in play order. Only a time-based effect card has frames: a
    /// frame is the effect drawn at its own moment, through the same
    /// [`Painter::draw`] the still goes through, so no second draw path
    /// exists to drift from it.
    pub fn draw_effect_frames(&mut self, card: &Card, dir: &Path) -> Result<Vec<PathBuf>, String> {
        let frames = card.effect_frames(dir);
        if frames.is_empty() {
            return Err(format!("{} has no effect frames", card.id));
        }
        let mut paths = Vec::with_capacity(frames.len());
        for frame in &frames {
            self.draw(frame)?;
            paths.push(frame.path.clone());
        }
        Ok(paths)
    }

    /// The title a text effect's card treats, set once: white words with a
    /// shadow, centred, over nothing, and the order its words reveal in.
    fn title(&mut self, width: u32, height: u32) -> Result<(Arc<Frame>, Arc<RevealMap>), String> {
        if let Some((frame, reveal)) = &self.title {
            return Ok((Arc::clone(frame), Arc::clone(reveal)));
        }
        let style = concat_text::TitleStyle {
            content: TITLE.to_owned(),
            font_family: concat_text::BUNDLED_FAMILY.to_owned(),
            font_size: 0.26,
            font_weight: 800.0,
            italic: false,
            underline: false,
            strikethrough: false,
            color: "#ffffff".to_owned(),
            align: concat_text::Align::Center,
            stroke_width: 0.0,
            stroke_color: "#000000".to_owned(),
            shadow: true,
            background: String::new(),
            background_radius: 0.0,
            background_padding_x: 0.0,
            background_padding_y: 0.0,
            line_height: 1.1,
            tracking: 0.0,
            max_width: 0.0,
            max_height: 0.0,
            runs: Vec::new(),
        };
        let fonts = concat_text::Fonts::new();
        let rendered = concat_text::render_frame(&fonts, &style, width, height)
            .map_err(|error| error.to_string())?;
        let rects: Vec<(i32, i32, u32, u32)> = rendered
            .words
            .iter()
            .map(|word| (word.x, word.y, word.width, word.height))
            .collect();
        // The canvas's size, which is the still's unless the words ran
        // past its edges.
        let reveal = Arc::new(RevealMap::from_rects(
            rendered.width,
            rendered.height,
            &rects,
        ));
        let frame = Arc::new(
            Frame::from_rgba(rendered.width, rendered.height, rendered.rgba)
                .ok_or("the title came back the wrong size")?,
        );
        self.title = Some((Arc::clone(&frame), Arc::clone(&reveal)));
        Ok((frame, reveal))
    }
}

/// The still a transition cuts to: mirrored, and every hue turned half way
/// round, so the two pictures of a cut can be told apart anywhere on it.
fn turned(still: &Frame) -> Frame {
    let (width, height) = (still.width(), still.height());
    let mut out = still.clone();
    for y in 0..height {
        for x in 0..width {
            let [r, g, b, a] = still.pixel(width - 1 - x, y).unwrap_or([0, 0, 0, 255]);
            let [r, g, b] = [r, g, b].map(|c| f32::from(c) / 255.0);
            // Half a turn in YIQ: the two chroma axes negated, the
            // brightness kept.
            let luma = 0.299 * r + 0.587 * g + 0.114 * b;
            let [r, g, b] = [2.0 * luma - r, 2.0 * luma - g, 2.0 * luma - b]
                .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
            out.set_pixel(x, y, [r, g, b, a]);
        }
    }
    out
}

/// Draws `cards` on `compositor` - the window's device, else whatever
/// adapter is to be had - handing their ids to `report` a few at a time as
/// they land, so a shelf fills as it goes, and a last time with `done`. A
/// card that fails is logged and skipped: its package shows no picture.
/// A transition's still arrives with its frames ([`Card::frames`]), drawn
/// in the same round by the same painter, so a shelf that has the still
/// has the motion too — and a still drawn before frames existed gains
/// them on its next redraw, which an `EDITION` bump forces for every card.
/// A time-based effect's still arrives with its frames the same way
/// ([`Card::effect_frames`]); a still-look effect has no frames to draw.
///
/// On a software adapter - WARP, lavapipe, the Android emulator's
/// SwiftShader, a safe start's CONCAT_GPU=software - none are drawn unless
/// CONCAT_REQUIRE_GPU is set: there the hundred cards are every pixel
/// through the CPU, an hour and more on WARP, and on CI's API 30 emulator
/// they froze the whole device. The shelves show their names alone.
pub fn draw_all(
    dir: &Path,
    cards: &[Card],
    compositor: Option<WgpuCompositor>,
    mut report: impl FnMut(Vec<String>, bool),
) {
    const BATCH: usize = 12;
    // Nothing lent, and every adapter there is to ask a software one - a
    // safe start, or the machine without a driver, which starts as one:
    // the cards would be left undrawn on it anyway, so no whole device is
    // opened only to learn that and be thrown away.
    let required = std::env::var_os("CONCAT_REQUIRE_GPU").is_some();
    if compositor.is_none() && !required && WgpuCompositor::rungs().iter().all(|rung| rung.software)
    {
        log::warn!("cards: a software adapter only; the cards are left undrawn");
        report(Vec::new(), true);
        return;
    }
    let painter = compositor
        .or_else(WgpuCompositor::new)
        .ok_or_else(|| "no GPU or software renderer is available to draw with".to_owned())
        .and_then(|compositor| {
            if compositor.on_software_adapter() && std::env::var_os("CONCAT_REQUIRE_GPU").is_none()
            {
                return Err("a software adapter only; the cards are left undrawn".to_owned());
            }
            // The stills a transition cuts from and a title sits over,
            // beside the effects still, so the painter finds them in the
            // same folder. A folder that cannot take them still draws:
            // the painter falls back to the effects still for either.
            for written in [transition_still_in(dir), title_still_in(dir)] {
                if let Err(error) = written {
                    log::warn!("cards: {error}");
                }
            }
            Painter::new(compositor, &still_in(dir)?, WIDTH, HEIGHT)
        });
    let mut painter = match painter {
        Ok(painter) => painter,
        Err(error) => {
            log::warn!("cards: {error}");
            report(Vec::new(), true);
            return;
        }
    };
    let mut batch = Vec::new();
    for card in cards {
        match painter.draw(card) {
            Ok(()) => {
                batch.push(card.id.clone());
                if card.is_transition() {
                    if let Err(error) = painter.draw_frames(card, dir) {
                        log::warn!("card {} frames: {error}", card.id);
                    }
                } else if card.is_time_based() {
                    if let Err(error) = painter.draw_effect_frames(card, dir) {
                        log::warn!("card {} effect frames: {error}", card.id);
                    }
                }
            }
            Err(error) => log::warn!("card {}: {error}", card.id),
        }
        if batch.len() >= BATCH {
            report(std::mem::take(&mut batch), false);
        }
    }
    report(batch, true);
}

/// What shows through where a card is transparent: grey squares a
/// twentieth of the height, the way every editor says "nothing here".
fn checker(width: u32, height: u32) -> Frame {
    let side = (height / 20).max(1);
    let mut frame = Frame::transparent(width, height);
    for y in 0..height {
        for x in 0..width {
            let light = ((x / side) + (y / side)).is_multiple_of(2);
            let level = if light { 0x5a } else { 0x44 };
            frame.set_pixel(x, y, [level, level, level, 255]);
        }
    }
    frame
}

/// The still before a screen of `colour`: everything left of the person,
/// and the strip right of her shoulder, painted that colour, as a key's
/// card needs something to take out.
fn screened(still: &Frame, [r, g, b]: [u8; 3]) -> Frame {
    let (width, height) = (still.width(), still.height());
    let (left, right) = (width * 30 / 100, width * 92 / 100);
    let mut out = still.clone();
    for y in 0..height {
        for x in (0..left).chain(right..width) {
            out.set_pixel(x, y, [r, g, b, 255]);
        }
    }
    out
}

/// `frame` written to `path` as a JPEG, through a file beside it that is
/// renamed into place, so a reader never meets half a card.
fn write_card(frame: &Frame, path: &Path) -> Result<(), String> {
    let bytes = concat_media::jpeg(frame, QUALITY).map_err(|error| error.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let part = path.with_extension("jpg.part");
    std::fs::write(&part, bytes).map_err(|error| error.to_string())?;
    std::fs::rename(&part, path).map_err(|error| error.to_string())
}

/// The picture `bytes` holds, written to `path` when what is there
/// differs and decoded at `width` by `height`: a transition or title
/// still beside the effects still. None when it is not there to be read,
/// and the painter falls back to the effects still.
fn load_still(path: &Path, width: u32, height: u32) -> Option<Frame> {
    let mut decoder =
        Decoder::open(path, &DecodeOptions::default().scaled_to(width, height)).ok()?;
    decoder.next_frame().ok()?
}

/// One still file, written into `dir` for a decoder to read, and its
/// path. It is rewritten when it differs, so a build with a new still
/// draws from it.
fn still_file(dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = dir.join(name);
    if std::fs::read(&path).ok().as_deref() != Some(bytes) {
        std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
        std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
    }
    Ok(path)
}

/// The still, written into `dir` for a decoder to read, and its path. It is
/// rewritten when it differs, so a build with a new still draws from it.
pub fn still_in(dir: &Path) -> Result<PathBuf, String> {
    still_file(dir, "still.jpg", STILL)
}

/// The still a transition cuts from, written into `dir` beside the
/// effects still, and its path.
pub fn transition_still_in(dir: &Path) -> Result<PathBuf, String> {
    still_file(dir, "transition-still.jpg", TRANSITION_STILL)
}

/// The still a text effect's title sits over, written into `dir` beside
/// the effects still, and its path.
pub fn title_still_in(dir: &Path) -> Result<PathBuf, String> {
    still_file(dir, "title-still.jpg", TITLE_STILL)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("concat-cards-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        dir
    }

    /// Every picture package has a card and every sound has none, each
    /// under a name of its own.
    /// Draws every built-in card into `CONCAT_CARDS_OUT` on this machine's
    /// GPU, for `scripts/bundle-cards.sh` to copy into the binary's set:
    /// `CONCAT_CARDS_OUT=/tmp/cards cargo test -p concat-host --lib --
    /// --ignored draw_every_card`.
    #[test]
    #[ignore = "needs a GPU and writes the cards to a folder of your choosing"]
    fn draw_every_card() {
        let dir = PathBuf::from(std::env::var("CONCAT_CARDS_OUT").expect("CONCAT_CARDS_OUT"));
        let cards = cards(Catalogue::builtin(), &dir);
        let mut drawn = 0;
        draw_all(&dir, &cards, None, |batch, _| drawn += batch.len());
        assert_eq!(drawn, cards.len(), "every card is drawn");
    }

    /// Draws every transition's still and its frames into
    /// `CONCAT_CARDS_OUT` on this machine's GPU, for
    /// `scripts/bundle-cards.sh` to copy the frames into the binary's
    /// set, so a fresh install plays the cuts without a card round:
    /// `CONCAT_CARDS_OUT=/tmp/cards cargo test -p concat-host --lib --
    /// --ignored draw_transition_cards`.
    #[test]
    #[ignore = "needs a GPU and writes the cards to a folder of your choosing"]
    fn draw_transition_cards() {
        let dir = PathBuf::from(std::env::var("CONCAT_CARDS_OUT").expect("CONCAT_CARDS_OUT"));
        let cards: Vec<Card> = cards(Catalogue::builtin(), &dir)
            .into_iter()
            .filter(Card::is_transition)
            .collect();
        assert_eq!(cards.len(), 31, "every transition has a card");
        let mut drawn = 0;
        draw_all(&dir, &cards, None, |batch, _| drawn += batch.len());
        assert_eq!(drawn, cards.len(), "every transition still is drawn");
        for card in &cards {
            let drawn_frames = card
                .frames(&dir)
                .iter()
                .filter(|frame| frame.is_drawn())
                .count();
            assert_eq!(drawn_frames, TRANSITION_FRAMES, "{}", card.id);
        }
    }

    #[test]
    fn every_picture_package_has_a_card_of_its_own() {
        let catalogue = Catalogue::builtin();
        let dir = Path::new("cards");
        let cards = cards(catalogue, dir);
        let pictures = catalogue
            .packages()
            .filter(|package| package.kind().is_visual())
            .count();
        assert_eq!(cards.len(), pictures);
        let names: HashSet<&Path> = cards.iter().map(|card| card.path.as_path()).collect();
        assert_eq!(names.len(), cards.len(), "two cards share a name");
        for card in &cards {
            let package = catalogue.get(&card.id).expect("a package");
            assert!(package.kind().is_visual(), "{}", card.id);
            assert!(card.path.starts_with(dir), "{}", card.path.display());
        }
    }

    /// A card's name follows what it is drawn from: the same package gives
    /// the same name, another shader or another default another.
    #[test]
    fn a_card_is_named_after_what_it_draws() {
        let catalogue = Catalogue::builtin();
        let dir = Path::new("cards");
        let manifest = |default: f64| {
            format!(
                "format = 2\n[effect]\nid = \"a.gain\"\nname = \"Gain\"\nkind = \"effect\"\n\
                 [[param]]\nkey = \"gain\"\nlabel = \"Gain\"\nmax = 4\ndefault = {default}\n\
                 [wgsl]\nentry = \"effect.wgsl\"\n"
            )
        };
        let shader = |k: f64| {
            format!(
                "struct Params {{ gain: f32 }}\nfn effect(uv: vec2<f32>) -> vec4<f32> {{ let c = sample(uv); return vec4<f32>(c.rgb * params.gain * {k:.1}, c.a); }}"
            )
        };
        let card = |default: f64, k: f64| {
            let package =
                Package::from_sources(&manifest(default), None, Some(&shader(k))).expect("loads");
            Card::of(catalogue, &package, dir).expect("a card").path
        };
        assert_eq!(card(2.0, 1.0), card(2.0, 1.0));
        assert_ne!(card(2.0, 1.0), card(3.0, 1.0), "another default");
        assert_ne!(card(2.0, 1.0), card(2.0, 2.0), "another shader");
        assert!(
            card(2.0, 1.0)
                .to_string_lossy()
                .starts_with(&*dir.join("a.gain-").to_string_lossy())
        );

        // A package drawn in passes: the same shader with its picture drawn
        // at another size is another card.
        let in_passes = |shrink: &str| {
            let manifest = format!(
                "{}[[wgsl.pass]]\ntarget = \"half\"\nshrink = [\"{shrink}\", \"{shrink}\"]\n",
                manifest(2.0)
            );
            let body = "struct Params { gain: f32 }\n\
                fn half(uv: vec2<f32>) -> vec4<f32> { return sample(uv) * params.gain; }\n\
                fn effect(uv: vec2<f32>) -> vec4<f32> { return half_at(uv); }";
            let package = Package::from_sources(&manifest, None, Some(body)).expect("loads");
            Card::of(catalogue, &package, dir).expect("a card").path
        };
        assert_eq!(in_passes("2"), in_passes("2"));
        assert_ne!(in_passes("2"), in_passes("4"), "another size of picture");
    }

    /// A text effect's card sets its title over the title still — the
    /// girl making a peace sign — not the effects still. The catalogue
    /// holds no shippable Text-category package today (the one Text
    /// package, `concat.caption-reveal`, draws no card), so a package is
    /// built from sources here. The drawn card is kept as
    /// `title-still-check.jpg` beside the other cards when
    /// `CONCAT_CARDS_DIR` is set, for a look.
    #[test]
    fn a_text_effects_card_is_drawn_over_the_title_still() {
        let Some(compositor) = WgpuCompositor::new() else {
            eprintln!("no usable GPU adapter; skipping");
            return;
        };
        if compositor.on_software_adapter() && std::env::var_os("CONCAT_REQUIRE_GPU").is_none() {
            eprintln!("a software adapter only, and CONCAT_REQUIRE_GPU is not set; skipping");
            return;
        }
        let manifest = "format = 2\n[effect]\nid = \"a.text-gain\"\nname = \"Text Gain\"\nkind = \"effect\"\ncategory = \"Text\"\n[[param]]\nkey = \"gain\"\nlabel = \"Gain\"\nmax = 4\ndefault = 1\n[wgsl]\nentry = \"effect.wgsl\"\n";
        let shader = "struct Params { gain: f32 }\nfn effect(uv: vec2<f32>) -> vec4<f32> { let c = sample(uv); return vec4<f32>(c.rgb * params.gain, c.a); }";
        let package = Package::from_sources(manifest, None, Some(shader)).expect("loads");
        let catalogue = Catalogue::builtin();
        let dir = std::env::var_os("CONCAT_CARDS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| scratch("title-still"));
        let card = Card::of(&catalogue, &package, &dir).expect("a card");
        assert!(
            matches!(card.drawing, Drawing::Title(_)),
            "a Text package draws a title card"
        );
        let still = still_in(&dir).expect("the still");
        transition_still_in(&dir).expect("the transition still");
        title_still_in(&dir).expect("the title still");
        let mut painter = Painter::new(compositor, &still, WIDTH, HEIGHT).expect("a painter");
        let out = dir.join("title-still-check.jpg");
        painter.draw_to(&card, &out).expect("draws");
        let frame = painter.frame(&card).expect("a frame");
        let mean_diff = |other: &Frame| {
            frame
                .pixels()
                .iter()
                .zip(other.pixels())
                .map(|(a, b)| f64::from(a.abs_diff(*b)))
                .sum::<f64>()
                / frame.pixels().len() as f64
        };
        let to_title = mean_diff(&painter.title_still);
        let to_effects = mean_diff(&painter.still);
        eprintln!(
            "title-still check: {to_title:.2} from the title still, {to_effects:.2} from the effects still -> {}",
            out.display()
        );
        assert!(
            to_title < to_effects,
            "the title card shows the title still, not the effects still"
        );
        if std::env::var_os("CONCAT_CARDS_DIR").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    /// Pruning sweeps away a card no package draws any more and leaves the
    /// cards that are current, the still and anything else in the folder.
    #[test]
    fn prune_sweeps_only_stale_cards() {
        let dir = scratch("prune");
        let catalogue = Catalogue::builtin();
        let current: Vec<Card> = cards(catalogue, &dir).into_iter().take(2).collect();
        for card in &current {
            std::fs::write(&card.path, b"card").expect("write");
        }
        let stale = dir.join("concat.glow-0123456789abcdef.jpg");
        let other = dir.join("notes.jpg");
        let still = still_in(&dir).expect("the still");
        std::fs::write(&stale, b"old").expect("write");
        std::fs::write(&other, b"mine").expect("write");
        prune(&dir, &current);
        assert!(!stale.exists(), "a stale card");
        assert!(other.exists() && still.exists(), "not cards");
        assert!(current.iter().all(Card::is_drawn), "current cards");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A transition's frames span its cut in TRANSITION_FRAMES steps,
    /// each named of its own and none of them the still, and the three
    /// Build #9 transitions are covered by the same path — a card and its
    /// frames, no special case. An effect's card has no frames.
    #[test]
    fn transition_frames_span_the_cut() {
        let catalogue = Catalogue::builtin();
        let dir = Path::new("cards");
        let all = cards(catalogue, dir);
        let transitions: Vec<&Card> = all.iter().filter(|card| card.is_transition()).collect();
        assert_eq!(transitions.len(), 31, "every transition has a card");
        assert_eq!(
            transition_frames(catalogue, dir).len(),
            31 * TRANSITION_FRAMES,
            "every transition has every frame"
        );
        for card in &transitions {
            let frames = card.frames(dir);
            assert_eq!(frames.len(), TRANSITION_FRAMES, "{}", card.id);
            let mut seen = HashSet::new();
            for (step, frame) in frames.iter().enumerate() {
                assert!(frame.is_transition(), "{}", frame.path.display());
                let Drawing::Cut(cut) = &frame.drawing else {
                    unreachable!()
                };
                assert!(
                    (cut.progress - step as f32 / (TRANSITION_FRAMES - 1) as f32).abs()
                        < f32::EPSILON,
                    "{} frame {step}",
                    card.id
                );
                assert_ne!(frame.path, card.path, "a frame is not the still");
                assert!(seen.insert(frame.path.clone()), "two frames share a name");
                assert!(frame.path.starts_with(dir), "{}", frame.path.display());
            }
            let Drawing::Cut(first) = &frames.first().expect("a first frame").drawing else {
                unreachable!()
            };
            assert_eq!(first.progress, 0.0, "all outgoing first");
            let Drawing::Cut(last) = &frames.last().expect("a last frame").drawing else {
                unreachable!()
            };
            assert_eq!(last.progress, 1.0, "all incoming last");
        }
        for id in [
            "concat.flip",
            "concat.diagonal-wipe",
            "concat.shake-transition",
        ] {
            let card = all
                .iter()
                .find(|card| card.id == id)
                .unwrap_or_else(|| panic!("{id} has a card"));
            assert_eq!(card.frames(dir).len(), TRANSITION_FRAMES, "{id}");
        }
        let effect = all
            .iter()
            .find(|card| !card.is_transition())
            .expect("an effect card");
        assert!(effect.frames(dir).is_empty(), "an effect has no frames");
    }

    /// A time-based effect's frames span its motion in `EFFECT_FRAMES`
    /// steps, each named of its own and none of them the still: the
    /// moments run from the clip's start, a twelfth of a second apart,
    /// one step short of a whole second. A still-look effect — a grade,
    /// a mono, film grain, a vignette — has no frames, and neither does
    /// a transition, whose frames are its cut.
    #[test]
    fn effect_frames_span_the_motion() {
        let catalogue = Catalogue::builtin();
        let dir = Path::new("cards");
        let all = cards(catalogue, dir);
        let timed: Vec<&Card> = all.iter().filter(|card| card.is_time_based()).collect();
        assert_eq!(
            timed.len(),
            TIME_BASED.len(),
            "every time-based effect has a card"
        );
        assert_eq!(
            effect_frames(catalogue, dir).len(),
            TIME_BASED.len() * EFFECT_FRAMES,
            "every time-based effect has every frame"
        );
        for card in &timed {
            let frames = card.effect_frames(dir);
            assert_eq!(frames.len(), EFFECT_FRAMES, "{}", card.id);
            let mut seen = HashSet::new();
            for (step, frame) in frames.iter().enumerate() {
                assert!(frame.is_time_based(), "{}", frame.path.display());
                assert!(
                    (frame.moment - step as f64 * EFFECT_SPAN / EFFECT_FRAMES as f64).abs()
                        < f64::EPSILON,
                    "{} frame {step}",
                    card.id
                );
                assert_ne!(frame.path, card.path, "a frame is not the still");
                assert!(seen.insert(frame.path.clone()), "two frames share a name");
                assert!(frame.path.starts_with(dir), "{}", frame.path.display());
            }
            assert_eq!(
                frames.first().expect("a first frame").moment,
                0.0,
                "from the clip's start"
            );
            assert!(
                (frames.last().expect("a last frame").moment - 11.0 / 12.0).abs() < 1e-9,
                "one step short of a whole second"
            );
        }
        // The still-look effects stay still: a grade, a mono, film grain,
        // a vignette — and a one-shot burst, whose loop would mislead.
        for id in [
            "concat.mono",
            "concat.vignette",
            "concat.film-grain",
            "concat.adjust",
            "concat.flash",
            "concat.impact",
        ] {
            let card = all
                .iter()
                .find(|card| card.id == id)
                .unwrap_or_else(|| panic!("{id} has a card"));
            assert!(!card.is_time_based(), "{id} is not time-based");
            assert!(card.effect_frames(dir).is_empty(), "{id} has no frames");
        }
        let transition = all
            .iter()
            .find(|card| card.is_transition())
            .expect("a transition card");
        assert!(
            transition.effect_frames(dir).is_empty(),
            "a transition has no effect frames"
        );
    }

    /// The frames show the motion, not twelve copies of one still: for
    /// flicker — a new random light level every twelfth of a second at
    /// its default speed, so its frames step once per frame — the first,
    /// middle and last frames all differ from each other, and every
    /// time-based effect's first and last frames differ. Drawn small
    /// (96 px) so the check stays quick; the moments, not the size, are
    /// what is under test.
    ///
    /// Over a hundred cards is an hour and more on Windows' software
    /// adapter: the CI job that ran it there was killed at ninety minutes
    /// every time. So on a software adapter the test runs only where the
    /// job says the GPU tests must (`CONCAT_REQUIRE_GPU`, which Linux CI
    /// sets for its lavapipe), and skips otherwise, saying so.
    #[test]
    fn effect_frames_show_the_motion() {
        let Some(compositor) = WgpuCompositor::new() else {
            eprintln!("no usable GPU adapter; skipping");
            return;
        };
        if compositor.on_software_adapter() && std::env::var_os("CONCAT_REQUIRE_GPU").is_none() {
            eprintln!("a software adapter only, and CONCAT_REQUIRE_GPU is not set; skipping");
            return;
        }
        let dir = scratch("effect-frames-show");
        let still = still_in(&dir).expect("the still");
        transition_still_in(&dir).expect("the transition still");
        title_still_in(&dir).expect("the title still");
        let mut painter = Painter::new(compositor, &still, 96, 96).expect("a painter");
        let catalogue = Catalogue::builtin();
        let all = cards(catalogue, &dir);
        let mean_diff = |a: &Frame, b: &Frame| {
            a.pixels()
                .iter()
                .zip(b.pixels())
                .map(|(a, b)| f64::from(a.abs_diff(*b)))
                .sum::<f64>()
                / a.pixels().len() as f64
        };
        let flicker = all
            .iter()
            .find(|card| card.id == "concat.flicker")
            .expect("a flicker card");
        let frames = flicker.effect_frames(&dir);
        assert_eq!(frames.len(), EFFECT_FRAMES);
        let first = painter.frame(&frames[0]).expect("the first frame draws");
        let middle = painter
            .frame(&frames[EFFECT_FRAMES / 2])
            .expect("the middle frame draws");
        let last = painter
            .frame(&frames[EFFECT_FRAMES - 1])
            .expect("the last frame draws");
        for (name, a, b) in [
            ("first-last", &first, &last),
            ("first-middle", &first, &middle),
            ("middle-last", &middle, &last),
        ] {
            let diff = mean_diff(a, b);
            eprintln!("flicker {name}: {diff:.2}");
            assert!(diff > 1.0, "flicker {name} differ by {diff:.2}");
        }
        for card in all.iter().filter(|card| card.is_time_based()) {
            let frames = card.effect_frames(&dir);
            let first = painter.frame(&frames[0]).expect("the first frame draws");
            let last = painter
                .frame(&frames[EFFECT_FRAMES - 1])
                .expect("the last frame draws");
            let diff = mean_diff(&first, &last);
            eprintln!("{:40} first-last {diff:6.2}", card.id);
            assert!(
                diff > 0.05,
                "{}: its first and last frames differ by {diff:.2}",
                card.id
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Pruning sweeps away a transition frame no package draws any more
    /// and keeps the frames of the cards that are current.
    #[test]
    fn prune_sweeps_stale_transition_frames() {
        let dir = scratch("prune-frames");
        let catalogue = Catalogue::builtin();
        let current: Vec<Card> = cards(catalogue, &dir)
            .into_iter()
            .filter(|card| card.is_transition())
            .take(1)
            .collect();
        assert_eq!(current.len(), 1, "a transition card");
        let frames = current[0].frames(&dir);
        assert_eq!(frames.len(), TRANSITION_FRAMES);
        std::fs::write(&current[0].path, b"card").expect("write");
        for frame in &frames {
            std::fs::write(&frame.path, b"frame").expect("write");
        }
        let stale = dir.join("concat.glow-0123456789abcdef-f03.jpg");
        std::fs::write(&stale, b"old").expect("write");
        prune(&dir, &current);
        assert!(!stale.exists(), "a stale frame");
        assert!(current[0].is_drawn(), "the still");
        assert!(
            frames.iter().all(|frame| frame.path.is_file()),
            "the current frames"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Every card draws on the GPU, and every one shows its package at
    /// work: the picture it was drawn from - the still, or the still
    /// before its screen - comes out changed, where the FFmpeg-drawn cards
    /// of old came out all but untouched for a mask, a key or a mirror. Set
    /// `CONCAT_CARDS_DIR` to keep the cards for a look.
    ///
    /// Over a hundred cards is an hour and more on Windows' software
    /// adapter: the CI job that ran it there was killed at ninety minutes
    /// every time. So on a software adapter the test runs only where the
    /// job says the GPU tests must (`CONCAT_REQUIRE_GPU`, which Linux CI
    /// sets for its lavapipe), and skips otherwise, saying so.
    #[test]
    fn every_card_draws_and_shows_its_package_at_work() {
        let Some(compositor) = WgpuCompositor::new() else {
            eprintln!("no usable GPU adapter; skipping");
            return;
        };
        if compositor.on_software_adapter() && std::env::var_os("CONCAT_REQUIRE_GPU").is_none() {
            eprintln!("a software adapter only, and CONCAT_REQUIRE_GPU is not set; skipping");
            return;
        }
        let dir = std::env::var_os("CONCAT_CARDS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| scratch("draw"));
        let still = still_in(&dir).expect("the still");
        transition_still_in(&dir).expect("the transition still");
        title_still_in(&dir).expect("the title still");
        let mut painter = Painter::new(compositor, &still, WIDTH, HEIGHT).expect("a painter");
        let mut idle = Vec::new();
        let mut failed = Vec::new();
        let cards = cards(Catalogue::builtin(), &dir);
        for card in &cards {
            let frame = match painter.frame(card) {
                Ok(frame) => frame,
                Err(error) => {
                    failed.push(format!("{}: {error}", card.id));
                    continue;
                }
            };
            assert_eq!((frame.width(), frame.height()), (WIDTH, HEIGHT));
            let untreated = match &card.drawing {
                Drawing::Picture {
                    screen: Some(colour),
                    ..
                } => screened(&painter.still, *colour),
                _ => (*painter.still).clone(),
            };
            let change = frame
                .pixels()
                .iter()
                .zip(untreated.pixels())
                .map(|(a, b)| f64::from(a.abs_diff(*b)))
                .sum::<f64>()
                / frame.pixels().len() as f64;
            eprintln!("{:40} {change:6.2}", card.id);
            if change < 0.02 {
                idle.push(format!(
                    "{}: changes the still by {change:.2} a channel",
                    card.id
                ));
            }
            write_card(&frame, &card.path).expect("writes");
            assert!(card.is_drawn());
        }
        assert!(failed.is_empty(), "\n{}", failed.join("\n"));
        assert!(idle.is_empty(), "\n{}", idle.join("\n"));
        if std::env::var_os("CONCAT_CARDS_DIR").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
