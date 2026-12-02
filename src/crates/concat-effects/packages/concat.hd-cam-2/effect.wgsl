// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// HD Cam 2: A camcorder HD look: clean, a touch of contrast, colour honest.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6800.0);
    g = saturation(g, 1.05);
    g = contrast(g, 1.05);
    g = s_curve(g, 0.1);
    g = fade(g, 0.02);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
