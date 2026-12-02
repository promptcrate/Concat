// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Painting: A painterly look: softened, flat bands of colour, saturation lifted.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = soften(uv, 4.0);
    g = round(g * 6.0) / 6.0;
    g = saturation(g, 1.15);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
