// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Soft Throwback: Soft retro print: a film curve, milky blacks, a soft fade.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6400.0);
    g = saturation(g, 0.9);
    g = film_curve(g, 0.35, 0.3);
    g = matte(g, 0.05, 0.96);
    g = fade(g, 0.06);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
