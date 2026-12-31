//! Translated more or less one to one from wgsl source
//! hence this is highly unidiomatic
static const float PI = 3.14159265359;
static const float ETA = 0.00001;

static const float3 BACKGROUND_COLOR = float3(0.0, 0.0, 0.5);

static const int MAX_DEPTH = 10;

// Two clockwise triangles covering the screen. Vulkan NDC, so -y is the top.
static const float2 positions[6] = {
    float2(-1.0, -1.0),
    float2(1.0, -1.0),
    float2(1.0, 1.0),
    float2(-1.0, -1.0),
    float2(1.0, 1.0),
    float2(-1.0, 1.0),
};

struct VertexOutput {
    float4 clip_position : SV_Position;
    float2 coords : TEXCOORD0;
};

// Padded so that each vector starts on a 16 byte boundary.
struct Uniforms {
    float3 camera_pos;
    float _pad0;
    float3 camera_look_at;
    float _pad1;
    float3 camera_up;
    float _pad2;
};

struct PushData {
    Ptr<Uniforms> ubo;
};

struct FragOutput {
    float4 render_target : SV_Target0;
    float4 accumulation : SV_Target1;
};

struct Ray {
    float3 direction;
    float3 origin;
    float tmax;
    float tmin;
};

Ray ray_init(float3 direction, float3 origin) {
    return Ray(
        direction,
        origin,
        5000.0,
        ETA,
    );
}

float3 ray_at(Ray r, float dist) {
    return r.origin + r.direction * dist;
}

struct Camera {
    float3 origin;
    float3 direction;
    float3 up;
    float constant;
};

struct HitRecord {
    bool has_hit;
    int depth;
    float dist;
    float3 position;
    float3 normal;
    // color contribution
    float3 ambient;
    float3 diffuse;
    float2 uv0;
    // shader properties
    float3 base_color;
};

HitRecord hit_record_init() {
    return HitRecord(
        false,
        0,
        0.0,
        float3(0.0),
        float3(0.0),
        // color contribution
        float3(0.0),
        float3(0.0),
        float2(0.0),
        // shader properties
        float3(0.0),
    );
}

[shader("vertex")]
VertexOutput vertMain(uint vid : SV_VertexID) {
    let position = positions[vid];
    VertexOutput output;
    output.clip_position = float4(position, 0.0, 1.0);
    // the camera expects +y to be up
    output.coords = float2(position.x, -position.y);
    return output;
}

Ray get_camera_ray(Uniforms uniforms, float2 uv) {
    let e = uniforms.camera_pos;
    let p = uniforms.camera_look_at;
    let u = uniforms.camera_up;
    let v = normalize(p - e);
    let d = 1.0;

    let b1 = normalize(cross(v, u));
    let b2 = cross(b1, v);

    let q = normalize(b1 * uv.x + b2 * uv.y + v * d);

    return ray_init(q, e);
}

bool intersect_plane(inout Ray ray, inout HitRecord hit, float3 normal, float3 position) {
    let distance = dot(position - ray.origin, normal) / dot(ray.direction, normal);
    if (distance < ray.tmin || distance > ray.tmax) {
        return false;
    }
    ray.tmax = distance;
    hit.dist = distance;
    hit.position = ray_at(ray, distance);
    hit.normal = normal;

    return true;
}

bool intersect_triangle(inout Ray ray, inout HitRecord hit, float3 v[3]) {
    let w_i = ray.direction;
    let o = ray.origin;

    let e0 = v[1] - v[0];
    let e1 = v[2] - v[0];
    let o_to_v0 = v[0] - o;
    let normal = cross(e0, e1);

    let nom = cross(o_to_v0, w_i);
    let denom = dot(w_i, normal);
    if (abs(denom) < 1e-6) {
        return false;
    }

    let beta = dot(nom, e1) / denom;
    let gamma = -dot(nom, e0) / denom;
    let distance = dot(o_to_v0, normal) / denom;
    if (beta < 0.0 || gamma < 0.0 || beta + gamma > 1.0 || distance > ray.tmax || distance < ray.tmin) {
        return false;
    }

    ray.tmax = distance;
    hit.dist = distance;
    hit.position = ray_at(ray, distance);
    hit.normal = normalize(normal);

    return true;
}

bool intersect_sphere(inout Ray ray, inout HitRecord hit, float3 center, float radius) {
    let oc = ray.origin - center;
    let a = dot(ray.direction, ray.direction);
    let b_over_2 = dot(oc, ray.direction);
    let c = dot(oc, oc) - radius * radius;
    let discriminant = b_over_2 * b_over_2 - a * c;
    if (discriminant < 0.0) {
        return false;
    }
    let disc_sqrt = sqrt(discriminant);
    var root = (-b_over_2 - disc_sqrt) / a;
    if (root < ray.tmin || root > ray.tmax) {
        root = (-b_over_2 + disc_sqrt) / a;
        if (root < ray.tmin || root > ray.tmax) {
            return false;
        }
    }

    ray.tmax = root;
    hit.dist = root;
    let pos = ray_at(ray, root);
    hit.position = pos;
    hit.normal = normalize(pos - center);
    return true;
}

bool intersect_scene(inout Ray r, inout HitRecord hit) {
    var has_hit = false;

    float3 arr[3] = { float3(0.2, 0.1, 0.9), float3(-0.2, 0.1, -0.1), float3(-0.2, 0.1, 0.9) };
    if (intersect_triangle(r, hit, arr)) {
        has_hit = true;
        hit.base_color = float3(0.4, 0.3, 0.2);
    }

    if (intersect_sphere(r, hit, float3(0.0, 0.5, 0.0), 0.3)) {
        has_hit = true;
        hit.base_color = float3(0.0, 0.0, 0.0);
    }

    if (intersect_plane(r, hit, float3(0.0, 1.0, 0.0), float3(0.0, 0.0, 0.0))) {
        has_hit = true;
        hit.base_color = float3(0.1, 0.7, 0.0);
    }

    return has_hit;
}

float3 shade(inout Ray r, inout HitRecord hit) {
    hit.has_hit = true;
    hit.depth += 1;
    return hit.base_color;
}

[shader("fragment")]
FragOutput fragMain(VertexOutput input, uniform PushData push) {
    let bgcolor = float4(0.1, 0.3, 0.6, 1.0);
    let uv = input.coords * 0.5;

    var result = float3(0.0);
    // each loop is one bounce
    var r = get_camera_ray(*push.ubo, uv);
    var hit = hit_record_init();
    for (int i = 0; i < MAX_DEPTH; i++) {
        if (intersect_scene(r, hit)) {
            result += shade(r, hit);
        } else {
            result += bgcolor.rgb;
            break;
        }

        if (hit.has_hit) {
            break;
        }
    }

    let color = float4(pow(result, float3(1.5 / 1.0)), bgcolor.a);
    FragOutput output;
    output.render_target = color;
    output.accumulation = color;
    return output;
}
