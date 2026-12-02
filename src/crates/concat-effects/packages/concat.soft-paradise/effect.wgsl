// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Soft Paradise: Tropical soft: cyan seas kept rich, colour lifted, a soft fade.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6600.0);
    g = saturation(g, 1.2);
    g = vibrance(g, 0.2);
    g = fade(g, 0.05);
    g = hsl_band(g, 190, 70, 0, 1.1, 1.0);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
