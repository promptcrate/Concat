struct Params { amount: f32, rays: f32 }

// God Rays: shafts of light fanning down from a bright point above the
// frame, brighter where the shafts fall, fading with distance.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let n = clamp(round(params.rays), 4.0, 24.0);
    let light = vec2<f32>(0.5, -0.1);
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - light) * vec2<f32>(aspect, 1.0);
    let ang = atan2(p.y, p.x);
    let ray = 0.5 + 0.5 * cos(ang * n);
    let d = length(p);
    let fall = exp(-d * 1.8);
    let glow = pow(ray, 3.0) * fall * a * 0.9;
    let c = sample(uv);
    return vec4<f32>(screen(c.rgb, vec3<f32>(1.0, 0.95, 0.8) * glow), c.a);
}
