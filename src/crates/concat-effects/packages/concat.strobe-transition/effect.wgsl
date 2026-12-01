// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Strobe Cut: the cut strobes between the two shots in quick
// flashes, the flashes landing on the next shot more and more often
// until it stays. A short black gap sits between flashes.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let t = p * 6.0;
    let idx = floor(t);
    let cyc = fract(t);
    let pick_to = hash(vec2<f32>(idx, 0.0), 4.0) < p;
    var c = select(from_at(uv), to_at(uv), pick_to);
    if (cyc > 0.82) {
        c = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    return c;
}
