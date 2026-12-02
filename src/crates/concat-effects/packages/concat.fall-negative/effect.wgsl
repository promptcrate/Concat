// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Fall Negative: Autumn inverted: every colour turned to its negative, leaves to blue and sky to gold.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = vec3<f32>(1.0) - g;
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
