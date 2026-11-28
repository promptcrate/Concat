struct Params { progress: f32 }

// A title word by word: the reveal map holds each word's order across
// the clip, 0 for the first word and 1 for the last, and 0 wherever no
// word was painted, so the gate below is always open off a title and
// over its background. A word whose order is past `progress` is hidden
// — its alpha is zero — and a word at or before it is shown as painted.
//
// The map encodes word order only, so this is visibility gating and
// nothing more: no word scales, pops or moves here, and the keys a
// caption is given are an even split across its length, not timed to
// the spoken words. That timing is a later step; until then a caption
// reveals its words steadily from its first frame to its last.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let shown = select(0.0, 1.0, reveal_order(uv) <= params.progress);
    return vec4<f32>(c.rgb, c.a * shown);
}
