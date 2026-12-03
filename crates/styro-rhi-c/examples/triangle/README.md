# C triangle

Requires Rust, CMake 3.21+ and the Vulkan SDK. SDL3 comes with the SDK's "SDL libraries and headers" component on macOS; on Linux, install it separately.

From the repository root:

```bash
# if needed
# source ~/VulkanSDK/<version>/setup-env.sh
cmake -S crates/styro-rhi-c/examples/triangle -B target/c-triangle
cmake --build target/c-triangle
./target/c-triangle/triangle
```

```ps1
# if needed
# source ~/VulkanSDK/<version>/setup-env.sh
cmake -S crates/styro-rhi-c/examples/triangle -B target/c-triangle
cmake --build target/c-triangle
./target/c-triangle/Debug/triangle.exe
```
