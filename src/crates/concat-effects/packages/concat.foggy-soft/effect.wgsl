// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Foggy Soft: Foggy: most of the contrast out, a heavy fade, the blacks lifted high.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7600.0);
    g = saturation(g, 0.8);
    g = fade(g, 0.12);
    g = contrast(g, 0.9);
    g = matte(g, 0.04, 0.97);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
