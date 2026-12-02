// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Rolling Film: The whole frame rolling like film through a projector, top to bottom and round again.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let y = fract(uv.y + frame.clip_time * (0.05 + 0.15 * a));
    let warped = sample(vec2<f32>(uv.x, y));
    return vec4<f32>(mix(c.rgb, warped.rgb, a), c.a);
}
