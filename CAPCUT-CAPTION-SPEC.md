# Caption System — Behaviour Spec (reference study)

> Purpose: describe, in behavioural terms only, how a leading short-form
> video editor's caption system works, so Cupcat can implement an
> equivalent-feeling system with entirely original assets, names, fonts,
> and presets. Nothing in this file is copied from the reference product:
> no template names, no style names, no screenshots, no assets, no
> trademarked terms. All wording is paraphrased from public help pages,
> tutorials, and reviews read 2026-11-29. Where sources disagreed (menus
> move between versions and platforms), the spec notes the variation
> rather than picking one as canonical.

## 0. Mental model

Captions are a **separate track on the timeline**, sitting under the
video/audio it transcribes. A caption track is a sequence of
**segments** (one short phrase each). Each segment has:

- text (a short phrase, usually 1–2 lines, a few words);
- a start time and an end time on the timeline;
- per-word timing (each word knows when it starts and ends);
- a shared visual style (see §3) that can be overridden per segment;
- an animation assignment (see §4).

The user journey is always the same four beats: **generate → correct →
style → export**. Generation is fast (seconds for a short clip, longer
for long videos); correction is expected, not optional — the reference
product's own help says to proofread before exporting.

## 1. Auto-caption generation

### 1.1 Entry point and flow
1. Clip with speech is on the timeline.
2. User opens the Captions area (in current versions a top-level
   Captions entry; older versions nested it under Text — Cupcat should
   pick one stable home and keep it there).
3. User picks **Auto captions**.
4. User picks the **spoken language** — the language actually spoken,
   not the app language. Some versions offer auto-detection of the
   spoken language.
5. User presses Generate. A progress state runs while the audio is
   processed. The result appears as caption segments on their own
   timeline track, already timed to the speech.

### 1.2 What the recogniser does
- Speech recognition runs on the audio of the selected clip (cloud
  processing in the reference product: it needs a connection, and
  fails on a weak one). If the user is asked which audio to use, the
  track holding the speech is the right choice.
- Output is time-segmented text: words grouped into short segments
  with start/end timestamps, plus punctuation and capitalisation
  added automatically.
- Accuracy depends on audio quality: clean speech works well; the
  known weak spots are background noise, accents, fast speech, low
  audio quality, names, numbers, brand names, and slang. The spec
  therefore requires a correction pass (§6), not blind trust.
- Generation time scales with clip length: a few seconds to about a
  minute for a short clip; minutes for long videos.
- Trim first, generate second: cutting the video after generating
  shifts caption timing, so dead air and false starts should be
  removed before generation. If the video is cut afterwards, every
  caption block touching a cut point must be re-checked.
- If there is no audible speech (muted clip, music-only, audio track
  off), generation produces nothing useful — the user must type
  captions manually instead.

### 1.3 Language support
- Many spoken languages are supported (English plus a long list of
  major world languages; the reference product does not publish an
  exact count in its help).
- **Bilingual captions:** the user can pick a second language to
  translate into; the result shows the original line plus a
  translated line.
