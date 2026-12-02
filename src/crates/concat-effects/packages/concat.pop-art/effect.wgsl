// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Pop Art: Comic pop art: flat colour bands, saturation pushed, contrast lifted.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = round(g * 5.0) / 5.0;
    g = saturation(g, 1.3);
    g = contrast(g, 1.1);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
