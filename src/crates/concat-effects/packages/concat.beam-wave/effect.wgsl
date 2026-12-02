// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Beam Wave: A light-beam wave: a bright beam travelling diagonally across the frame.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let pos = fract(frame.clip_time * 0.5) * 2.0;
    let d = (uv.x + uv.y) - pos;
    let glow = exp(-pow(d * 20.0, 2.0)) * 0.7 * a;
    let out = screen(c.rgb, vec3<f32>(1.0, 0.95, 0.85) * glow);
    return vec4<f32>(out, c.a);
}
