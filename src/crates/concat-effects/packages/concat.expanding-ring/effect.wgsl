// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Expanding Ring: a bright ring grows out from the centre, the next
// shot inside it, the old shot still showing beyond the ring until it
// passes. The ring is round on any frame.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let d = (uv - vec2<f32>(0.5)) * vec2<f32>(frame.size.x / frame.size.y, 1.0);
    let r = length(d);
    let reach = 0.5 * length(vec2<f32>(frame.size.x / frame.size.y, 1.0));
    let half = max(0.015 * frame.size.y, 0.75);
    let front = mix(-half, reach + half, p * p * (3.0 - 2.0 * p));
    let w = 1.0 - smoothstep(front - half, front + half, r);
    var c = mix(from_at(uv), to_at(uv), w);
    let rim = 1.0 - smoothstep(0.0, 0.02, abs(r - front));
    c = vec4<f32>(c.rgb + vec3<f32>(1.0, 0.95, 0.8) * rim * 0.55, c.a);
    return c;
}
