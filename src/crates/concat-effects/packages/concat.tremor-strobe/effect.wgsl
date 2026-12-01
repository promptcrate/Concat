struct Params { amount: f32, speed: f32 }

// Tremor Strobe: the picture trembling and strobing, bright then dim on a
// fast beat, the way a light flickers in a loud room.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let rate = 2.0 + clamp(params.speed, 0.0, 100.0) / 100.0 * 10.0;
    let phase = fract(frame.clip_time * rate);
    let on = step(phase, 0.5);
    let jit = vec2<f32>(sin(frame.clip_time * 43.0), cos(frame.clip_time * 37.0)) * 0.006 * a;
    let c = sample(uv + jit);
    let dim = mix(1.0 - 0.55 * a, 1.0, on);
    return vec4<f32>(c.rgb * dim, c.a);
}
