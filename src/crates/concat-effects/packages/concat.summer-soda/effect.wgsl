// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Summer Soda: Bright fizzy summer: colour pushed, the muted tones fizzing first.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6800.0);
    g = saturation(g, 1.3);
    g = vibrance(g, 0.25);
    g = s_curve(g, 0.2);
    g = contrast(g, 1.05);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
