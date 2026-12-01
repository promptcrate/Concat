struct Params { amount: f32, speed: f32 }

// Swing: the whole frame swaying like a pendulum about its middle, turning
// a little each way on a slow beat, the picture enlarged just enough that
// no turn shows an edge.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let rate = 0.3 + clamp(params.speed, 0.0, 100.0) / 100.0 * 1.2;
    let angle = sin(frame.clip_time * 6.28318531 * rate) * 0.12 * a;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let turn = vec2<f32>(cos(angle), sin(angle));
    let q = vec2<f32>(turn.x * p.x - turn.y * p.y, turn.y * p.x + turn.x * p.y);
    return sample(q / vec2<f32>(aspect, 1.0) / 1.12 + vec2<f32>(0.5));
}
