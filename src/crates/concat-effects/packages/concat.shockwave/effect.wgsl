struct Params { amount: f32, speed: f32 }

// Shockwave: a ring of force spreading from the middle of the frame, the
// picture pushed aside as it passes and lit bright along its edge.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let rate = 0.4 + clamp(params.speed, 0.0, 100.0) / 100.0 * 1.1;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let front = fract(frame.clip_time * rate) * 0.9;
    let dd = (r - front) * 22.0;
    let band = exp(-dd * dd);
    let push = band * 0.05 * a;
    let dir = select(vec2<f32>(0.0), p / max(r, 1e-4), r > 1e-4);
    let c = sample(uv - dir * push / vec2<f32>(aspect, 1.0));
    let lit = screen(c.rgb, vec3<f32>(1.0, 0.98, 0.9) * band * 0.7 * a);
    return vec4<f32>(lit, c.a);
}
