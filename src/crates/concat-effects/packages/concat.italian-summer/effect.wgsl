// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Italian Summer: Warm Mediterranean sun, colour lifted and the muted tones saturated first.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 5800.0);
    g = saturation(g, 1.25);
    g = vibrance(g, 0.2);
    g = s_curve(g, 0.15);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
