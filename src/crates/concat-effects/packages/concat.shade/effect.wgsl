// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Shade: Cool shade: daylight shade white balance, colour held back, a soft fade.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 8800.0);
    g = saturation(g, 0.9);
    g = contrast(g, 1.05);
    g = fade(g, 0.04);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
