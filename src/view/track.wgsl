// The last element is the head. The other 128 elements are a ring of
// half-metre samples. Only fragments inside the recent track sample the maps.
struct Track {
    path: array<vec4<f32>, 129>,
    ball: vec4<f32>,
}
@group(2) @binding(100) var<uniform> track: Track;
@group(2) @binding(101) var packed_snow: texture_2d<f32>;
@group(2) @binding(102) var packed_sampler: sampler;
@group(2) @binding(103) var relief: texture_2d<f32>;
@group(2) @binding(104) var relief_sampler: sampler;

struct Imprint {
    tint: vec3<f32>,
    tilt: vec2<f32>,
    compaction: f32,
}

// The sphere blocks part of the sky seen from this patch of snow. Its
// projected area shrinks with height, even while the track is interrupted.
fn contact_light(world: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    let offset = track.ball.xyz - world;
    let radius2 = track.ball.w * track.ball.w;
    let distance2 = dot(offset, offset);
    if distance2 >= 9.0 * radius2 {
        return vec3(1.0);
    }
    let coverage = min(1.0, radius2 / max(distance2, 0.0001));
    let facing = max(dot(normal, offset), 0.0) * inverseSqrt(max(distance2, 0.0001));
    let shadow = coverage * facing * (1.0 - smoothstep(4.0, 9.0, distance2 / radius2));
    return vec3(1.0) - vec3(0.86, 0.80, 0.70) * shadow;
}

fn imprint(world: vec3<f32>) -> Imprint {
    let untouched = Imprint(vec3(1.0), vec2(0.0), 0.0);
    let dx = dpdx(world.xz);
    let dy = dpdy(world.xz);
    let distance = -world.z;
    let behind = track.path[128].w - distance;
    if distance < 0.0 || behind < 0.0 || behind > 60.0 {
        return untouched;
    }
    let row = distance * 2.0;
    let i = u32(row) & 127u;
    let next = track.path[(i + 1u) & 127u];
    let contact = mix(track.path[i], next, fract(row));
    let width = max(contact.y, 0.01);
    let offset = (world.x - contact.x) / width;
    if abs(offset) > 1.38 || contact.z <= 0.0 {
        return untouched;
    }

    let uv = vec2(offset * 0.36, distance * 0.19);
    // Two samples per metre. Account for the turn and the change in width
    // so the texture footprint follows the track through a carve.
    let slope = 2.0 * (next.xy - track.path[i].xy);
    let across = vec2(1.0, slope.x + offset * slope.y) * (0.36 / width);
    let du = vec2(dot(dx, across), -0.19 * dx.y);
    let dv = vec2(dot(dy, across), -0.19 * dy.y);
    let ice = textureSampleGrad(packed_snow, packed_sampler, uv, du, dv).rgb;
    let grain = textureSampleGrad(relief, relief_sampler, uv, du, dv).rg * 2.0 - 1.0;
    let edge = abs(offset + grain.y * 0.065);
    let center = 1.0 - smoothstep(0.56, 1.0, edge);
    let seam = 1.0 - smoothstep(0.0, 0.14, abs(edge - 0.78));
    let bank = 1.0 - smoothstep(0.0, 0.23, abs(edge - 1.03));
    let pressure = contact.z * smoothstep(0.0, 0.6, behind)
        * (1.0 - smoothstep(28.0, 60.0, behind));
    // Both sides of the raised bank turn with the track. Tilt its inner
    // face towards the packed snow and the outer face towards fresh snow.
    let inner = 1.0 - smoothstep(0.0, 0.18, abs(edge - 0.90));
    let outer = 1.0 - smoothstep(0.0, 0.14, abs(edge - 1.15));
    let side = normalize(across);
    let forward = vec2(side.y, -side.x);
    let bevel = sign(offset) * (0.43 * outer - 0.54 * inner);
    let grit = (grain.x * side + grain.y * forward) * (0.16 * center + 0.33 * bank);
    let compact = mix(vec3(1.0), ice, 0.56 * center);
    let tint = compact + vec3(0.12 * bank - 0.18 * seam);
    return Imprint(mix(vec3(1.0), tint, pressure), (side * bevel + grit) * pressure, center * pressure);
}

fn track_normal(normal: vec3<f32>, mark: Imprint) -> vec3<f32> {
    return normalize(normal + vec3(mark.tilt.x, 0.0, mark.tilt.y) * normal.y);
}
