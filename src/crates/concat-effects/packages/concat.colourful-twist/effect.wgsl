// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Colorful Twist: A colourful twist: the frame wound round its middle, the hues turned as it turns.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let ang = atan2(p.y, p.x) + 1.0 * a * (1.0 - r);
    let q = vec2<f32>(cos(ang), sin(ang)) * r;
    var g = sample(vec2<f32>(0.5) + q / vec2<f32>(aspect, 1.0)).rgb;
    g = hue_rotate(g, 25.0 * a);
    g = saturation(g, 1.2);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
