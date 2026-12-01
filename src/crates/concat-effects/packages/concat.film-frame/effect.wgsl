struct Params { width: f32, amount: f32 }

// Film Frame: the picture set inside a film frame, dark borders with
// sprocket holes punched along the top and bottom, like a strip of stock.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let w = 0.02 + clamp(params.width, 0.0, 100.0) / 100.0 * 0.10;
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let frame = 1.0 - smoothstep(w * 0.6, w, edge);
    let band = max(step(uv.y, w * 0.75), step(1.0 - w * 0.75, uv.y));
    let hole = (1.0 - smoothstep(0.10, 0.16, abs(fract(uv.x * 24.0) - 0.5))) * band;
    let ink = frame * (1.0 - hole * 0.9);
    return vec4<f32>(mix(c.rgb, vec3<f32>(0.02), ink * a), c.a);
}
