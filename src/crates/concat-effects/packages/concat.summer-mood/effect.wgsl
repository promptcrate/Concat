struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(c.rgb, 7200.0);
    g = saturation(g, 1.15);
    g = s_curve(g, 0.2);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
