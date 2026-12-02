// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Flood Scan: A scanning sweep of light: a bright band travelling across the frame, again and again.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let band = fract(frame.clip_time * 0.5);
    let glow = exp(-pow((uv.x - band) * 30.0, 2.0)) * 0.8 * a;
    let out = screen(c.rgb, vec3<f32>(1.0, 0.95, 0.85) * glow);
    return vec4<f32>(out, c.a);
}
