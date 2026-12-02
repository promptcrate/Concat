// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Antique Exposure: Faded antique print: the blacks lifted high, the whites pulled down, colour drained.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6600.0);
    g = saturation(g, 0.8);
    g = matte(g, 0.06, 0.94);
    g = fade(g, 0.08);
    g = s_curve(g, 0.05);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
