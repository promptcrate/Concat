// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Soft Fall: Soft autumn: faded warm, a gentle film curve and a warm blush in the middle.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6000.0);
    g = saturation(g, 1.0);
    g = fade(g, 0.07);
    g = film_curve(g, 0.25, 0.25);
    g = tint_midtones(g, vec3<f32>(0.04, 0.01, -0.02), 0.5);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
