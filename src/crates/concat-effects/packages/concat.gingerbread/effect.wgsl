// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Gingerbread: Warm spicy brown: deep brown shadows, gold highlights, a soft S-curve.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5400.0);
    g = saturation(g, 1.15);
    g = split_tone(g, vec3<f32>(0.09, 0.03, -0.05), vec3<f32>(0.05, 0.02, -0.02), 0.7);
    g = s_curve(g, 0.15);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
