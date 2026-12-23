# shader tools for slangc

Since we cannot (or may not necessarily want to) write shaders in Rust (hush rust-gpu people), we need a way of interfacing with Slang from the rest of the project. Slang has a COM-like C++ API for interfacing with it from code. However, I was not satistifed with the rust bindgen projects available for this, and we generally do not need the full power of this API, so instead this crate exists to provide a crude interface to the slangc executable.

### Basic functionality:
- Compiling slang files directly to spirv
- Compiling slang files directly to spirv and reading them to a String
- Generating rudimentary reflection information

I will mostly work on this crate on a "need to extend" basis, meaning I will add new functionality as needed rather than trying to target a set of baseline functionality. 

### Future work:
Look into generating Rust structs from Slang reflection. Right now, structs in Rust and Slang need to be manually be kept in sync. This is better having to do this also for descriptor sets (what a nightmare) but it would be nice if we had a proc macro to import slang structs to Rust and then we can write impls on them.
