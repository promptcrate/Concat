struct Params { gap: f32 }

// Six Screens: the frame cut into six tiles, three across and two down,
// each the whole picture where its shape is the frame's and the picture's
// middle cropped to fit where it is not, so nothing is ever squashed. A
// gap sits between the tiles and round them, half as wide at the edge.
fn effect(uv: vec2<f32>) -> vec4<f32> {
    let grid = vec2<f32>(3.0, 2.0);
    let cell = min(floor(uv * grid), grid - vec2<f32>(1.0));
    let local = uv * grid - cell;
    let tile = frame.size / grid;
    let shape = tile.x / tile.y;
    let whole = frame.size.x / frame.size.y;
    var pu = local - vec2<f32>(0.5);
    if (shape < whole) {
        pu.x = pu.x * shape / whole;
    } else {
        pu.y = pu.y * whole / shape;
    }
    let picture = sample(pu + vec2<f32>(0.5));
    let gap = clamp(params.gap, 0.0, 100.0) / 100.0 * 0.04 * frame.size.y;
    let edge = min(local, vec2<f32>(1.0) - local) * tile;
    let near = min(edge.x, edge.y);
    let inside = select(smoothstep(gap * 0.5 - 0.5, gap * 0.5 + 0.5, near), 1.0, gap < 0.5);
    return mix(vec4<f32>(vec3<f32>(0.0), 1.0), picture, inside);
}
