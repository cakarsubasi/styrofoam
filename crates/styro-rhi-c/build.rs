use std::{env, fs, path::PathBuf};

// Enum values which cbindgen splits into words incorrectly, and flag prefixes which do not match
// the enum ones. It has no per variant renaming.
const RENAMES: [(&str, &str); 6] = [
    ("StyStage_", "STY_STAGE_"),
    ("STY_IMAGE_TYPE_TYPE1_D", "STY_IMAGE_TYPE_1D"),
    ("STY_IMAGE_TYPE_TYPE2_D", "STY_IMAGE_TYPE_2D"),
    ("STY_IMAGE_TYPE_TYPE3_D", "STY_IMAGE_TYPE_3D"),
    (
        "STY_COLOR_SPACE_DISPLAY_P3_NON_LINEAR",
        "STY_COLOR_SPACE_DISPLAY_P3_NONLINEAR",
    ),
    (
        "STY_COLOR_SPACE_DCIP3_NON_LINEAR",
        "STY_COLOR_SPACE_DCI_P3_NONLINEAR",
    ),
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=cbindgen.toml");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../styro-rhi/src");

    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let config = cbindgen::Config::from_file(crate_dir.join("cbindgen.toml"))
        .expect("invalid cbindgen.toml");

    let mut header = Vec::new();
    cbindgen::Builder::new()
        .with_crate(&crate_dir)
        .with_config(config)
        .generate()
        .expect("failed to generate C bindings")
        .write(&mut header);

    let mut header = String::from_utf8(header).expect("header is not UTF-8");
    for (from, to) in RENAMES {
        header = header.replace(from, to);
    }

    let path = crate_dir.join("include/styro_rhi.h");
    // Leave the file alone if it is up to date so dependent C builds are not invalidated
    if fs::read_to_string(&path).ok().as_deref() != Some(header.as_str()) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, header).expect("failed to write the header");
    }
}
