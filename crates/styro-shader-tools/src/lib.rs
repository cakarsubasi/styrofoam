pub mod reflect;

use std::{
    collections::HashMap,
    env,
    ffi::{OsStr, OsString},
    fs::File,
    hash::{DefaultHasher, Hash, Hasher},
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, RwLock},
};

use self::reflect::SR;

pub struct SlangModule {
    pub spirv: SpirvModule,
    pub reflection: Option<SR>,
}

pub struct SpirvModule {
    pub text: Vec<u8>,
}

#[derive(Debug)]
pub struct SlangcDiagnostics {
    pub diagnostics: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum DebugLevel {
    /// Don't emit debug information. OpSource, OpName and OpMemberName are still emitted
    Disabled,
    /// Emit as little debug information as possible, while still supporting stack traces.
    Level1,
    /// Emit whatever is the standard level of debug information for each target.
    #[default]
    Level2,
    /// Emit as much debug information as possible for each target.
    Level3,
}

impl DebugLevel {
    fn to_arg(&self) -> &'static str {
        match self {
            DebugLevel::Disabled => "-g0",
            DebugLevel::Level1 => "-g1",
            DebugLevel::Level2 => "-g2",
            DebugLevel::Level3 => "-g3",
        }
    }
}

/// Options applied to every shader compiled by a [Slangc].
#[derive(Clone, Debug)]
pub struct Config {
    /// Target Vulkan descriptor heaps, with 32 byte resource descriptors.
    pub descriptor_heap: bool,
    /// Set debugging information
    pub debug_level: DebugLevel,
    /// Preprocessor macros, each either `NAME` or `NAME=VALUE`.
    pub defines: Vec<String>,
    /// Additional arguments to pass to slangc
    pub extra_args: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            descriptor_heap: true,
            debug_level: Default::default(),
            defines: vec![],
            extra_args: vec![],
        }
    }
}

impl Config {
    pub fn command(&self, shader_path: &Path) -> Command {
        let mut command = Command::new("slangc");
        command
            .arg(shader_path)
            .args(["-target", "spirv"])
            .args(["-profile", "spirv_1_6"])
            .arg("-fvk-use-entrypoint-name");

        if self.descriptor_heap {
            command
                .args(["-capability", "spvDescriptorHeapEXT"])
                .args(["-capability", "SPV_KHR_untyped_pointers"])
                .args(["-spirv-resource-heap-stride", "32"])
                .args(["-spirv-sampler-heap-stride", "32"]);
        }

        command.arg(self.debug_level.to_arg());

        for define in &self.defines {
            command.arg(format!("-D{define}"));
        }

        command.args(&self.extra_args);

        command
    }
}

#[derive(Debug)]
pub enum ShaderCreationError {
    IoError(std::io::Error),
    SlangcError(Vec<String>),
}

pub struct Slangc {
    config: Config,
}

impl Slangc {
    /// Create a compiler connection with default options
    ///
    /// # Panics
    /// slangc is unavailable
    pub fn new() -> Self {
        Self::with_config(Default::default())
    }

    /// Create a compiler connection with custom options.
    ///
    /// # Panics
    /// slangc is unavailable
    pub fn with_config(config: Config) -> Self {
        let mut slangc = Command::new("slangc");

        slangc.spawn().expect("Failed to find slangc");

        Slangc { config }
    }

    /// Compile a shader to a SPIR-V file
    ///
    /// # Args
    /// - shader_path: path to .slang file
    /// - output_path: directory to put the output file in, created if missing
    /// - output_name: name of the output file. If `None`, file name will be the shader name with .spv
    pub fn compile_to_file(
        &self,
        shader_path: &Path,
        output_path: &Path,
        output_name: Option<&OsStr>,
    ) -> Result<(), ShaderCreationError> {
        let output_name = match output_name {
            Some(name) if !name.is_empty() => name.to_os_string(),
            _ => {
                let mut name = shader_path
                    .file_stem()
                    .ok_or(ShaderCreationError::IoError(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "No output name was provided, but the shader path does not have a file stem.",
                    )))?
                    .to_os_string();
                name.push(".spv");
                name
            }
        };

        std::fs::create_dir_all(output_path).map_err(|err| ShaderCreationError::IoError(err))?;

        let output = self
            .config
            .command(shader_path)
            .arg("-o")
            .arg(output_path.join(output_name))
            .output()
            .map_err(|err| ShaderCreationError::IoError(err))?;

        if !output.status.success() {
            let errors = String::from_utf8_lossy(&output.stderr);
            return Err(ShaderCreationError::SlangcError(
                errors.lines().map(str::to_owned).collect(),
            ));
        }

