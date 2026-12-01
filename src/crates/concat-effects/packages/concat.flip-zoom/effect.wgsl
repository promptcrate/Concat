// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Flip Zoom: the shot flips over like a card and rushes towards
// the viewer as it turns, the next shot landing large and settling
// back. A turning card catches less light edge-on, so it darkens
// towards the middle and brightens out of it again.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let turn = ease(p) * 3.14159265;
    let c = cos(turn);
    let zoom = 1.0 + 0.45 * sin(3.14159265 * p);
    let along = (uv.x - 0.5) / zoom;
    if (abs(c) < 0.02) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    var u = 0.0;
    var colour = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (c > 0.0) {
        u = 0.5 + along / c;
        if (u < 0.0 || u > 1.0) {
            return vec4<f32>(0.0, 0.0, 0.0, 1.0);
        }
        colour = from_at(vec2<f32>(u, uv.y));
    } else {
        u = 0.5 - along / c;
        if (u < 0.0 || u > 1.0) {
            return vec4<f32>(0.0, 0.0, 0.0, 1.0);
        }
        colour = to_at(vec2<f32>(u, uv.y));
    }
    let shade = 0.55 + 0.45 * abs(c);
    return vec4<f32>(colour.rgb * shade, colour.a);
}
