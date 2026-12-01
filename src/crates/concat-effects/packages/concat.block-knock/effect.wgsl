// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Block Knock: the frame is knocked away block by block in a
// scattered order, each block shrinking as it goes, the next shot
// behind. Each block's moment is dealt from its own grid cell, so the
// order holds still across the cut.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let grid = vec2<f32>(8.0, 5.0);
    let cell = floor(uv * grid);
    let moment = 0.08 + 0.84 * hash(cell, 11.0);
    let gone = smoothstep(moment, moment + 0.08, p);
    let knock = smoothstep(moment - 0.06, moment, p);
    let local = fract(uv * grid) - vec2<f32>(0.5);
    let shrunk = cell + vec2<f32>(0.5) + local * (1.0 - 0.5 * knock);
    let from_uv = shrunk / grid;
    return mix(from_at(from_uv), to_at(uv), gone);
}