- **Filler-word handling:** an option flags filler sounds (the "um /
  uh" class) so the user can delete them for a cleaner read.
- **Speaker identification** is offered in some versions (who is
  speaking), as is an option to remove filler words automatically
  and to censor profanity. Treat all three as optional extras, not
  core behaviour.
- **Auto-lyrics** (song lyrics timed to music) exists as a sibling
  feature on mobile only in the reference product; desktop/web can
  view and edit already-synced lyrics but cannot generate them.
  Cupcat should not promise lyric generation on desktop unless it
  actually implements it.

### 1.4 Other ways captions get in
- **Manual captions:** user places the playhead, adds a text clip,
  types a line, drags its ends to match the spoken phrase. Slow for
  a whole video; right for a hook or a few key lines.
- **File import (desktop/web only in the reference product; not on
  mobile):** import a subtitle file (the common plain-text timed
  formats) and it lands as caption segments on the timeline.
- **File export:** auto-generated captions can be exported as a
  subtitle file (plain timed-text format) from desktop. Manually
  typed text clips are not part of that export — only the caption
  track is.
- **Bulk paste:** paste a full transcript and have it split into
  segments automatically (a local/manual-caption feature).

### 1.5 Availability caveat (do not copy the paywall)
In the reference product, auto-caption generation is listed among
the paid-tier AI tools in current versions, and some accounts hit an
upgrade prompt; other accounts/regions still generate for free.
Cupcat's decision is separate: whatever we ship must be free or
paid by our own design, stated honestly in the UI — never a
surprise paywall at export time.

## 2. Word-level timing and the active-word highlight

### 2.1 What word timing is
The recogniser returns a timestamp per word, not just per segment.
That is what makes the whole dynamic-caption feel possible. Without
per-word times, only whole-segment animation is possible; with them,
the system can light up, reveal, or pop each word exactly when it
is spoken.

### 2.2 The two distinct word-level presentations
These are different results and must not be conflated in the UI:

1. **One word at a time.** Each word replaces the previous one.
   Only one word is on screen at any moment. Best for a short hook,
   punchline, or reveal. In the reference product this is achieved
   either by a template that shows a single word per frame, or by
   hand: splitting a segment so each caption holds one word and
   lasts exactly as long as that word is spoken.
2. **Highlight follows the spoken word (read-along).** The whole
   short phrase stays visible; emphasis travels across it word by
   word as the audio plays. The unspoken words sit in a muted state
   (dimmer, lower opacity, or a neutral colour); the currently
   spoken word switches to a bright/accent colour, often with a
   small scale pop. When the next word starts, the previous word
   returns to the muted state (or stays lit, depending on the
   style — see §2.3).

### 2.3 How the active word looks and changes
Observed behaviour, paraphrased:

- **Before its moment:** a word is present but subdued — roughly
  half opacity, or a neutral grey/white, so the eye can read ahead
  without being pulled.
- **At its moment:** the word changes state within a few frames —
  colour flips to the accent colour, and in punchier styles it also
  scales up slightly past its resting size and settles back
  (an overshoot of a few percent, over ~0.1–0.2 s). The change is
  a step tied to the word's start timestamp, not a slow fade.
- **After its moment:** in the most common style the word returns
  to the muted state, so only one word is ever "live". In a
  fill-style variant the word stays in its lit colour, so the lit
  region grows left-to-right across the phrase like a progress
  fill (the karaoke-sing-along feel). Both are valid; they are
  different presets and must be distinguishable in the picker.
- **Phrase boundaries:** when a segment ends, the whole phrase
  leaves (usually a quick fade or shrink, ~0.2 s) and the next
  phrase enters. Phrases do not linger into the next phrase's time.
- **Emphasis words:** a small number of words per sentence (1–3:
  a number, a name, an outcome) may be given a different colour
  and/or a slightly larger size than their neighbours, independent
  of the moving highlight. Overuse kills the effect — if every
  word is emphasised, nothing is.

### 2.4 Word timing data the system must keep
Per segment, per word: the word string, start time, end time.
Per segment: start/end of the whole phrase. The renderer needs
word times at frame accuracy; the editor needs them to drive
split/merge (§6) and to re-time after edits. If a user edits a
word's text, its timing stays attached to its position in the
segment; if a user splits a segment, word timings split with it.
Re-recognition of a single edited section is not offered in the
reference product — a correction is a text edit, not a
re-transcription.

### 2.5 What the reference product does NOT have built in
There is no single "karaoke mode" toggle in the reference product.
The read-along effect comes from picking a word-highlight style
after generation, or from hand-building it (duplicate a line in a
bright colour over a muted copy, and split the bright copy at each
word boundary). Cupcat can do better than the reference here by
making the highlight a first-class, explicit mode — but the spec
is that the *effect* is: muted phrase + travelling bright word,
stepped per word start, with an optional fill-stays-lit variant.

## 3. The style system

Styling is **track-wide by default, per-segment by override**.
One style object describes the whole caption track; editing one
caption with the "apply to all" switch on pushes the change to
every segment. Turning the switch off scopes the change to the
selected segment(s) only. The switch is the single most important
piece of style UX: users get confused when a change silently does
or does not propagate, so its state must always be visible next to
the style controls, and multi-select (range select, or Ctrl/Cmd
click for separate blocks) must let a batch of segments be styled
together.

### 3.1 Properties in the style object
| Property | Behaviour |
|---|---|
| Font family | Pick from a searchable library, grouped by category (serif, sans-serif, display, handwriting, monospace), with Recently Used and Favourites sections. Each entry previews its own name rendered in that face. Some faces are downloaded on demand — show a download state, never a blank. |
| Font size | Numeric + slider. Must stay legible on a phone: the dominant short-form look is a heavy weight at a size where 2–3 words fill most of the frame width. |
| Font weight | Family-dependent (regular / bold / heaviest cut). The dominant look uses the heaviest available cut. |
| Case | Normal / all-caps / lowercase / title case. All-caps is the default for the punchy short-form look. |
| Fill colour | Solid colour picker (+ eyedropper in the reference product). White is the default; a second accent colour is used for the active/emphasis word. |
| Stroke / outline | Toggle + colour + thickness (0–100 scale in the reference product). A thick dark stroke is what makes white text readable over any footage; it is the single most important readability control. |
| Shadow | Toggle + colour + blur + offset distance + angle + opacity. A soft, offset, partly transparent shadow is the alternative to a stroke; heavy shadow + stroke together look muddy. |
| Glow | Colour + intensity + range. An alternative to stroke for a neon look; not combined with a heavy stroke. |
| Background (box / pill / plate) | Toggle + colour + opacity + corner radius + padding. A solid or semi-transparent plate behind the text — rectangular, or a rounded pill. Per-word background is a variant: only the active word gets a coloured plate behind it (the "highlight bar" look). |
| Line spacing | Adjustable line height between the (max two) lines of a segment. |
| Letter spacing | Tracking/kerning adjustment; slightly tightened (negative) spacing is common in the punchy look. |
| Alignment | Horizontal: left / centre / right; vertical: top / middle / bottom within the text box. Centre is the default for short-form captions. |
| Position | Drag on the canvas, or numeric X/Y. Default is lower-middle, above the platform UI zone (the bottom strip and right edge where apps draw buttons/descriptions must stay clear — keep captions out of the bottom ~15% and the right edge on vertical video). Also offered as coarse presets: top / middle / bottom of frame. |
| Rotation | Small angles (± a few degrees) for a hand-set feel; 0 by default. |
| Opacity | Whole-text opacity, 0–100%. |
| Curve | Optional bend of the text along an arc (advanced, rarely used for captions). |

### 3.2 Line breaking
- A segment is at most **two lines**; one line is preferred.
- Breaks fall at natural speech points: after punctuation, between
  clauses, at pauses — never in the middle of a name or phrase.
- Short lines are a readability rule, not a preference: a segment
  that runs long must be split (§6) rather than shrunk to fit.
- Words-per-frame is a style-level choice: 1 word (single-word
  punch), 2–3 words (the dominant short-form look), or a full short
  phrase (read-along). The picker should expose this as a property
  of the style, not force the user to hand-split to get it.

### 3.3 Style presets vs. manual styling
A **style preset** is a saved bundle of the properties above
(font + size + colours + stroke/shadow/background + case +
words-per-frame + animation, §4). Applying a preset replaces the
whole bundle on the track at once. Manual controls then adjust
individual properties on top. Copy-style / paste-style exists for
moving a look from one caption (or a manual text clip) onto
another without re-doing every slider.

### 3.4 Readability rules the system should enforce or nudge
- High contrast always: light text needs a dark stroke, shadow, or
  plate over busy footage; never bare thin text over video.
- Two-line maximum; if a segment needs three lines, it needs
  splitting.
- Keep the safe zone clear (see Position above).
- One base style per video: changing fonts mid-video reads as a
  mistake, not variety.

## 4. Animation

### 4.1 The three slots
Every text/caption layer has three independent animation slots
that compose — this is the core of the system, and the most
commonly misunderstood part:

| Slot | What it does | When it runs |
|---|---|---|
| Entrance ("In") | How the text arrives | The first part of the segment's life, for a set duration |
| Exit ("Out") | How the text leaves | The last part of the segment's life |
| Loop ("Combo"/loop) | Continuous motion while the text sits there | The whole life of the segment |

A layer can hold one preset in each slot at once (e.g. a character
reveal entrance + a gentle breathing loop + a quick fade exit).
Most users only ever touch Entrance; the loop slot is what makes
type feel alive rather than flat.

### 4.2 Entrance behaviours (paraphrased categories)
Each preset is a short motion over its duration, usually
0.2–1.0 s for captions (0.1–5.0 s range in the reference product):

- **Fade:** opacity 0 → 100%.
- **Fade + slide (directional):** fade while sliding in from
  below / above / left / right. Slide-up-from-below is the most
  used caption entrance.
- **Scale up / down:** zoom from small (or large) to resting size.
- **Pop / bounce:** scale from 0 with an overshoot past 100%
  then settling back — the signature short-form entrance. The
  overshoot is the whole point; without it, it is just a scale.
- **Typewriter / character reveal:** characters appear one at a
  time, left to right, at a steady per-character step (~0.1 s per
  character reads as natural).
- **Blur-to-sharp:** starts defocused, resolves to sharp.
- **Flip / spin:** a 3D flip or rotation while fading in.
- **Wave:** characters enter with a staggered undulating offset.
- **Glitch / shake / flicker:** jittery, distorted entrance;
  energetic but tiring if overused.
- **Drop / stomp / elastic / compress / expand / rise / split:**
  gravity, impact, rubber-band, squeeze, centre-expand, slow
  rise, and split-from-both-sides variants — all the same idea:
  a distinctive arrival with a clear settle point.

### 4.3 Exit behaviours
Mirrors of the entrances in reverse (fade out, slide away in a
direction, shrink to nothing, reverse pop, blur out, dissolve).
Exits must be **quick (~0.2 s)** for captions — a slow exit makes
the next phrase feel late. Many caption styles use no exit at all:
the phrase simply cuts when the next one pops in.

### 4.4 Loop behaviours
Subtle continuous motion for the whole time the text is visible:

- **Breathing / pulse:** slow, small scale oscillation.
- **Float:** gentle up/down drift.
- **Wave:** continuous undulation across the characters.
- **Shake / jitter:** small continuous vibration.
- **Flicker / neon flicker:** intermittent opacity dips.
- **Colour shift:** gradual cycling of the fill colour.
- **Heartbeat / stomp loop:** rhythmic pulses at a beat-like
  interval.
- Loop animations must be **subtle**: a caption that visibly
  throbs for its whole life is unreadable. One looping element
  per video is plenty.

### 4.5 Animation controls
- **Duration slider** under the preview: stretches or compresses
  the motion. This is the taste control — the same entrance at
  0.3 s reads as snappy, at 1.0 s as elegant. Caption entrances
  feel natural at roughly 0.2–0.5 s; exits at ~0.2 s.
- **Easing:** ease-in, ease-out, ease-in-out, linear, bounce,
  elastic. The pop/bounce feel comes from an ease-out with
  overshoot, not from a linear ramp. A keyframed slide-up that
  starts fast and settles slow (ease-out curve) is what reads as
  "professional" versus a robotic constant-speed move.
- **Per-word vs. per-line:** this is the key distinction for
  Cupcat. In the reference product, the three-slot animation
  applies to the **whole segment** (per-line/per-block). The
  per-word motion — each word popping or lighting as spoken —
  comes from the caption **style/template** (the word-highlight
  behaviour of §2), not from the animation slots. So the data
  model must keep them separate: `segment.animation` (In/Out/
  Loop, per segment) and `style.wordBehaviour` (none / highlight
  travels / one-word-at-a-time / fill-stays-lit, per word). A
  user must be able to combine them: e.g. a segment that pops in
  as a block, then lights word by word while it sits there.
- **Keyframes (advanced):** beyond presets, position, scale,
  rotation, and opacity can be keyframed per layer for custom
  motion (slide a word up while fading in; a small zoom punch on
  a beat). Keyframes are the escape hatch, not the default path.

### 4.6 What the animation picker shows, and how preview plays
- The picker is a **grid of small animated cards**, each card
  showing a short sample word rendered in the preset's motion.
  Hovering (desktop) or tapping (mobile) a card plays its motion
  on the sample word, live, in the card — the user sees the
  motion, not a static thumbnail. Clicking applies it to the
  selected layer immediately and the main canvas preview plays it.
- Tabs separate the three slots (In / Out / Loop); each tab shows
  only its own presets.
- A duration slider sits under the preview and updates the live
  preview as it moves.
- **Auto-playing template cards (requirement for Cupcat):** every
  card in the style/template browser must animate on its own as
  soon as it is visible — a looping miniature of the motion on
  sample text — so the user can compare styles by looking, not
  by tapping each one. Cards must not wait for hover to show
  their motion; hover/tap is for applying, not for discovering.
  Keep the miniature cheap: a 1–2 s loop, small canvas, paused
  when scrolled out of view.

## 5. The template / style browser

### 5.1 What it is
Two related but distinct browsers exist in the reference product
and must not be merged in Cupcat's UI:

1. **Caption style templates** — bundles for the caption track
   (font + colours + stroke/background + word behaviour + a
   segment animation). Applied to the whole caption track in one
   tap. Found in the caption generation/style panel, grouped
   under headings such as trending, glow, and aesthetic styles.
2. **Text templates** — decorative animated text overlays/titles
   (badges, banners, lower thirds, neon, 3D, gradient, retro,
   cartoon, and similar families), shown as a large scrollable
   grid (hundreds of entries) with filter tabs (all, animated,
   and various use-case groupings), plus a Recently Used /
   History section. These are for titles and overlays, not for
   the caption track.

### 5.2 Browser behaviour
- **Grid of animated cards** (see §4.6): each card loops its
  motion on sample text. The reference product shows a short
  sample word on every card so the style is readable at a glance.
- **Filter tabs / groups** along the top: an "All" view plus
  category groupings (by mood/use: bold, minimal, glow, playful,
  cinematic, social, and similar). Categories are a filter, not
  a separate library — the same template can appear under more
  than one.
- **Search:** a text search box at the top of font and template
  pickers; font entries are listed by name rendered in their own
  face.
- **Favourites:** a star/bookmark control on each font and each
  template; a Favourites section collects them. Recently Used
  is a separate, automatic list.
- **Preview before applying:** hovering/tapping a card plays its
  motion; selecting it applies it to the whole caption track and
  the main canvas plays the current segment with the new style.
  The user should be able to flip between two templates and
  compare them on the same segment without re-generating
  captions.
- **One-tap apply to all:** applying a template restyles every
  segment at once. Individual segments can then be overridden
  with the "apply to all" switch off (§3).
- **Paid markers:** in the reference product many templates carry
  a paid-tier badge; tapping one prompts an upgrade and blocks
  export on the free tier. Cupcat must mark any restricted item
  in the browser itself (badge on the card), never let a user
  build a whole edit around a style they cannot export.
- **No template, no problem:** the "plain" state (unstyled
  captions, or no animation) is always available as the first
  card — the user can always get back to a clean baseline.

### 5.3 Scale note
The reference product's libraries are very large (hundreds of
decorative text styles; a large downloadable font library on top
of bundled fonts). Cupcat does not need that scale on day one.
What matters behaviourally is the *structure* — grid + filters +
search + favourites + auto-playing cards + one-tap apply — with a
small, excellent, original set of styles. A dozen great original
caption styles beat a hundred mediocre ones.

