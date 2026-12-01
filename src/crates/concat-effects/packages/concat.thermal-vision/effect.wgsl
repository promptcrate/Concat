struct Params { amount: f32 }

// Thermal Vision: the picture read as heat, black to deep red to orange
// to yellow to white by brightness, the hottest parts white.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let c = sample(uv);
    let l = clamp(luma(c.rgb), 0.0, 1.0);
    var heat = vec3<f32>(0.0);
    if (l < 0.25) {
        heat = mix(vec3<f32>(0.02, 0.0, 0.08), vec3<f32>(0.75, 0.05, 0.05), l / 0.25);
    } else if (l < 0.5) {
        heat = mix(vec3<f32>(0.75, 0.05, 0.05), vec3<f32>(1.0, 0.45, 0.0), (l - 0.25) / 0.25);
    } else if (l < 0.75) {
        heat = mix(vec3<f32>(1.0, 0.45, 0.0), vec3<f32>(1.0, 0.9, 0.1), (l - 0.5) / 0.25);
    } else {
        heat = mix(vec3<f32>(1.0, 0.9, 0.1), vec3<f32>(1.0), (l - 0.75) / 0.25);
    }
    return vec4<f32>(mix(c.rgb, heat, a), c.a);
}
