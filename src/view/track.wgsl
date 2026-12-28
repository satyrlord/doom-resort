// The last element is the head. The other 128 elements are a ring of
// half-metre samples. Only fragments inside the recent track sample the maps.
@group(2) @binding(100) var<uniform> path: array<vec4<f32>, 129>;
@group(2) @binding(101) var packed_snow: texture_2d<f32>;
@group(2) @binding(102) var packed_sampler: sampler;
@group(2) @binding(103) var relief: texture_2d<f32>;
@group(2) @binding(104) var relief_sampler: sampler;

fn imprint(world: vec3<f32>, snow: vec3<f32>) -> vec3<f32> {
    let dx = dpdx(world.xz);
    let dy = dpdy(world.xz);
    let distance = -world.z;
    let behind = path[128].w - distance;
    if distance < 0.0 || behind < 0.0 || behind > 60.0 {
        return snow;
    }
    let row = distance * 2.0;
    let i = u32(row) & 127u;
    let next = path[(i + 1u) & 127u];
    let contact = mix(path[i], next, fract(row));
    let width = max(contact.y, 0.01);
    let offset = (world.x - contact.x) / width;
    if abs(offset) > 1.38 || contact.z <= 0.0 {
        return snow;
    }

    let uv = vec2(offset * 0.36, distance * 0.19);
    // Two samples per metre. Account for the turn and the change in width
    // so the texture footprint follows the track through a carve.
    let slope = 2.0 * (next.xy - path[i].xy);
    let across = vec2(1.0, slope.x + offset * slope.y) * (0.36 / width);
    let du = vec2(dot(dx, across), -0.19 * dx.y);
    let dv = vec2(dot(dy, across), -0.19 * dy.y);
    let ice = textureSampleGrad(packed_snow, packed_sampler, uv, du, dv).rgb;
    let grain = textureSampleGrad(relief, relief_sampler, uv, du, dv).rg - vec2(0.5);
    let edge = abs(offset + grain.y * 0.13);
    let center = 1.0 - smoothstep(0.45, 0.98, edge);
    let seam = 1.0 - smoothstep(0.0, 0.16, abs(edge - 0.81));
    let ridge = 1.0 - smoothstep(0.0, 0.24, abs(edge - 1.01));
    let pressure = contact.z * smoothstep(0.0, 0.6, behind)
        * (1.0 - smoothstep(28.0, 60.0, behind));
    let compact = mix(vec3(1.0), ice, 0.40 * center);
    let lip = ridge * (0.16 + grain.x * 0.16) - seam * 0.21;
    return snow * mix(vec3(1.0), compact + vec3(lip), pressure);
}
