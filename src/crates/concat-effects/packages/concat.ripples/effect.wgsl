struct Params { amount: f32, speed: f32 }

// Ripples: rings spreading from the middle of the frame, the picture
// bending a little as each ring passes, like a stone dropped in water.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let rate = 1.0 + clamp(params.speed, 0.0, 100.0) / 100.0 * 5.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let wave = sin(r * 28.0 - frame.time * rate);
    let shift = wave * 0.012 * a * exp(-r * 1.5);
    let dir = select(vec2<f32>(0.0), p / max(r, 1e-4), r > 1e-4);
    return sample(uv + dir * shift / vec2<f32>(aspect, 1.0));
}
