// Integrate a short column of light in the air under a streetlamp.
#import bevy_pbr::{
    forward_io::Vertex,
    mesh_functions,
    mesh_view_bindings as scene,
    view_transformations::position_world_to_clip,
}
@group(2) @binding(0) var<uniform> power: f32;

struct Beam {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec3<f32>,
    @location(1) from_eye: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Beam {
    let model = mesh_functions::get_world_from_local(v.instance_index);
    let world = (model * vec4(v.position, 1.0)).xyz;
    let center = model[3].xyz;
    let height = length(model[1].xyz) / 1.3;
    var out: Beam;
    out.clip = position_world_to_clip(world);
    out.local = (world - center) / height - vec3(0.0, 0.35, 0.0);
    out.from_eye = world - scene::view.world_position;
    return out;
}

fn scatter(p: vec3<f32>) -> f32 {
    let drop = max(0.0, -p.y);
    let radius = 0.085 + drop * 0.53;
    let core = max(0.0, 1.0 - dot(p.xz, p.xz) / (radius * radius));
    let falloff = smoothstep(0.0, 0.08, drop) * (1.0 - smoothstep(0.62, 1.0, drop));
    let halo = max(0.0, 1.0 - dot(p, p) * 12.0);
    return halo * halo * halo + 0.058 * core * core * falloff / (0.10 + drop * drop);
}

@fragment
fn fragment(input: Beam) -> @location(0) vec4<f32> {
    let distance = length(input.from_eye);
    let fade = 1.0 - smoothstep(75.0, 155.0, distance);
    let step = normalize(input.from_eye) * 0.09;
    var density = 0.0;
    for (var i = 0; i < 22; i++) {
        density += scatter(input.local + step * (f32(i) + 0.5));
    }
    return vec4(vec3(1.0, 0.51, 0.17) * (density * 0.09 * power * fade), 0.0);
}
