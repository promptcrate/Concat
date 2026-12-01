// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Disk Spin: the frame spins like a record slowing to a stop, the
// next shot spinning up the other way, both held inside a round disc
// on a black frame. The spin eases out, so it lands without a jolt.

fn spin2(v: vec2<f32>, ang: f32) -> vec2<f32> {
    let c = cos(ang);
    let s = sin(ang);
    return vec2<f32>(v.x * c - v.y * s, v.x * s + v.y * c);
}

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let e = ease(p);
    let d = uv - vec2<f32>(0.5);
    let aspect = frame.size.x / frame.size.y;
    let q = d * vec2<f32>(aspect, 1.0);
    let r = length(q);
    let reach = 0.5 * length(vec2<f32>(aspect, 1.0));
    let scale = 1.0 - 0.12 * sin(3.14159265 * p);
    let from_uv = clamp(spin2(q, e * 4.5) / scale / vec2<f32>(aspect, 1.0) + vec2<f32>(0.5), vec2<f32>(0.0), vec2<f32>(1.0));
    let to_uv = clamp(spin2(q, -(1.0 - e) * 4.5) / scale / vec2<f32>(aspect, 1.0) + vec2<f32>(0.5), vec2<f32>(0.0), vec2<f32>(1.0));
    let c = mix(from_at(from_uv), to_at(to_uv), smoothstep(0.35, 0.65, p));
    let rim = 1.0 - smoothstep(reach - 0.03, reach, r);
    return vec4<f32>(c.rgb * rim, c.a);
}
