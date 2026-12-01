struct Params { amount: f32 }

// Purple Negative: the picture turned into its own negative and tinted
// purple, shadows going violet and lights going pale lilac.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let c = sample(uv);
    let neg = vec3<f32>(1.0) - c.rgb;
    let tinted = neg * vec3<f32>(0.85, 0.55, 1.0);
    return vec4<f32>(mix(c.rgb, tinted, a), c.a);
}
