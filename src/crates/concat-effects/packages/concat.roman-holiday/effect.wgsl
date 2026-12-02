// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Roman Holiday: Sunny vintage Rome: warm, a gentle film curve and a warm blush in the middle.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5800.0);
    g = saturation(g, 1.15);
    g = film_curve(g, 0.3, 0.25);
    g = matte(g, 0.03, 0.98);
    g = tint_midtones(g, vec3<f32>(0.05, 0.02, -0.03), 0.5);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