## 6. Caption editing

### 6.1 The editing surface
Two views of the same data, kept in sync:

- **Timeline view:** caption segments as blocks on the caption
  track. Drag a block's edges to change start/end; drag the
  block to move it; click to select; double-click (desktop) or
  tap → Edit (mobile) to edit text.
- **List/transcript view ("Edit captions"):** the segments as a
  vertical list of editable lines, in order. Click a line and
  type the correction; changes save in real time. A batch mode
  lets the user tick several lines and edit/style them together.

### 6.2 Operations
| Operation | Behaviour |
|---|---|
| Edit text | Retype any word in a segment. Fixes the common
  recognition errors: names, numbers, slang, homophones.
  Punctuation and capitalisation are editable as text. |
| Split | Place the playhead inside a segment (or at a word
  boundary) and split: one segment becomes two, each keeping
  its own words and timings. Split at natural pauses/clauses,
  not mid-phrase. Keyboard: the reference product uses the
  scissors control / B key on desktop. |
| Merge | Join two adjacent segments into one. Use when segments
  flash by too quickly or break mid-phrase. |
| Adjust timing / duration | Drag either edge of a segment block on the timeline;
  or set start/end numerically in the list view. A segment
  must start close to when its speech begins and end shortly
  after its phrase finishes; segments that appear for a
  fraction of a second ("blink" captions) must be merged or
  extended. |
