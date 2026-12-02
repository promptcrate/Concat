// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Dusk Stars: Dusky blue night, contrast lifted and the shadows leaning blue.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 9000.0);
    g = saturation(g, 0.85);
    g = contrast(g, 1.15);
    g = split_tone(g, vec3<f32>(-0.03, -0.01, 0.06), vec3<f32>(0.0, 0.0, 0.03), 0.7);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
