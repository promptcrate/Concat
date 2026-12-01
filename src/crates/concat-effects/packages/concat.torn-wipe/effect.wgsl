// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Torn Wipe: a ripped paper edge tears across the frame, the next
// shot behind it, a pale torn rim along the tear. The tear is ragged
// but never past the frame: it eases out at both ends of the cut.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let jag = (hash(vec2<f32>(floor(uv.y * 28.0), 0.0), 7.0) - 0.5) * 0.16;
    let line = mix(-0.02, 1.02, p) + jag * sin(3.14159265 * p);
    let w = smoothstep(line - 0.01, line + 0.01, uv.x);
    var c = mix(from_at(uv), to_at(uv), w);
    let rim = 1.0 - smoothstep(0.0, 0.012, abs(uv.x - line));
    c = vec4<f32>(c.rgb + vec3<f32>(0.85, 0.82, 0.75) * rim * 0.35, c.a);
    return c;
}
