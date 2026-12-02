// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Autumn Film: Autumn on film: warm, the orange band pushed, a film curve over the top.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5800.0);
    g = saturation(g, 1.2);
    g = film_curve(g, 0.35, 0.3);
    g = hsl_band(g, 30, 60, 0, 1.15, 1.0);
    g = matte(g, 0.03, 0.98);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
