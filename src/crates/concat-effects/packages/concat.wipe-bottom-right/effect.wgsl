// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Wipe Bottom Right: a straight edge climbs from the bottom-right
// corner to the top-left, the next shot behind it, its rim softened
// in pixels so a hard wipe is still clean.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let along = ((1.0 - uv.x) + (1.0 - uv.y)) * 0.5;
    let half = 1.5 / frame.size.y;
    let line = mix(-half, 1.0 + half, p);
    let w = 1.0 - smoothstep(line - half, line + half, along);
    return mix(from_at(uv), to_at(uv), w);
}
