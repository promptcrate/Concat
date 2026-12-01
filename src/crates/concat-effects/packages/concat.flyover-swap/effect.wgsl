// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Flyover Swap: the old shot lifts away overhead, shrinking as it
// goes, and the next shot flies in from below to take its place.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let out_q = ease(clamp(p * 2.0, 0.0, 1.0));
    let in_q = ease(clamp(p * 2.0 - 1.0, 0.0, 1.0));
    let s_out = 1.0 - 0.45 * out_q;
    let from_uv = (uv - vec2<f32>(0.5)) / s_out + vec2<f32>(0.5, 0.5 + 0.55 * out_q);
    let s_in = 0.55 + 0.45 * in_q;
    let to_uv = (uv - vec2<f32>(0.5)) / s_in + vec2<f32>(0.5, 0.5 + 0.55 * (1.0 - in_q));
    let from_ok = all(from_uv >= vec2<f32>(0.0)) && all(from_uv <= vec2<f32>(1.0));
    let to_ok = all(to_uv >= vec2<f32>(0.0)) && all(to_uv <= vec2<f32>(1.0));
    let from_c = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), from_at(from_uv), from_ok);
    let to_c = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), to_at(to_uv), to_ok);
    return mix(from_c, to_c, smoothstep(0.4, 0.6, p));
}
