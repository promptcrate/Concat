// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Fade: Faded black and white: grey through a coloured filter, the blacks lifted.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = mono(g, vec3<f32>(0.3, 0.59, 0.11));
    g = fade(g, 0.12);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
