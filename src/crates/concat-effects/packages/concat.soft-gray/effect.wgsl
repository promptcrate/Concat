// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Soft Gray: Soft grey: most of the colour out, the blacks lifted and the contrast eased.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = saturation(g, 0.35);
    g = fade(g, 0.05);
    g = contrast(g, 0.95);
    g = matte(g, 0.02, 0.98);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
