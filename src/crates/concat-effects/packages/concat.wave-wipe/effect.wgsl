// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Wave Wipe: a wavy edge rolls across the frame, the next shot
// behind it, the wave still travelling as the wipe lands. The wave
// eases out at both ends, so the cut starts and ends on a straight edge.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let wave = sin(uv.y * 16.0 + p * 5.0) * 0.045;
    let line = mix(-0.03, 1.03, p) + wave * sin(3.14159265 * p);
    let w = smoothstep(line - 0.008, line + 0.008, uv.x);
    return mix(from_at(uv), to_at(uv), w);
}
