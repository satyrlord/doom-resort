// The resort has one sun. Shade it directly without the general BRDF,
// clustered light loops, environment maps or a separate HDR resolve.
#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings as scene,
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_bindings as surface,
    pbr_types::{
        STANDARD_MATERIAL_FLAGS_BASE_COLOR_TEXTURE_BIT,
        STANDARD_MATERIAL_FLAGS_EMISSIVE_TEXTURE_BIT,
        STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    },
    shadows::sample_directional_cascade,
}
#ifdef VISIBILITY_RANGE_DITHER
#import bevy_pbr::pbr_functions::visibility_range_dither
#endif

@fragment
fn fragment(input: VertexOutput) -> @location(0) vec4<f32> {
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(input.position, input.visibility_range_dither);
#endif
    var base = surface::material.base_color;
#ifdef VERTEX_COLORS
    base *= input.color;
#endif
    let emission = surface::material.emissive;
    var emissive = emission.rgb;
#ifdef VERTEX_UVS_A
    if (surface::material.flags & STANDARD_MATERIAL_FLAGS_BASE_COLOR_TEXTURE_BIT) != 0u {
        base *= textureSample(surface::base_color_texture, surface::base_color_sampler, input.uv);
    }
    if (surface::material.flags & STANDARD_MATERIAL_FLAGS_EMISSIVE_TEXTURE_BIT) != 0u {
        emissive *= textureSample(surface::emissive_texture, surface::emissive_sampler, input.uv).rgb;
    }
#endif

    var color: vec3<f32>;
    if (surface::material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
        color = base.rgb;
    } else {
        let sun = &scene::lights.directional_lights[0];
        let geometric = normalize(input.world_normal);
#ifdef SNOW_TRACK
        let mark = imprint(input.world_position.xyz);
        let normal = track_normal(geometric, mark);
        base *= vec4(mark.tint, 1.0);
#else
        let normal = geometric;
#endif
        let diffuse = max(dot(normal, (*sun).direction_to_light), 0.0);
        var visibility = 1.0;
        if ((*sun).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            visibility = sample_directional_cascade(0u, 0u, input.world_position, geometric);
        }
        let light = scene::lights.ambient_color.rgb + (*sun).color.rgb * (diffuse * visibility * 0.31831);
        let lit = base.rgb * light * scene::view.exposure
            + emissive * mix(1.0, scene::view.exposure, emission.a);

        // A soft shoulder preserves the snow highlights. All zones use squared exponential fog.
        color = lit / (0.78 + lit);
    }
    let haze = (input.world_position.xyz - scene::view.world_position) * scene::fog.be.x;
    return vec4(mix(scene::fog.base_color.rgb, color, exp(-dot(haze, haze))), base.a);
}
