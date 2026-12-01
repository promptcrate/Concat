// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Ink Wipe: black ink drags in from the left in blotches, the next
// shot surfacing through it, a dark wet edge where the ink is still
// spreading. The blotches are fixed, so the ink keeps its pattern as
// it spreads.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let blotch = hash(floor(uv * vec2<f32>(26.0, 15.0)), 5.0);
    let stain = 0.08 + uv.x * 0.55 + blotch * 0.37;
    let pe = p * 1.15;
    let w = 1.0 - smoothstep(pe - 0.07, pe + 0.07, stain);
    var c = mix(from_at(uv), to_at(uv), w);
    let edge = 1.0 - smoothstep(0.0, 0.06, abs(stain - pe));
    c = vec4<f32>(c.rgb * (1.0 - 0.55 * edge), c.a);
    return c;
}
