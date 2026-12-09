struct Camera {
    view_proj: mat4x4<f32>,
    position: vec4<f32>,
};

struct Lights {
    ambient: vec4<f32>,
    dir_direction: vec4<f32>,
    dir_colour: vec4<f32>,
};

struct Material {
    base_color: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<uniform> lights: Lights;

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
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let model = mat4x4<f32>(in.model_0, in.model_1, in.model_2, in.model_3);

    var out: VsOut;
    out.clip_position = camera.view_proj * model * vec4<f32>(in.position, 1.0);
    out.normal = normalize((model * vec4<f32>(in.normal, 0.0)).xyz);
    out.uv = in.uv;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let albedo = textureSample(base_texture, base_sampler, in.uv) * material.base_color;

    let n = normalize(in.normal);
    let diffuse = max(dot(n, -lights.dir_direction.xyz), 0.0);
    let light = lights.ambient.rgb + lights.dir_colour.rgb * diffuse;

    return vec4<f32>(albedo.rgb * light, albedo.a);
}
