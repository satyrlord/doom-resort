// Opaque piste material. Use the same zone lighting and fog as the other meshes.
#import bevy_pbr::{
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

@fragment
fn fragment(input: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var surface = pbr_input_from_standard_material(input, front);
    let mark = imprint(input.world_position.xyz);
    // Packed snow loses the grooming marks and has a smoother, icy surface.
    let groomed = mix(surface.world_normal, surface.N, 0.24 * (1.0 - mark.compaction));
    surface.N = track_normal(groomed, mark);
    surface.material.base_color *= vec4(mark.tint, 1.0);
    surface.material.perceptual_roughness = mix(surface.material.perceptual_roughness, 0.39, mark.compaction);
    let contact = contact_light(input.world_position.xyz, surface.world_normal);
    let light = apply_pbr_lighting(surface) * vec4(contact, 1.0);
    return main_pass_post_lighting_processing(surface, light);
}
