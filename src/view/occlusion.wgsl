// Sample the scene before bloom and the interface. Use one consistent depth
// sample at MSAA edges to avoid inventing a surface between two objects.
#import bevy_render::view::View

#ifdef MULTISAMPLED
@group(0) @binding(0) var depth: texture_depth_multisampled_2d;
#else
@group(0) @binding(0) var depth: texture_depth_2d;
#endif
@group(0) @binding(1) var<uniform> view: View;

fn position_at(pixel: vec2<i32>) -> vec3<f32> {
    let size = view.viewport.zw;
    let p = clamp(pixel, vec2(0), vec2<i32>(size) - 1);
    let z = textureLoad(depth, p, 0);
    let ndc = ((vec2<f32>(p) + 0.5) / size - 0.5) * vec2(2.0, -2.0);
    let pos = view.view_from_clip * vec4(ndc, max(z, 0.00001), 1.0);
    return pos.xyz / pos.w;
}

// Use the neighbour on the same side of each silhouette.
fn tangent(p: vec2<i32>, center: vec3<f32>, axis: vec2<i32>) -> vec3<f32> {
    let a = center - position_at(p - axis);
    let b = position_at(p + axis) - center;
    return select(a, b, dot(b, b) < dot(a, a));
}

@fragment
fn fragment(@builtin(position) pixel: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(pixel.xy);
    let center = position_at(p);
    let distance = -center.z;
    if distance > 170.0 {
        return vec4(1.0);
    }
    let dx = tangent(p, center, vec2(1, 0));
    let dy = tangent(p, center, vec2(0, 1));
    let n = cross(dy, dx);
    let normal = n * inverseSqrt(max(1e-14, dot(n, n)));

    // Sample a spiral in a 2.8 m neighbourhood. Concentrate taps close to
    // the centre for the narrow gaps under skis, bumpers and eaves.
    let radius = 2.8;
    let pixels = min(90.0, radius * 0.5 * view.viewport.w * view.clip_from_view[1].y / distance);
    var axis = vec2(0.92388, 0.38268);
    var sum = 0.0;
    for (var i = 0; i < 20; i++) {
        let t = (f32(i) + 0.5) / 20.0;
        let offset = vec2<i32>(round(axis * (1.0 + pixels * t * t)));
        let delta = position_at(p + offset) - center;
        let d2 = dot(delta, delta);
        let cosine = (dot(delta, normal) - 0.008) * inverseSqrt(max(d2, 0.0001));
        sum += max(0.0, cosine - 0.06) * max(0.0, 1.0 - d2 / (radius * radius));
        axis = axis * -0.73737 + vec2(-axis.y, axis.x) * 0.67549;
    }
    let shade = min(sum * (2.45 / 20.0), 0.52) * (1.0 - smoothstep(85.0, 170.0, distance));
    return vec4(vec3(1.0) - shade * vec3(1.0, 0.96, 0.87), 1.0);
}
