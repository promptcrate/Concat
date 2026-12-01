struct Params { amount: f32, rays: f32 }

// Starburst: rays of light bursting from the middle of the frame, a bright
// core where they meet, the picture shining through them.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let n = clamp(round(params.rays), 4.0, 16.0);
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let ang = atan2(p.y, p.x);
    let ray = pow(0.5 + 0.5 * cos(ang * n), 6.0);
    let d = length(p);
    let fall = exp(-d * 2.5);
    let core = exp(-d * d * 18.0);
    let glow = (ray * fall * 0.8 + core) * a;
    let c = sample(uv);
    return vec4<f32>(screen(c.rgb, vec3<f32>(1.0, 0.98, 0.9) * glow), c.a);
}
