// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Vignette Jitter: Vignette and jitter combined: dark corners with the frame shivering inside them.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let j = hash(vec2<f32>(floor(frame.time * 24.0), 0.0), 7.0);
    let off = vec2<f32>(j - 0.5, fract(j * 13.7) - 0.5) * 0.02 * a;
    var g = sample(uv + off).rgb;
    g = vignette(g, uv, 0.5 * a);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
