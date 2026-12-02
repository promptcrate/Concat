// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Poison Green: A toxic green grade: the green band pushed, colour rich, a green lean in the midtones.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7000.0);
    g = hsl_band(g, 120.0, 90.0, 10.0, 1.3, 1.05);
    g = saturation(g, 1.25);
    g = tint_midtones(g, vec3<f32>(0.0, 0.05, 0.0), 0.6);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
