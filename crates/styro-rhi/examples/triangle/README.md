# Triangle

Displays a triangle with vertex colors.

```sh
cargo run -p triangle
```

Vulkan has become legendary in terms of the sheer number of lines needed to draw a triangle. On Vulkan 1.0, this number ranks above 1000 lines, while Vulkan 1.3 has reduced this to a more modest 600, that still leaves a poor impression on many people. While I think that this point is repeated somewhat crudely way too frequently, Vulkan does in fact have a lot of parts that exist either for legacy reasons or exist just in case someone needs them (but most people won't). For styrofoam's RHI, I tried to strike a balance between providing a large amount of power and flexibility while minimizing the amount of code that you would have to write. This meant leaving out the vast majority of legacy functionality and simplifying a lot of the bootstrapping process. Nevertheless, all of the core elements of Vulkan should be visible.

This means that we round up at around 175 lines of code to draw a triangle. While that is certainly no OpenGL immediate mode, that should be modest enough to start hacking for most.
