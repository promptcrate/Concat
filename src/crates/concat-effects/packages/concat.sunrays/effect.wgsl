// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Sunrays: Orbiting sunrays: rays of light turning round the middle of the frame.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let ang = atan2(p.y, p.x) + frame.time * 0.5;
    let ray = pow(0.5 + 0.5 * cos(ang * 8.0), 6.0);
    let d = length(p);
    let fall = exp(-d * 2.5);
    let core = exp(-d * d * 18.0);
    let glow = (ray * fall * 0.8 + core) * a;
    let out = screen(c.rgb, vec3<f32>(1.0, 0.98, 0.9) * glow);
    return vec4<f32>(mix(c.rgb, out, a), c.a);
}
