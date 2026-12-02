// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Sun-kissed Drive: Warm drive in the sun: gold highlights, warm shadows, a soft S-curve.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5400.0);
    g = saturation(g, 1.25);
    g = split_tone(g, vec3<f32>(0.06, 0.02, -0.04), vec3<f32>(0.09, 0.04, -0.02), 0.7);
    g = s_curve(g, 0.2);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
