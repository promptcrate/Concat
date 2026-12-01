// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Card Flick: the shot flicks over like a card snapped between
// fingers, a short sharp turn with a little lift, the next shot on
// its back. The turn peaks mid-cut and is gone at both ends.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let flick = sin(3.14159265 * p);
    let turn = flick * 1.1;
    let c = cos(turn);
    let lift = -0.06 * flick;
    let along = uv.x - 0.5;
    let u = 0.5 + along / max(c, 0.15);
    var colour = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    let y = clamp(uv.y - lift, 0.0, 1.0);
    if (p < 0.5) {
        if (u >= 0.0 && u <= 1.0) {
            colour = from_at(vec2<f32>(u, y));
        }
    } else {
        if (u >= 0.0 && u <= 1.0) {
            colour = to_at(vec2<f32>(u, y));
        }
    }
    let shade = 0.6 + 0.4 * c;
    return vec4<f32>(colour.rgb * shade, colour.a);
}
