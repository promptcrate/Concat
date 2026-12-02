// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Drop Sway: A drop and sway: the frame swaying side to side as it drops, gentle and slow.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let sway = vec2<f32>(sin(frame.time * 1.3) * 0.02, -fract(frame.clip_time * 0.2) * 0.1) * a;
    return sample(uv + sway);
}
