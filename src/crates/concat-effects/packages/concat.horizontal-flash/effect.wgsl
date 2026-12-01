struct Params { amount: f32, speed: f32 }

// Horizontal Flash: a band of light sweeping across the frame from left
// to right, again and again, brightening what it passes over.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let rate = 0.25 + clamp(params.speed, 0.0, 100.0) / 100.0 * 1.75;
    let x = fract(frame.clip_time * rate);
    let band = 1.0 - smoothstep(0.0, 0.18, abs(uv.x - x));
    let c = sample(uv);
    return vec4<f32>(screen(c.rgb, vec3<f32>(1.0) * band * a), c.a);
}
