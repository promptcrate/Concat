// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Flip: one card turning over about its middle, the outgoing shot on its
// front and the incoming one on its back. Not Cube's box: a single flat
// plane, so the picture narrows to its own edge at the half-turn and the
// next shot reads the right way round as it lands. A turning card catches
// less light edge-on, so it darkens towards the middle and brightens out
// of it again.

struct Params { direction: f32 }

// Smoothstep's curve: leaves and lands with no jolt.
fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    // Half a turn over the cut.
    let turn = ease(p) * 3.14159265;
    let c = cos(turn);
    // The card edge-on: a line, not a picture.
    if (abs(c) < 0.02) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // Along the turn, and across it: a vertical flip turns about the
    // horizontal axis instead.
    var along = uv.x - 0.5;
    var across = uv.y;
    if (params.direction > 0.5) {
        along = uv.y - 0.5;
        across = uv.x;
    }
    // Where this point of the screen falls on the card: the front face
    // while the card faces us, the back face after it has turned past the
    // edge, read the right way round rather than mirrored.
    var at = vec2<f32>(0.0);
    var colour = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (c > 0.0) {
        let u = 0.5 + along / c;
        if (u < 0.0 || u > 1.0) {
            return vec4<f32>(0.0, 0.0, 0.0, 1.0);
        }
        at = vec2<f32>(u, across);
        if (params.direction > 0.5) {
            at = vec2<f32>(across, u);
        }
        colour = from_at(at);
    } else {
        let u = 0.5 - along / c;
        if (u < 0.0 || u > 1.0) {
            return vec4<f32>(0.0, 0.0, 0.0, 1.0);
        }
        at = vec2<f32>(u, across);
        if (params.direction > 0.5) {
            at = vec2<f32>(across, u);
        }
        colour = to_at(at);
    }
    // Full light face-on, a little over half edge-on.
    let shade = 0.55 + 0.45 * abs(c);
    return vec4<f32>(colour.rgb * shade, colour.a);
}
