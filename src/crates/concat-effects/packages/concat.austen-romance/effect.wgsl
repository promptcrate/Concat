// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Austen Romance: Soft period romance: gentle film curve, milky blacks, a warm blush in the middle.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6200.0);
    g = saturation(g, 0.9);
    g = film_curve(g, 0.3, 0.3);
    g = matte(g, 0.04, 0.97);
    g = tint_midtones(g, vec3<f32>(0.04, 0.01, -0.02), 0.5);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