        Ok(())
    }

    /// Compile a shader and read the result into memory
    ///
    /// # Args
    /// - shader_path: path to .slang file
    pub fn compile(&self, shader_path: &Path) -> Result<SlangModule, ShaderCreationError> {
        let mut hasher = DefaultHasher::new();
        shader_path.hash(&mut hasher);
        let hash = hasher.finish();

        // TODO: more robust error handling here
        let shader_name = shader_path.file_prefix().unwrap();
        let mut output_name = OsString::new();
        output_name.push(&shader_name);
        output_name.push(format!("{}.spv", hash));

        let mut reflection_name = OsString::new();
        reflection_name.push(&shader_name);
        reflection_name.push(format!("{}_reflection.json", hash));

        let temp_dir = env::temp_dir();

        let output_path = temp_dir.join(&output_name);
        let reflection_path = temp_dir.join(&reflection_name);

        let output = self
            .config
            .command(shader_path)
            .args([OsStr::new("-reflection-json"), reflection_path.as_os_str()])
            .args([OsStr::new("-o"), output_path.as_os_str()])
            .output()
            .expect("Failed to compile?");

        let errors = output.stderr;

        eprintln!("{}", &String::from_utf8_lossy(&errors));
        if !output.status.success() {}

        // json must be valid utf-8
        let reflection =
            std::fs::read_to_string(&reflection_path).expect("Failed to read reflection");
        let mut shader_text = vec![];

        let mut shader_file = File::open(&output_path).unwrap();
        shader_file.read_to_end(&mut shader_text).unwrap();

        let reflection = serde_json::from_str(&reflection)
            .map_err(|err| println!("{}", err))
            .ok();

        Ok(SlangModule {
            spirv: SpirvModule { text: shader_text },
            reflection,
        })
    }
}

pub struct ShaderLib {
    compiler: Slangc,
    root: PathBuf,
    cache: RwLock<HashMap<String, Arc<SpirvModule>>>,
}

impl ShaderLib {
    /// Root example: "../../res/shaders"
    pub fn new(root: PathBuf) -> Self {
        Self {
            compiler: Slangc::new(),
            root: root,
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// name example: "2d/egui", "texture"
    pub fn shader<'a>(&'a self, name: &str) -> Result<Arc<SpirvModule>, ShaderCreationError> {
        let cache = self.cache.read().unwrap();
        if let Some(module) = cache.get(name) {
            Ok(Arc::clone(module))
        } else {
            // Must drop to prevent deadlock
            drop(cache);
            let mut path = self.root.as_path().join(name);
            path.add_extension("slang");
            let compiled = self.compiler.compile(&path);
            compiled.and_then(|module| {
                let module = Arc::new(module.spirv);
                let mut cache = self.cache.write().unwrap();
                cache.insert(name.into(), Arc::clone(&module));
                Ok(module)
            })
        }
    }
}

#[cfg(test)]
mod tests {

    use std::{io::Write, path::PathBuf};

    use super::*;

    #[test]
    fn compile_to_file() {
        let dir = env::temp_dir().join(format!("styro-shader-tools-{}", std::process::id()));
        let out = dir.join("out");
        std::fs::create_dir_all(&dir).unwrap();

        let good = dir.join("good.slang");
        std::fs::write(
            &good,
            "[shader(\"compute\")][numthreads(1, 1, 1)] void main() {}",
        )
        .unwrap();
        let bad = dir.join("bad.slang");
        std::fs::write(&bad, "not a shader").unwrap();

        let slangc = Slangc::new();
        slangc.compile_to_file(&good, &out, None).unwrap();
        slangc
            .compile_to_file(&good, &out, Some(OsStr::new("named.spv")))
            .unwrap();
        assert!(out.join("good.spv").is_file());
        assert!(out.join("named.spv").is_file());

        let result = slangc.compile_to_file(&bad, &out, None);
        assert!(matches!(result, Err(ShaderCreationError::SlangcError(_))));

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn with_config_passes_defines() {
        let dir = env::temp_dir().join(format!("styro-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let shader = dir.join("defines.slang");
        std::fs::write(
            &shader,
            "#if !defined(FLAG) || SIZE != 4\n#error missing defines\n#endif\n\
             [shader(\"compute\")][numthreads(SIZE, 1, 1)] void main() {}",
        )
        .unwrap();

        for descriptor_heap in [false, true] {
            let slangc = Slangc::with_config(Config {
                descriptor_heap,
                defines: vec!["FLAG".into(), "SIZE=4".into()],
                ..Default::default()
            });
            slangc.compile_to_file(&shader, &dir, None).unwrap();
        }
        assert!(Slangc::new().compile_to_file(&shader, &dir, None).is_err());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn run_slangc() {
        let shader = PathBuf::from("res/shaders/2d/egui.slang");
        let shader = Slangc::new().compile(&shader).unwrap();

        let mut refl = File::create("reflection.json").unwrap();

        write!(&mut refl, "{:?}", shader.reflection).unwrap();
        dbg!(&shader.reflection);
    }
}
