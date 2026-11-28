// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Shake: the join between two shots trembles instead of one shot alone.
// A fresh random throw is dealt many times over the cut, strongest at its
// middle and still at either end, the picture swelling a touch as it
// shakes; underneath, the two shots simply melt into each other, so the
// shake is the cut and not a trick on top of a hard one.

struct Params { amount: f32 }

// Nought at both ends of the cut, one at its middle.
fn bell(p: f32) -> f32 {
    return sin(3.14159265 * clamp(p, 0.0, 1.0));
}

// How many times the throw is re-dealt over the cut.
const DEALS: f32 = 14.0;

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let wild = clamp(params.amount, 0.0, 100.0) / 100.0 * bell(p);
    // This instant's jolt, dealt fresh: up to three percent of the frame
    // each way, re-dealt often enough to read as a jolt, not a drift.
    let deal = floor(p * DEALS);
    let jolt = vec2<f32>(
        hash(vec2<f32>(deal, 1.0), 3.0) - 0.5,
        hash(vec2<f32>(deal, 2.0), 5.0) - 0.5,
    ) * 0.06 * wild;
    // The swell: eight percent at the wildest, about the centre, so the
    // middle of the frame - where the eye sits - stays put.
    let zoom = 1.0 + 0.08 * wild;
    let at = (uv - vec2<f32>(0.5)) / zoom + vec2<f32>(0.5) + jolt;
    return mix(from_at(at), to_at(at), p);
}
