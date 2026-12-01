struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = split_tone(c.rgb, vec3<f32>(0.08, -0.02, 0.0), vec3<f32>(0.05, -0.01, 0.02), 1.0);
    g = saturation(g, 1.1);
    g = s_curve(g, 0.3);
    g = film_curve(g, 0.25, 0.15);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
