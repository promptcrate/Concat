struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(c.rgb, 5200.0);
    g = hsl_band(g, 30.0, 60.0, 5.0, 1.25, 1.05);
    g = s_curve(g, 0.25);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