| Re-time after a cut | If the video is trimmed after generation, check every
  caption touching a cut point: text on both sides of the cut
  needs its timing re-verified (see §1.2). |
| Delete | Remove a single segment (e.g. a caption for a false start
  or a repeated filler). Deleting a segment does not shift
  the others. |
| Add (manual) | Insert a new segment at the playhead and type it (§1.4). |
| Line break | Press Enter inside a segment in the list view to break it
  into a new segment at that point (a quick split). |
| Style one / style all | See §3: the "apply to all" switch decides whether a
  style change hits one segment or the whole track. If a
  segment was previously detached (split/merged/imported with
  its own style), it may stop following track-wide changes —
  the UI must show that state and offer a reset-to-track-style. |
| Copy / paste style | Copy the full style bundle from one caption and paste it
  onto another (including onto a manual text clip). |
| Export | Export the caption track as a subtitle file (§1.4). |

### 6.3 Editing order (recommended pass)
The reference product's guides converge on one order, worth
encoding as a checklist in Cupcat's UI: (1) correct the words,
(2) fix punctuation, (3) fix segment breaks (split/merge),
(4) fix timing. Doing timing before words wastes work, because a
word correction can change where a break belongs.

### 6.4 Failure modes to handle gracefully
- Wrong language selected → gibberish transcript; the fix is
  re-generating with the right language, not editing word by word.
