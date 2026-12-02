// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Phantom Spring: Cool pale spring, greens kept honest and the shadows lifted a little.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 8000.0);
    g = saturation(g, 0.9);
    g = fade(g, 0.05);
    g = hsl_band(g, 120, 80, -5, 1.1, 1.0);
    g = matte(g, 0.02, 1.0);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
