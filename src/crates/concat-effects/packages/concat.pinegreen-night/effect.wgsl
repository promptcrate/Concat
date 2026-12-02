// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Pinegreen Night: Deep green night, the green band kept rich and the highlights held down.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7500.0);
    g = saturation(g, 0.9);
    g = hsl_band(g, 130, 90, 0, 1.2, 0.95);
    g = contrast(g, 1.1);
    g = film_curve(g, 0.3, 0.15);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
