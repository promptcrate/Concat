// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Filmic Red: Red film: the red band pushed, a film curve over the whole picture.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6200.0);
    g = saturation(g, 1.1);
    g = hsl_band(g, 10, 50, 0, 1.25, 1.0);
    g = film_curve(g, 0.3, 0.3);
    g = contrast(g, 1.05);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
