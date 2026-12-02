// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Bleach Quad: Four screens with a bleach look: the picture tiled four ways, contrast high, colour drained.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = sample(fract(uv * 2.0)).rgb;
    g = saturation(g, 0.55);
    g = contrast(g, 1.15);
    g = fade(g, 0.04);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
