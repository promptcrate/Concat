struct Params { size: f32, blur: f32 }

// Square Blur: blur confined to a square in the middle of the frame, the
// picture outside it left sharp.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let half = 0.1 + clamp(params.size, 0.0, 100.0) / 100.0 * 0.35;
    let d = max(abs(uv.x - 0.5), abs(uv.y - 0.5));
    let inside = 1.0 - smoothstep(half, half + 0.02, d);
    let soft = soften(uv, 1.0 + clamp(params.blur, 0.0, 100.0) / 100.0 * 7.0);
    return vec4<f32>(mix(c.rgb, soft, inside), c.a);
}
