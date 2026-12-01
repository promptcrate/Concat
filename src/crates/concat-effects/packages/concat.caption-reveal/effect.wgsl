struct Params { progress: f32, word_step: f32, highlight: f32, soften: f32, slide: f32, flash: f32, reverse: f32, wipe: f32, word_group: f32, slide_alt: f32, wave: f32, stagger: f32, stagger_dir: f32 }

// A title word by word: the reveal map holds each word's order across
// the clip, 0 for the first word and `(n - 1) / n` for the last of `n`
// words, and 1.0 wherever no word was painted, so the gate below is
// always open off a title and over its background. A word whose order
// is past `progress` is hidden - its alpha is zero - and a word at or
// before it is shown as painted.
//
// The keys a caption is given step at the words' own starts where the
// caption keeps its timings, evenly where it does not, so the reveal
// follows the speech rather than a clock. `word_step` is one over the
// word count: from `progress` and the step the shader finds the word
// being spoken - the latest whose arrival `progress` has reached - and
// `highlight` says what to do with it: 0 leaves every revealed word
// alike, 1 brightens the spoken word and dims the rest back down, 2
// keeps the spoken words lit like a fill growing across the phrase.
// `soften` fades a word in over the first part of its span instead of
// switching it on whole, `slide` lets it rise from just below its
// place as it arrives, and `flash` gives it a brief brightness on
// arrival. `reverse` turns the arrival round: a word arrives when
// `progress` reaches one minus its order, so the words come in
// last-first, the backspace gate. `wipe` replaces the word gate with a
// spatial one: the whole picture is uncovered edge to edge - 1 left to
// right, 2 right to left, 3 top to bottom, 4 bottom to top - so a wipe
// entry carries no word arrival fx, and the two gates never run at
// once. `wave` bobs each word up and down on a phase that steps along
// the words as `progress` runs, so the bob travels down the line; it is
// a resample like the slide, never a glyph move. All three are per
// word, driven by the same `progress` the reveal already rides on - no
// word scales, pops or moves in the picture itself, because the title
// is one baked picture and this shader can only change its pixels
// where they are.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let order = reveal_order(uv);
    let is_word = order < 0.999;
    let step = max(params.word_step, 0.001);
    // The progress at which this word arrives: its order going
    // forward, or one minus its order going back.
    var arrive = order;
    if (params.reverse > 0.5) {
        arrive = 1.0 - order;
    }
    // Grouped: the words arrive in groups of `word_group`, sharing
    // one arrival - the first word's, going forward, or the last
    // word's, going back, so a group of 2 then 1 falls out of the
    // last partial group on its own.
    if (params.word_group > 1.5) {
        let span = params.word_group * step;
        let base = floor(order / span) * span;
        if (params.reverse > 0.5) {
            arrive = 1.0 - (base + span) + step;
        } else {
            arrive = base;
        }
    }
    // How far past this word's arrival `progress` has travelled, in
    // words: below 0 the word has not arrived yet.
    let age = (params.progress - arrive) / step;
    var alpha = 1.0;
    if (params.wipe > 0.5) {
        // A wipe reads the pixel's place, not its word: the picture is
        // uncovered edge to edge, plate and all, so the gate runs over
        // every pixel alike and the word gate below never runs.
        var shown = false;
        if (params.wipe < 1.5) {
            shown = uv.x <= params.progress;
        } else if (params.wipe < 2.5) {
            shown = uv.x >= 1.0 - params.progress;
        } else if (params.wipe < 3.5) {
            shown = uv.y <= params.progress;
        } else {
            shown = uv.y >= 1.0 - params.progress;
        }
        if (!shown) {
            alpha = 0.0;
        }
    } else if (is_word && age < 0.0) {
        alpha = 0.0;
    } else if (is_word && params.soften > 0.0) {
        alpha = clamp(age / params.soften, 0.0, 1.0);
    }
    // A word still arriving samples from just below its place, so it
    // slides up as it settles; a settled word samples where it sits.
    // Alternating, even words rise from below and odd words drop from
    // above, by the word's index in the reveal map.
    var at = uv;
    if (is_word && params.wipe < 0.5 && params.slide > 0.0 && age >= 0.0 && age < 1.0) {
        let settle = 1.0 - age;
        var dir = 1.0;
        if (params.slide_alt > 0.5) {
            let index = floor(order / step + 0.5);
            if (index - floor(index * 0.5) * 2.0 > 0.5) {
                dir = -1.0;
            }
        }
        at = vec2<f32>(uv.x, uv.y + dir * settle * settle * params.slide * 0.02);
    }
    // A travelling wave: each word bobs by a phase that steps along
    // the words as `progress` runs - a quarter turn per word, two
    // travels over the caption - so the bob runs down the line.
    if (is_word && params.wipe < 0.5 && params.wave > 0.0) {
        let index = floor(order / step + 0.5);
        let phase = 6.2831855 * (index * 0.25 - params.progress * 2.0);
        at = vec2<f32>(at.x, at.y + params.wave * 0.02 * sin(phase));
    }
    // A staggered entrance: each word travels in as it arrives, one
    // after another down the line, instead of the whole line moving at
    // once. The offset runs over the word's first span after arrival
    // (age in [0, 1)), easing out as it settles; a settled word
    // samples where it sits. Direction is the entrance's: 0 up (rise
    // from below), 1 down (drop from above), 2 left (slide in from
    // the left), 3 right (slide in from the right). Alternating flips
    // it by word parity, like the slide. A scale or rotation entrance
    // has no per-word form here — the baked picture carries no word
    // rectangles — so those entrances rise instead, and the whole-clip
    // Pose entrance is dropped for a staggering caption, so the line
    // is not moved twice.
    if (is_word && params.wipe < 0.5 && params.stagger > 0.0 && age >= 0.0 && age < 1.0) {
        let settle = 1.0 - age;
        var dir = params.stagger_dir;
        if (params.slide_alt > 0.5) {
            let index = floor(order / step + 0.5);
            if (index - floor(index * 0.5) * 2.0 > 0.5) {
                if (dir < 0.5) { dir = 1.0; } else if (dir < 1.5) { dir = 0.0; }
                else if (dir < 2.5) { dir = 3.0; } else { dir = 2.0; }
            }
        }
        let push = settle * settle * params.stagger * 0.02;
        if (dir < 0.5) {
            at = vec2<f32>(at.x, at.y + push);
        } else if (dir < 1.5) {
            at = vec2<f32>(at.x, at.y - push);
        } else if (dir < 2.5) {
            at = vec2<f32>(at.x - push, at.y);
        } else {
            at = vec2<f32>(at.x + push, at.y);
        }
    }
    var c = sample(at);
    if (is_word && params.wipe < 0.5 && params.highlight > 0.0 && params.word_step > 0.0 && age >= 0.0) {
        // The word being spoken: the latest whose arrival `progress`
        // has reached, clamped to the last word once all have arrived.
        // Forward the arrivals run 0..(n-1)/n; reversed they run
        // 1/n..1, so the clamp lands on the first word instead.
        let count = max(floor(1.0 / step + 0.5), 1.0);
        var live = min(floor(params.progress / step), count - 1.0) * step;
        if (params.reverse > 0.5) {
            live = 1.0 - min(floor(params.progress / step), count) * step;
        }
        let is_active = abs(order - live) <= step * 0.5 + 0.01;
        if (is_active) {
            c = vec4<f32>(c.rgb * 1.3, c.a);
        } else if (params.highlight < 1.5 && age >= 1.0) {
            // Travel: only the spoken word is full; the words already
            // spoken dim back down. Fill (highlight 2) keeps them lit,
            // so nothing dims here.
            c = vec4<f32>(c.rgb, c.a * 0.45);
        }
    }
    // A word just arrived flashes brighter for its first span.
    if (is_word && params.wipe < 0.5 && params.flash > 0.0 && age >= 0.0 && age < 1.0) {
        c = vec4<f32>(c.rgb * (1.0 + params.flash * 0.35 * (1.0 - age)), c.a);
    }
    return vec4<f32>(c.rgb, c.a * alpha);
}
