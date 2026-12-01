struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(c.rgb, 8500.0);
    g = saturation(g, 0.75);
    g = film_curve(g, 0.3, 0.3);
    g = split_tone(g, vec3<f32>(-0.02, 0.0, 0.05), vec3<f32>(0.0, 0.0, 0.02), 0.6);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
