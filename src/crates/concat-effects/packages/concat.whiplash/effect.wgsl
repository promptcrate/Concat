// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Whiplash: A whiplash: the frame whipped sideways and settling back, fast at the start.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let off = vec2<f32>(0.25 * a * exp(-frame.clip_time * 6.0), 0.0);
    return sample(uv - off);
}
