// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Maroon Blur: Maroon grade with a soft blur: the red band pushed, the picture softened.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6000.0);
    g = saturation(g, 1.1);
    g = hsl_band(g, 350, 60, 0, 1.2, 1.0);
    g = split_tone(g, vec3<f32>(0.06, -0.01, -0.01), vec3<f32>(0.03, 0.0, 0.0), 0.6);
    g = soften(uv, 6.0);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
