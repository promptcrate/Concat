struct Params { amount: f32, length: f32 }

// Vignette Flash: darkened corners drawing the eye to the middle, struck
// by one burst of light at the start of the clip that fades back.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let t = max(frame.clip_time, 0.0);
    let len = 0.1 + clamp(params.length, 0.0, 100.0) / 100.0 * 1.4;
    let q = clamp(t / len, 0.0, 1.0);
    let flash = (1.0 - q) * (1.0 - q) * a;
    let c = sample(uv);
    var out = vignette(c.rgb, uv, 0.55);
    out = screen(out, vec3<f32>(flash));
    return vec4<f32>(out, c.a);
}
