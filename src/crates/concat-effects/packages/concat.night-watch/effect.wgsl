struct Params { amount: f32, lines: f32 }

// Night Watch: night vision green, the picture through a mono green
// scope, grainy, lined and dark at the corners.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let ln = clamp(params.lines, 0.0, 100.0) / 100.0;
    let c = sample(uv);
    let g = mono(c.rgb, vec3<f32>(0.3, 0.6, 0.1));
    var nv = vec3<f32>(g.r * 0.25, g.r * 1.0, g.r * 0.35);
    nv = nv + grain_at(uv, a * 0.12);
    let row = fract(uv.y * frame.size.y / 2.0);
    nv = nv * (1.0 - ln * 0.25 * step(0.5, row));
    nv = vignette(nv, uv, 0.5 * a);
    return vec4<f32>(mix(c.rgb, nv, a), c.a);
}
