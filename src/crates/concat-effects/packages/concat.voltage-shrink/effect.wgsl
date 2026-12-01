// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Voltage Shrink: the old shot shrinks to the centre with an
// electric flicker, and the next shot pushes out from the same point.
// The flicker is a fixed jitter per step, so it stutters instead of
// sliding.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let flick = hash(vec2<f32>(floor(p * 28.0), 0.0), 9.0);
    let jitter = (flick - 0.5) * 0.08 * sin(3.14159265 * p);
    let s_out = 1.0 - 0.85 * smoothstep(0.0, 0.55, p);
    let from_uv = (uv - vec2<f32>(0.5)) / max(s_out, 0.05) + vec2<f32>(0.5 + jitter, 0.5);
    let from_ok = all(from_uv >= vec2<f32>(0.0)) && all(from_uv <= vec2<f32>(1.0));
    let from_c = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), from_at(from_uv), from_ok);
    let lit = vec4<f32>(from_c.rgb * (1.0 + (flick - 0.5) * 0.5 * sin(3.14159265 * p)), from_c.a);
    let s_in = 1.18 - 0.18 * smoothstep(0.45, 1.0, p);
    let to_uv = (uv - vec2<f32>(0.5)) / s_in + vec2<f32>(0.5);
    let to_c = to_at(to_uv);
    return mix(lit, to_c, smoothstep(0.45, 0.75, p));
}
