struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(c.rgb, 5600.0);
    g = split_tone(g, vec3<f32>(0.10, 0.02, -0.06), vec3<f32>(0.06, 0.02, -0.02), 0.8);
    g = saturation(g, 1.1);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
