// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Vintage Peel: A vintage peel-framed print: a film curve, milky blacks, dark edges.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6200.0);
    g = saturation(g, 0.85);
    g = film_curve(g, 0.4, 0.3);
    g = matte(g, 0.04, 0.96);
    g = vignette(g, uv, 0.35);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
