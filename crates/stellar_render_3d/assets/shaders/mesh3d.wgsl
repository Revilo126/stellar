struct Camera {
    view_proj: mat4x4<f32>,
    position: vec4<f32>,
    sky_inv: mat4x4<f32>,
};

struct Lights {
    ambient: vec4<f32>,
    dir_direction: vec4<f32>,
    dir_colour: vec4<f32>,
    light_view_proj: mat4x4<f32>,
    shadow_params: vec4<f32>,
};

struct Material {
    base_color: vec4<f32>,
    surface: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<uniform> lights: Lights;

@group(0) @binding(2) var shadow_map: texture_depth_2d;
@group(0) @binding(3) var shadow_sampler: sampler_comparison;

@group(1) @binding(0) var<uniform> material: Material;
@group(1) @binding(1) var base_texture: texture_2d<f32>;
@group(1) @binding(2) var base_sampler: sampler;

struct VsIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) model_0: vec4<f32>,
    @location(4) model_1: vec4<f32>,
    @location(5) model_2: vec4<f32>,
    @location(6) model_3: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

fn normal_matrix(model: mat4x4<f32>) -> mat3x3<f32> {
    let c0 = model[0].xyz;
    let c1 = model[1].xyz;
    let c2 = model[2].xyz;

    return mat3x3<f32>(cross(c1, c2), cross(c2, c0), cross(c0, c1));
}

fn shadow_factor(world: vec3<f32>, normal: vec3<f32>, to_light: vec3<f32>) -> f32 {
    let slope = clamp(1.0 - dot(normal, to_light), 0.0, 1.0);
    let offset_world = world + normal * (lights.shadow_params.y * (1.0 + slope));

    let clip = lights.light_view_proj * vec4<f32>(offset_world, 1.0);
    let uv = vec2<f32>(clip.x * 0.5 + 0.5, 0.5 - clip.y * 0.5);
    let depth = clip.z - lights.shadow_params.x;
    let texel = lights.shadow_params.z;

    var lit = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel;
            lit += textureSampleCompare(shadow_map, shadow_sampler, uv + offset, depth);
        }
    }
    lit /= 9.0;

    let inside = all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0)) && clip.z >= 0.0 && clip.z <= 1.0;
    return select(1.0, lit, inside);
}


@vertex
fn vs_main(in: VsIn) -> VsOut {
    let model = mat4x4<f32>(in.model_0, in.model_1, in.model_2, in.model_3);
    let world = model * vec4<f32>(in.position, 1.0);

    var out: VsOut;
    out.clip_position = camera.view_proj * world;
    out.world_position = world.xyz;
    out.normal = normal_matrix(model) * in.normal;
    out.uv = in.uv;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let albedo = textureSample(base_texture, base_sampler, in.uv) * material.base_color;

    let normal = normalize(in.normal);
    let to_light = normalize(-lights.dir_direction.xyz);
    let to_camera = normalize(camera.position.xyz - in.world_position);

    let diffuse = max(dot(normal, to_light), 0.0);

    let halfway = normalize(to_light + to_camera);
    let roughness = clamp(material.surface.x, 0.045, 1.0);
    let reflectivity = clamp(material.surface.y, 0.0, 1.0);
    let specular_power = max(2.0, 2.0 / (roughness * roughness) - 2.0);

    let specular = select(
        0.0,
        pow(max(dot(normal, halfway), 0.0), specular_power) * reflectivity,
        diffuse > 0.0,
    );

    let shadow = shadow_factor(in.world_position, normal, to_light);

    let lit = albedo.rgb * (lights.ambient.rgb + lights.dir_colour.rgb * diffuse * shadow)
        + lights.dir_colour.rgb * (specular * shadow);

    return vec4<f32>(lit, albedo.a);
}

