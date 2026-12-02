// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Red Tea: Warm red tea: the red band pushed, brown shadows, gold highlights.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5600.0);
    g = saturation(g, 1.15);
    g = hsl_band(g, 20, 60, 5, 1.15, 1.0);
    g = split_tone(g, vec3<f32>(0.05, 0.0, -0.02), vec3<f32>(0.04, 0.01, -0.01), 0.5);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
