struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(c.rgb, 4800.0);
    g = halation(uv, g, 0.6, 3.0, vec3<f32>(1.0, 0.85, 0.6), 0.5);
    g = saturation(g, 1.1);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
