// Opaque piste material. Use the same zone lighting and fog as the other meshes.
#import bevy_pbr::{
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

@fragment
fn fragment(input: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var surface = pbr_input_from_standard_material(input, front);
    // Keep the grazing sun from turning the shallow grooming marks into stripes.
    surface.N = normalize(mix(surface.world_normal, surface.N, 0.24));
    let light = apply_pbr_lighting(surface);
    let color = imprint(input.world_position.xyz, light.rgb);
    return main_pass_post_lighting_processing(surface, vec4(color, light.a));
}
