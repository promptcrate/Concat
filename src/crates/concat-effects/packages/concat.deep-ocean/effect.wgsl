struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(c.rgb, 12000.0);
    g = hsl_band(g, 200.0, 80.0, -5.0, 1.3, 0.95);
    g = saturation(g, 1.1);
    g = film_curve(g, 0.35, 0.2);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
