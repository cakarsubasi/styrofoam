# Viking Room

Displays a rotating textured model.

```sh
cargo run -p viking_room
```

To force running with classic bindless:

```sh
cargo run -p viking_room -- --classic
```

This example re-implements the first 11 chapters of [Khronos's Vulkan tutorial](https://docs.vulkan.org/tutorial/latest/00_Introduction.html).

It demonstrates the following additional functionality over the texture example:
- Vertex and uniform buffer usage. There are no dedicated vertex and uniform buffers in the RHI. They are simply regular buffers that need to be written to by host mapping them and passed to the GPU as a pointer using push data. While no specific usages have to be provided, you should still split your buffers based on usage.
  - Split your uniform and non-uniform data. Uniformity can still be inferred from usage within the shader and uniform accesses are much more efficient than non-uniform accesses.
  - Split your position only and variable shading data to separate buffers. Some GPUs (Apple, etc.) can take advantage of this and can perform better.
- Mipmap generation. We do not have any layout transitions in the API, and we simply need regular pipeline barriers for the mip chain.
- Depth buffering. Simply create an image with a depth aspect and pass it to `begin_rendering`.
- Multisampling. Create your rendering attachments and pipeline with appropriate number of samples and add a resolve attachment to write the avarages.
