struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = matte(c.rgb, 0.06, 0.96);
    g = white_balance(g, 6000.0);
    g = saturation(g, 0.9);
    g = contrast(g, 0.85);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
