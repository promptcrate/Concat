struct Params { amount: f32, lines: f32 }

// TV Crackle: a failing television, static dancing over the picture,
// scan lines across it and a faint bright band rolling slowly upward.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let ln = clamp(params.lines, 0.0, 100.0) / 100.0;
    let c = sample(uv);
    var out = c.rgb + grain_at(uv, a * 0.35);
    let row = fract(uv.y * frame.size.y / 5.0);
    out = out * (1.0 - ln * 0.22 * step(0.5, row));
    let roll = fract(frame.time * 0.11);
    let d = (uv.y - roll) * 30.0;
    let band = exp(-d * d);
    out = out + vec3<f32>(band * 0.12 * a);
    return vec4<f32>(out, c.a);
}