- No speech / music drowning speech → generation fails or returns
  near-empty; suggest lowering music, then re-generating.
- A segment that will not split → the playhead is outside the
  segment, or the segment is deselected; say so in the UI.
- A style change that only affects one caption → the "apply to
  all" switch is off, or that segment is detached; surface the
  switch state and a "re-attach" action rather than failing
  silently.

## 7. What makes a caption animation feel like the reference

This section is behavioural only — a feel specification Cupcat
can implement with original motion code. No preset, name, font,
or asset is reproduced.

1. **Word-locked, not time-locked.** The defining feel is that
   every visible change is locked to a *word*, not to a clock.
   The highlight steps at word starts; the pop lands on the
   stressed word; the phrase changes when the speech changes.
   A caption that animates on a fixed timer while the voice
   drifts feels wrong within seconds.
2. **Fast in, gone fast.** Entrances land in ~0.2–0.5 s; exits
   in ~0.2 s or are a hard cut. Nothing in a caption should take
   a full second to arrive. Slowness reads as lag, not elegance.
3. **Overshoot, then settle.** The signature pop is not a plain
   scale from 0 to 100%. It goes a few percent *past* resting
   size (or position) and settles back over ~0.1 s. That single
   overshoot is what separates the short-form feel from a plain
   fade/scale. Use an ease-out curve with overshoot for pops;
   linear ramps read as robotic.
