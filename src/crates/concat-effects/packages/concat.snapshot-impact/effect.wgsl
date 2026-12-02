// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Snapshot Impact: A snapshot flash and impact: a bright burst and a punch in, fading as it lands.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let flash = exp(-frame.clip_time * 8.0);
    let punch = 1.0 + 0.06 * a * exp(-frame.clip_time * 6.0);
    let p = (uv - vec2<f32>(0.5)) / punch + vec2<f32>(0.5);
    let c2 = sample(p);
    let out = c2.rgb * (1.0 + 0.8 * a * flash);
    return vec4<f32>(mix(c.rgb, out, a), c.a);
}
