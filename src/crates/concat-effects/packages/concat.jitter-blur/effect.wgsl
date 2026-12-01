struct Params { amount: f32, speed: f32 }

// Jitter Blur: the picture juddering a few pixels and smearing along its
// own shake, never settling, never sharp.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let rate = 4.0 + clamp(params.speed, 0.0, 100.0) / 100.0 * 20.0;
    let t = frame.clip_time * rate;
    let jit = vec2<f32>(sin(t * 1.7) + sin(t * 3.1) * 0.5, cos(t * 1.3) + sin(t * 2.7) * 0.5) * 0.008 * a;
    let dir = normalize(select(vec2<f32>(1.0, 0.0), jit, length(jit) > 1e-5));
    let c = sample(uv);
    var sum = vec3<f32>(0.0);
    for (var k = -2; k <= 2; k++) {
        sum += sample(uv + jit + dir * f32(k) * 0.004 * a).rgb;
    }
    return vec4<f32>(sum / 5.0, c.a);
}