4. **One thing moves at a time.** While a phrase is on screen,
   at most one word is "live" (bright / bigger). Everything else
   is quiet. The eye has exactly one place to look, and it is
   always the word being spoken.
5. **Short phrases, big type.** 1–3 words on screen, heavy
   weight, all-caps, filling most of the frame width. Small grey
   sentences at the bottom are a different product (accessibility
   subtitles); the short-form caption is a *performance* layer.
6. **Contrast is non-negotiable.** Heavy dark stroke, or a solid
   plate, or a strong shadow — one of them, always, so the text
   survives any frame underneath. The text never relies on the
   footage being dark.
7. **The phrase breathes between phrases.** A tiny gap — the old
   phrase clearing just as the new one lands — keeps the rhythm.
   Overlapping phrases (old still fading while new pops) feel
   cluttered; a hard cut on the phrase boundary feels punchy.
8. **Stagger, don't dump.** When a phrase enters as a block, its
   words/characters arrive staggered by a few frames each
   (typewriter-style or a quick cascade), not all at once. The
   stagger is short — the whole phrase is in within ~0.3 s.
9. **Restraint on loops.** Continuous motion (breathing, wave,
   flicker) is felt, not seen: a few percent of scale, a couple
   of pixels of drift. If the viewer notices the loop, it is too
   strong.
