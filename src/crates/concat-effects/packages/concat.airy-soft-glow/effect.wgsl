// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Airy Soft Glow: Airy glow: lifted blacks, a soft S-curve, the whites kept clean.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7200.0);
    g = saturation(g, 1.0);
    g = fade(g, 0.07);
    g = s_curve(g, 0.1);
    g = matte(g, 0.02, 0.99);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
