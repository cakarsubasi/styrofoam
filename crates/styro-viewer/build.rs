//! Compiles every shader in the workspace's `res/shaders` twice: with descriptor heaps into
//! `res/spirv/descriptor_heap`, and with descriptor indexing into `res/spirv/classic`.

use std::{
    collections::HashSet,
    env, fs, io,
    path::{Path, PathBuf},
};

use styro_shader_tools::{Config, ShaderCreationError, Slangc};

fn main() {
    let res = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../res");
    let shader_dir = res.join("shaders");
    let spirv_dir = res.join("spirv");

    println!("cargo:rerun-if-changed={}", shader_dir.display());
    println!("cargo:rerun-if-changed=build.rs");

    let mut shaders = vec![];
    if let Err(err) = find_shaders(&shader_dir, &mut shaders) {
        println!(
            "cargo:warning=failed to read {}: {err}",
            shader_dir.display()
        );
    }
    shaders.sort();

    // Names must be unique for now
    let mut names = HashSet::new();
    shaders.retain(|shader| {
        let unique = names.insert(shader.file_stem().map(ToOwned::to_owned));
        if !unique {
            println!(
                "cargo:warning=skipping {}: another shader has the same name",
                shader.display()
            );
        }
        unique
    });

    let variants = [
        ("descriptor_heap", true, "DESCRIPTOR_HEAP"),
        ("classic", false, "DESCRIPTOR_INDEXING"),
    ];

    for (dir, descriptor_heap, define) in variants {
        let slangc = Slangc::with_config(Config {
            descriptor_heap,
            defines: vec![define.to_owned()],
            ..Default::default()
        });
        compile_all(&slangc, &shaders, &spirv_dir.join(dir), dir);
    }
}

fn compile_all(slangc: &Slangc, shaders: &[PathBuf], out_dir: &Path, variant: &str) {
    for shader in shaders {
        match slangc.compile_to_file(shader, out_dir, None) {
            Ok(()) => {}
            Err(ShaderCreationError::SlangcError(errors)) => {
                println!(
                    "cargo:warning=failed to compile {} ({variant})",
                    shader.display()
                );
                for line in errors {
                    println!("cargo:warning={line}");
                }
            }
            Err(ShaderCreationError::IoError(inner)) => {
                println!(
                    "cargo:warning=failed to compile {} ({inner}): I/O error",
                    shader.display()
                );
            }
        }
    }
}

fn find_shaders(dir: &Path, shaders: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();

        if path.is_dir() {
            find_shaders(&path, shaders)?;
        } else if path.extension().is_some_and(|ext| ext == "slang") {
            shaders.push(path);
        }
    }

    Ok(())
}
