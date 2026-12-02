// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Frosty Auburn: Cool auburn: cold light over warm red hair, the red band kept rich.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 8500.0);
    g = saturation(g, 1.0);
    g = hsl_band(g, 15, 60, 0, 1.1, 1.0);
    g = s_curve(g, 0.1);
    g = fade(g, 0.04);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
