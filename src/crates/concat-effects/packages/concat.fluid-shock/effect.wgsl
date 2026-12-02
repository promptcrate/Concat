// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Fluid Shock: A fluid shock: the picture rippling like water struck, the waves travelling with time.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let off = vec2<f32>(sin(uv.y * 12.0 + frame.time * 2.0), cos(uv.x * 12.0 - frame.time * 1.7)) * 0.015 * a;
    return sample(uv + off);
}
