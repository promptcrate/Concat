// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Muted Peel: A muted peel-framed print: colour held back, a soft fade, dark edges.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7000.0);
    g = saturation(g, 0.8);
    g = fade(g, 0.06);
    g = vignette(g, uv, 0.3);
    g = contrast(g, 0.95);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
