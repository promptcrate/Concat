// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Negative Switch: the old shot turns into its own negative and
// the next shot cuts in through it, the inversion unwinding as it
// lands.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let from_c = from_at(uv);
    let inverted = vec4<f32>(1.0 - from_c.rgb, from_c.a);
    let neg = mix(from_c, inverted, smoothstep(0.0, 0.45, p));
    let w = smoothstep(0.5, 0.95, p);
    return mix(neg, to_at(uv), w);
}
