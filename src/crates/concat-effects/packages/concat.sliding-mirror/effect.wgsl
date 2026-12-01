struct Params { amount: f32, speed: f32 }

// Sliding Mirror: a mirror line travelling across the frame, the picture
// on one side reflected in the other, a bright seam where they meet.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let rate = 0.3 + clamp(params.speed, 0.0, 100.0) / 100.0 * 0.7;
    let m = fract(frame.clip_time * rate);
    var at = uv;
    if (uv.x < m) {
        at.x = 2.0 * m - uv.x;
    }
    let c = sample(at);
    let seam = 1.0 - smoothstep(0.0, 0.01, abs(uv.x - m));
    return vec4<f32>(screen(c.rgb, vec3<f32>(seam * 0.25 * a)), c.a);
}
