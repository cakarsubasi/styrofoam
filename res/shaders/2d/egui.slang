
struct VertexInput  {
    float2 position : SV_POSITION;
    float2 uv : TEX_COORD0;
    uint color : COLOR;
};

struct VertexOutput {
    float2 sv_position : SV_Position;
    float2 uv;
    uint color;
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

[shader("vertex")]
VertexOutput vertMain(
    uint vid: SV_VertexID,
    uniform VertexInput* vertex_buffer,
    uniform uint2 tex_id,
) {
    VertexInput input = vertex_buffer[vid];
    VertexOutput output;
    output.sv_position = input.position;
    output.color = input.color;
    output.uv = input.uv;
    return output;
}

[shader("fragment")]
float4 fragMain(VertexOutput vert,
    uniform VertexInput* vertex_buffer,
    uniform uint2 tex_id,
) : SV_TARGET {
    int height;
    int width;
    int levels;

    let color = sample_texture(tex_id, vert.uv);

    return vert.color * color;
}