10. **Consistency across the video.** One style, one accent
    colour, one entrance, for the whole video. The style is the
    creator's signature; changing it mid-video breaks the spell.

## 8. Data model (minimum, for implementation)

```
CaptionTrack {
  segments: CaptionSegment[]
  style: CaptionStyle        // track-wide default
}
CaptionSegment {
  id, text: string
  startMs, endMs: number
  words: Word[]              // per-word timing
  styleOverride?: Partial<CaptionStyle>  // null = follows track
  animation: { in?: AnimationRef, out?: AnimationRef, loop?: AnimationRef }
}
Word { text: string, startMs: number, endMs: number }
CaptionStyle {
  fontFamily, fontSize, fontWeight, case: enum
  fillColor, accentColor: color
  stroke: { enabled, color, width }
  shadow: { enabled, color, blur, distance, angle, opacity }
  glow: { enabled, color, intensity, range }
  background: { enabled, color, opacity, cornerRadius, padding,
                mode: per-segment | per-active-word }
  lineSpacing, letterSpacing
  alignH, alignV, position: { x, y } | preset
  rotation, opacity
  wordsPerFrame: number      // 1 | 2-3 | phrase
  wordBehaviour: none | highlight-travels | one-at-a-time | fill-stays-lit
}
AnimationRef { id, durationMs, easing: enum }
```

Notes:
- `wordBehaviour` and `animation` are separate fields (§4.5).
- Rendering is driven by `words[].startMs/endMs` at frame
  accuracy; the active word at time *t* is the word whose
  interval contains *t*.
- Export writes `CaptionTrack` to a subtitle file; manual text
  clips are not part of that export.
- Transcription itself is out of scope for this spec: Cupcat
  needs a speech-to-text provider (local or cloud) that returns
  per-word timestamps, or an SRT import path as the first
  milestone. Without word timestamps, only per-segment animation
  is possible.

## 9. Open questions / things to verify by using the reference
- Exact menu home for Auto captions varies by version/platform
  (Captions vs. Text) — Cupcat should choose one and not move it.
- Whether a given style's highlight is "travels and returns to
  muted" vs. "fill stays lit" is per-template and not documented
  anywhere public; verify by watching a rendered example, and
  expose both as explicit modes in Cupcat rather than guessing.
- The reference product's auto-caption availability (free vs.
  paid tier) varies by region, platform, and version; do not
  treat any single report as current.

## Sources consulted (2026-11-29)
Public help/creator pages and independent tutorial guides for the
reference product (auto-caption flow, word-by-word caption guides,
animation guides, caption editing guides, and a community-written
desktop feature survey). All content above is paraphrased;
no text, names, or assets were copied.
