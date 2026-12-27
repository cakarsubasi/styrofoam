# styrofoam render graph

Render graph built on top of styro-rhi to provide pass scheduling, automatic resource management, garbage collection among other things. Interface design heavily borrowed from SparkyPotato's [radiance](https://github.com/SparkyPotato/radiance) (MIT License).

Currently heavily experimental.

The render graph relies on buffer device address and descriptor indexing and all shader accessed resources must be explicitly passed in during a draw call.

The goals of the render graph are as follows:
- Simple API for creating passes.
  - Every created resource is named once (via output_ref). No creating multiple logical resources to chain the same dependency (i.e., inout resources should just be `pass.input_ref(res, Usage::write()))`
  - Every dependency is named once (via input_ref)
- Complete encapsulation of resource management. Resources can never be directly accessed.
  - This means that the distinction between a transient and persistent resource is whether it remembers its contents.
  - It also means we can do simple resource allocation strategies, resource aliasing, garbage collection, compaction among other things if we wish.
- Efficient lazy pass scheduling.
  - We want to run passes as late as possible with as few barriers as possible.
  - Ideally it should also be fast enough to run on CPU every frame.

Maybe goals:
- Dynamic checking pass correctness.
  - We should only be able to name resources inside a pass which we created via output_ref or input via input_ref. This could make it easy to find mistakes when we refer to a resource we shouldn't be allowed to use.
- Efficiently referring to many resources at once.
  - This is usually better done with GPU driven algorithms but it might still be nice to have the option.
- Frame memoization.
  - It should be efficient compile a frame, but it should ideally be straightforward to have a dictionary of past compiled frames so we can presumably just skip that process.

Non-goals:
- Complete safety. There is already a lot of lifetime parameters to make it work. We probably shouldn't try to cover silly cases like RefCell abuse to try and mess up pass ordering.
