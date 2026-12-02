// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Muted Sage Peel: A muted sage peel-framed print: the green band kept soft, a fade, dark edges.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7400.0);
    g = saturation(g, 0.85);
    g = hsl_band(g, 110, 70, 0, 1.1, 1.0);
    g = fade(g, 0.05);
    g = vignette(g, uv, 0.3);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
