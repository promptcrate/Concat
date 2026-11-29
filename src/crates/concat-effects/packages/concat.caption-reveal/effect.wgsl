struct Params { progress: f32, word_step: f32, highlight: f32, soften: f32, slide: f32, flash: f32 }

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
// arrival. All three are per word, driven by the same `progress` the
// reveal already rides on - no word scales, pops or moves in the
// picture itself, because the title is one baked picture and this
// shader can only change its pixels where they are.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let order = reveal_order(uv);
    let is_word = order < 0.999;
    let step = max(params.word_step, 0.001);
    // How far past this word's arrival `progress` has travelled, in
    // words: below 0 the word has not arrived yet.
    let age = (params.progress - order) / step;
    var alpha = 1.0;
    if (is_word && age < 0.0) {
        alpha = 0.0;
    } else if (is_word && params.soften > 0.0) {
        alpha = clamp(age / params.soften, 0.0, 1.0);
    }
    // A word still arriving samples from just below its place, so it
    // slides up as it settles; a settled word samples where it sits.
    var at = uv;
    if (is_word && params.slide > 0.0 && age >= 0.0 && age < 1.0) {
        let settle = 1.0 - age;
        at = vec2<f32>(uv.x, uv.y + settle * settle * params.slide * 0.02);
    }
    var c = sample(at);
    if (is_word && params.highlight > 0.0 && params.word_step > 0.0 && age >= 0.0) {
        // The word being spoken: the latest whose arrival `progress`
        // has reached, clamped to the last word once all have arrived.
        let count = max(floor(1.0 / step + 0.5), 1.0);
        let live = min(floor(params.progress / step), count - 1.0) * step;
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
    if (is_word && params.flash > 0.0 && age >= 0.0 && age < 1.0) {
        c = vec4<f32>(c.rgb * (1.0 + params.flash * 0.35 * (1.0 - age)), c.a);
    }
    return vec4<f32>(c.rgb, c.a * alpha);
}
