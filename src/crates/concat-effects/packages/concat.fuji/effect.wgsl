struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = film_curve(c.rgb, 0.4, 0.35);
    g = matte(g, 0.03, 0.98);
    g = hsl_band(g, 120.0, 80.0, 5.0, 1.1, 1.0);
    g = saturation(g, 0.95);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
