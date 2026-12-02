// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Slash Vibration: A directional slash vibration: the frame shivering along a diagonal, fast and small.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let off = vec2<f32>(1.0, -1.0) * 0.008 * a * sin(frame.time * 40.0);
    return sample(uv + off);
}
