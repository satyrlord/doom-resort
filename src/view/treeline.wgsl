#import bevy_pbr::{
    forward_io::Vertex,
    mesh_functions,
    mesh_view_bindings as scene,
    view_transformations::position_world_to_clip,
}
@group(2) @binding(0) var trees: texture_2d<f32>;
@group(2) @binding(1) var tree_sampler: sampler;

struct Branch {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) cutoff: f32,
    @location(4) distance: f32,
}

@vertex
fn vertex(v: Vertex) -> Branch {
    // All vertices of a tree have the same XZ pivot. Keep the trunk upright
    // and rotate the card about it, even when the camera swings uphill.
    let model = mesh_functions::get_world_from_local(v.instance_index);
    let pivot = (model * vec4(v.position, 1.0)).xyz;
    let eye = scene::view.world_position - pivot;
    let right = vec3(eye.z, 0.0, -eye.x) * inverseSqrt(max(0.0001, dot(eye.xz, eye.xz)));
    let distance = length(eye);
    var out: Branch;
    out.clip = position_world_to_clip(pivot + right * v.uv_b.x);
    out.uv = v.uv;
    out.tint = v.color.rgb;
    out.normal = vec3(0.0, 0.77, 0.0) + v.uv_b.y * right;
    out.distance = distance;
    out.cutoff = 0.46 - 0.23 * smoothstep(90.0, 330.0, distance);
#ifdef SOFTWARE
    out.cutoff += smoothstep(320.0, 390.0, distance);
#endif
    return out;
}

@fragment
fn fragment(input: Branch) -> @location(0) vec4<f32> {
    let texel = textureSample(trees, tree_sampler, input.uv);
    if texel.a < input.cutoff {
        discard;
    }
    let sun = &scene::lights.directional_lights[0];
    let slope = max(0.0, dot(input.normal, (*sun).direction_to_light));
    let irradiance = scene::lights.ambient_color.rgb + (*sun).color.rgb * (slope * 0.31831);
    // Compensate for transparent padding entering the coarser texture levels.
    let lit = texel.rgb * input.tint * irradiance * scene::view.exposure / max(texel.a, 0.44);
#ifdef SOFTWARE
    let color = lit / (0.78 + lit);
#else
    let color = lit;
#endif
    let haze = input.distance * scene::fog.be.x;
    return vec4(mix(scene::fog.base_color.rgb, color, exp(-haze * haze)), 1.0);
}
