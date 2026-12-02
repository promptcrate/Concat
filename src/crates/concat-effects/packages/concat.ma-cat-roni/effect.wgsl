// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Ma-cat-roni: Warm creamy orange, the colour of a bowl of macaroni under a kitchen lamp.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5400.0);
    g = saturation(g, 1.15);
    g = tint_midtones(g, vec3<f32>(0.08, 0.02, -0.03), 0.6);
    g = s_curve(g, 0.1);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
