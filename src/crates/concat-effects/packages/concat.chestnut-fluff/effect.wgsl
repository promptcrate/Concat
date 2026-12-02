// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Chestnut Fluff: Warm brown shadows and a soft lift, chestnut tones held brown rather than black.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5800.0);
    g = split_tone(g, vec3<f32>(0.08, 0.02, -0.04), vec3<f32>(0.04, 0.01, -0.01), 0.7);
    g = saturation(g, 1.05);
    g = matte(g, 0.02, 0.99);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
