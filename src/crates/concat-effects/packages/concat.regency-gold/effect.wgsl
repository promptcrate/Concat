// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Regency Gold: Golden period light, warm shadows and bright gold highlights.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5600.0);
    g = saturation(g, 1.1);
    g = split_tone(g, vec3<f32>(0.05, 0.02, -0.05), vec3<f32>(0.1, 0.05, -0.02), 0.8);
    g = s_curve(g, 0.2);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
