// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Bronze Highlight: Bronze shadows with bright warm highlights, skin kept glowing rather than flat.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5600.0);
    g = split_tone(g, vec3<f32>(0.07, 0.02, -0.03), vec3<f32>(0.12, 0.06, -0.02), 0.8);
    g = saturation(g, 1.1);
    g = contrast(g, 1.05);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
