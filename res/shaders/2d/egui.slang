struct VertexInput  {
    float2 position;
    float2 uv;
    uint color;
};

struct VertexOutput {
    float4 sv_position : SV_Position;
    float2 uv: TEX_COORD0;
    uint color: COLOR;
};

#ifdef DESCRIPTOR_HEAP
float4 sample_texture(uint2 id, float2 uv) {
    return Sampler2D.Handle(id)->Sample(uv);
}
#else
[[vk::binding(0, 0)]] Texture2D textures[];
[[vk::binding(0, 2)]] SamplerState samplers[];
float4 sample_texture(uint2 id, float2 uv) {
    return textures[NonUniformResourceIndex(id.x)].Sample(samplers[NonUniformResourceIndex(id.y)], uv);
}
#endif

struct PushData {
    // logical coordinates
    Ptr<VertexInput> vertex_buffer;
    uint2 tex_id;
    float2 screen_size;
};

[shader("vertex")]
VertexOutput vertMain(
    uint vid: SV_VertexID,
    uniform PushData push,
) {
    VertexInput input = push.vertex_buffer[vid];
    VertexOutput output;
    let normalized_position = (input.position / push.screen_size * 2.0) - 1.0;
    output.sv_position = float4(normalized_position, 0.0, 1.0);
    output.color = input.color;
    output.uv = input.uv;
    return output;
}

[shader("fragment")]
float4 fragMain(VertexOutput vert,
    uniform PushData push,
) : SV_TARGET {
    let color1 = unpackUnorm4x8ToFloat(vert.color);
    let color = sample_texture(push.tex_id, vert.uv); // * vert.color;
    return color * color1;
}
