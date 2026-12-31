# Version 0.4.0 Checklist

Features to add, things to complete, things to potentially investigate (etc.) before the next major version bump.

- [ ] Multiple queue types and multiple queues.
  - This means either concurrent resources (performance penalty) or ownership transfers (less elegant interface). Need to investigate.
- [ ] Shader specialization constants.
- [ ] Robustness and other debug features during device creation.
- [ ] API for viewport or render area.
- [ ] Descriptor set object for the legacy path.
  - Currently there is a single global descriptor set which means a Device object is not shareable (at least not conveniently).
  - Plan is to remove the legacy path but that is not possible until KosmicKrisp supports descriptor heaps.
  - Would also make descriptor indexing behave more uniformly with descriptor heaps.
- [ ] Provide depth-stencil formats/attachments as one object.
  - Or maybe split the `Clear` enum?
- [ ] `SwapchainInfo` should take `SurfaceFormat`
  - This just makes more sense.
- [ ] Readd the API for dual source blending
- [ ] Move non-Vulkan specific parts to top namespace.
- [ ] Finish missing documentation.
- Bug fixes

## To investigate (or maybe later versions)
- Blend state as an object.
  - Inconvenient to do right now with pipelines. Maybe with shader objects?
- Ray tracing API
  - Relatively complex project and waiting on KosmicKrisp.
- Shader Objects
  - No support on KosmicKrisp but there is a layer for it.
  - Does not support ray tracing shaders (yet)
  - Might simplify API even further?
    - e.g. no longer necessary to provide formats in advance maybe?
- Device generated commands
  - No support on KosmicKrisp (I think I am noticing a pattern here)
