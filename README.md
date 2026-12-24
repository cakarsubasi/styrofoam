# Styrofoam

Graphics experiments.

### Requirements

- Rust >= 1.100
- A system installation of the Slang compiler is required to build the shaders. This is included with the Vulkan SDK. 
- On MacOS, a system installation of a Vulkan driver (KosmicKrisp recommended). This is included with the Vulkan SDK.
- For C examples, SDL3 is required. This is also optionally included with the Vulkan SDK.
- Have you installed the Vulkan SDK yet?

### Structure

Own libraries go into `crates/`, vendored libraries go into `third-party/`. Shader source and textures go into `res/`.
