// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Quartet Flash: Four screens flashing in: the picture tiled four ways, a bright flash fading as it lands.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = sample(fract(uv * 2.0)).rgb;
    let flash = exp(-frame.clip_time * 4.0);
    g = g * (1.0 + 0.8 * a * flash);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
