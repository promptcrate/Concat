// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Soft Mist Blue: Misty blue: faded, cool, a blue lean in the midtones and the contrast eased.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 8600.0);
    g = saturation(g, 0.85);
    g = fade(g, 0.08);
    g = tint_midtones(g, vec3<f32>(-0.02, 0.01, 0.05), 0.6);
    g = contrast(g, 0.95);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
