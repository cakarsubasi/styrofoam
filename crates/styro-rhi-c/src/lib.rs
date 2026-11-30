// Every exported function trusts the pointers and enum values it receives from C. A Rust panic
// inside any of them aborts the process.
#![allow(non_snake_case, clippy::missing_safety_doc)]

mod command;
mod device;
mod instance;
mod queue;
mod resources;
mod swapchain;
mod types;
mod util;
mod window;

pub use types::*;
