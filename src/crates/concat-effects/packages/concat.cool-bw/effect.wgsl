// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Cool B&W: Cool-tinted black and white: grey through a cold balance, a soft fade.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = mono(g, vec3<f32>(0.3, 0.59, 0.11));
    g = white_balance(g, 9000.0);
    g = fade(g, 0.03);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
