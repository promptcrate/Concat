struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(c.rgb, 9000.0);
    g = hsl_band(g, 90.0, 90.0, -10.0, 1.15, 1.0);
    g = saturation(g, 0.95);
    g = s_curve(g, 0.15);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
