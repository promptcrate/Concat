// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Somber Picnic: Muted picnic light, faded and soft with the contrast eased down.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7000.0);
    g = saturation(g, 0.85);
    g = fade(g, 0.06);
    g = contrast(g, 0.95);
    g = tint_midtones(g, vec3<f32>(0.02, 0.01, 0.0), 0.4);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
