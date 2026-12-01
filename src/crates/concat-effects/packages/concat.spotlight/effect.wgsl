struct Params { amount: f32, size: f32 }

// Spotlight: one wide pool of warm light thrown on the middle of the
// picture, the rest of the frame falling away into dark.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let r = 0.15 + clamp(params.size, 0.0, 100.0) / 100.0 * 0.45;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let d = length(p);
    let spot = 1.0 - smoothstep(r * 0.6, r, d);
    let c = sample(uv);
    var out = c.rgb * (1.0 - 0.85 * a * (1.0 - spot));
    out = out + vec3<f32>(1.0, 0.95, 0.85) * spot * spot * 0.35 * a;
    return vec4<f32>(out, c.a);
}
