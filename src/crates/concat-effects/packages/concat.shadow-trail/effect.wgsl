// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Shadow Trail: Dark trailing shadows: contrast lifted, the shadows leaning cold blue.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7200.0);
    g = saturation(g, 0.85);
    g = contrast(g, 1.15);
    g = split_tone(g, vec3<f32>(-0.04, -0.02, 0.02), vec3<f32>(0.0, 0.0, 0.01), 0.7);
    g = film_curve(g, 0.3, 0.15);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
