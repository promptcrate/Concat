// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Tilt Swap: the old shot tilts away on its edge and the next one
// tilts in from the other side, like two cards dealt across the cut.
// Each side narrows and shears as it tips.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let out_q = ease(clamp(p * 2.0, 0.0, 1.0));
    let in_q = ease(clamp(p * 2.0 - 1.0, 0.0, 1.0));
    let sx_out = 1.0 - 0.55 * out_q;
    let from_uv = vec2<f32>(0.5 + (uv.x - 0.5) / max(sx_out, 0.05) + 0.12 * out_q, uv.y + (uv.x - 0.5) * 0.25 * out_q);
    let sx_in = 0.45 + 0.55 * in_q;
    let to_uv = vec2<f32>(0.5 + (uv.x - 0.5) / max(sx_in, 0.05) - 0.12 * (1.0 - in_q), uv.y - (uv.x - 0.5) * 0.25 * (1.0 - in_q));
    let from_ok = from_uv.x >= 0.0 && from_uv.x <= 1.0 && from_uv.y >= 0.0 && from_uv.y <= 1.0;
    let to_ok = to_uv.x >= 0.0 && to_uv.x <= 1.0 && to_uv.y >= 0.0 && to_uv.y <= 1.0;
    let from_c = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), from_at(from_uv), from_ok);
    let to_c = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), to_at(to_uv), to_ok);
    return mix(from_c, to_c, smoothstep(0.4, 0.6, p));
}
