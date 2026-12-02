// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Low-key Peel: A low-key peel-framed print: dark, contrast lifted, a film toe, dark edges.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7200.0);
    g = saturation(g, 0.85);
    g = contrast(g, 1.2);
    g = film_curve(g, 0.35, 0.2);
    g = vignette(g, uv, 0.45);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
