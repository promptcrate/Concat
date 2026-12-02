// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Carbon Summer: Dark warm summer: contrast lifted, a film toe, colour kept honest.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 6000.0);
    g = saturation(g, 1.05);
    g = contrast(g, 1.15);
    g = film_curve(g, 0.3, 0.2);
    g = fade(g, 0.03);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
