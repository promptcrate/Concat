// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// CRT Screen: A full CRT screen: barrel curve, scan lines, an RGB grille and a faint flicker.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r2 = dot(p, p);
    let uv2 = vec2<f32>(0.5) + p * (1.0 + 0.15 * a * r2) / vec2<f32>(aspect, 1.0);
    let c2 = sample(uv2);
    let row = fract(uv.y * frame.size.y / 2.0);
    let scan = mix(1.0, 1.0 - 0.125 * step(0.5, row), a);
    let grille = mix(1.0, 0.85 + 0.15 * cos(uv.x * frame.size.x * 2.0944), a);
    let flick = 1.0 + 0.04 * a * sin(frame.time * 47.0);
    let out = c2.rgb * scan * grille * flick;
    return vec4<f32>(mix(c.rgb, out, a), c.a);
}
