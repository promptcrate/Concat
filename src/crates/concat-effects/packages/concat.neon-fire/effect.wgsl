// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Neon Fire: Hot neon orange-red, saturation pushed and the hues turned warm.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5000.0);
    g = saturation(g, 1.35);
    g = hue_rotate(g, 8);
    g = s_curve(g, 0.25);
    g = contrast(g, 1.1);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
