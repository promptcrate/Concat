// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// May: Fresh spring May: greens lifted, colour bright, a soft fade over the top.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7000.0);
    g = saturation(g, 1.15);
    g = hsl_band(g, 110, 80, 5, 1.15, 1.0);
    g = fade(g, 0.04);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
