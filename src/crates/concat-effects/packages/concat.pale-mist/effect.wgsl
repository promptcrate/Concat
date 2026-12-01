struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = matte(c.rgb, 0.10, 0.92);
    g = saturation(g, 0.75);
    g = white_balance(g, 7500.0);
    g = fade(g, 0.05);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
