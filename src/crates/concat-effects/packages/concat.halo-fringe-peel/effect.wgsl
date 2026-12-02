// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Halo Fringe Peel: A peel-framed print with a bright halo at the edges, warm and soft.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6800.0);
    g = saturation(g, 1.0);
    g = fade(g, 0.05);
    g = vignette(g, uv, 0.35);
    g = tint_midtones(g, vec3<f32>(0.02, 0.0, 0.02), 0.4);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
