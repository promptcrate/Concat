// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Fairytale Picnic: Soft and warm with lifted shadows and a blush in the midtones, the picture as a storybook picnic feels.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6800.0);
    g = saturation(g, 1.1);
    g = s_curve(g, 0.15);
    g = fade(g, 0.06);
    g = tint_midtones(g, vec3<f32>(0.05, 0.0, 0.02), 0.5);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
