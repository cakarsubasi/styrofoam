### Texture

Displays a quad with a texture.

```sh
cargo run -p texture
```

To force the classic bindless path:

```sh
cargo run -p texture -- --classic
```

This builds upon the triangle example by adding texture handling. There are two ways of using textures in styrofoam. The first (often called classic or vanilla bindless makes use of `VK_EXT_descriptor_indexing` (core since Vulkan 1.2)) to provide singular descriptor sets that can hold all of the resources you need for your application. These can then be accessed inside a shader as follows:

```slang
[[vk::binding(0, 0)]] Texture2D textures[];
[[vk::binding(0, 1)]] RWTexture2D textures_rw[];
[[vk::binding(0, 2)]] SamplerState samplers[];
float4 sample_texture(uint2 id, float2 uv) {
    return textures[NonUniformResourceIndex(id.x)].Sample(samplers[NonUniformResourceIndex(id.y)], uv);
}
```

There is a single global descriptor set per device with fixed sizes, you also cannot copy descriptors after writing them. These restrictions might be lifted in the future (although I have not done so yet, because this is technically the "legacy" path and if KosmicKrisp supports the new method, I will most likely remove this API completely).

The second way uses the unmanaged descriptor heap (via `VK_EXT_descriptor_heap`). With this method, you need to create buffers to hold your descriptors and directly write to them. No binding declarations are needed and you can directly grab descriptor resources in Slang.

```slang
float4 sample_texture(uint2 id, float2 uv) {
    return Sampler2D.Handle(id)->Sample(uv);
}
```

This method also allows directly manipulating the descriptor heap from the GPU once allocated. A heap read hazard needs to be emitted when synchronizing with descriptor writes on the GPU (not demonstrated in this example).
