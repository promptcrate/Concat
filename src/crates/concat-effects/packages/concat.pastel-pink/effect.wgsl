struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = matte(c.rgb, 0.05, 0.97);
    g = split_tone(g, vec3<f32>(0.05, 0.0, 0.02), vec3<f32>(0.06, 0.0, 0.03), 0.9);
    g = saturation(g, 0.9);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
