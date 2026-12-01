// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Tilt Card Swap: one card tips back off its edge and the next tips
// in behind it, both standing a little back from the frame as they
// turn. A tipping card catches less light, so it darkens towards the
// edge-on moment.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let back = 1.0 - 0.14 * sin(3.14159265 * p);
    let zoomed = (uv - vec2<f32>(0.5)) / back + vec2<f32>(0.5);
    var c = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (p < 0.5) {
        let ang = ease(p * 2.0) * 1.15;
        let co = cos(ang);
        if (abs(co) > 0.02) {
            let u = 0.5 + (zoomed.x - 0.5) / co;
            if (u >= 0.0 && u <= 1.0) {
                let shot = from_at(vec2<f32>(u, clamp(zoomed.y, 0.0, 1.0)));
                c = vec4<f32>(shot.rgb * (0.6 + 0.4 * abs(co)), shot.a);
            }
        }
    } else {
        let ang = (1.0 - ease(p * 2.0 - 1.0)) * 1.15;
        let co = cos(ang);
        if (abs(co) > 0.02) {
            let u = 0.5 + (zoomed.x - 0.5) / co;
            if (u >= 0.0 && u <= 1.0) {
                let shot = to_at(vec2<f32>(u, clamp(zoomed.y, 0.0, 1.0)));
                c = vec4<f32>(shot.rgb * (0.6 + 0.4 * abs(co)), shot.a);
            }
        }
    }
    return c;
}
