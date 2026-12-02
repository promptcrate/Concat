// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Lunar Cover: a disc slides in from the left and grows until it
// has covered the frame, the next shot inside it.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let aspect = frame.size.x / frame.size.y;
    let centre = vec2<f32>(mix(-0.3, 0.5, p), 0.5);
    let radius = 0.35 + 0.5 * p;
    let d = distance((uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0), (centre - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0));
    let half = 0.03;
    let w = 1.0 - smoothstep(radius - half, radius + half, d);
    return mix(from_at(uv), to_at(uv), w);
}
