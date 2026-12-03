use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let proto_dir = existing_dir(&manifest_dir.join("../proto"))?;
    // Pinned validate/validate.proto from protoc-gen-validate, imported by
    // register.proto for its validation rules. prost ignores the rules.
    let validate_dir = existing_dir(&manifest_dir.join("third_party/protoc-gen-validate"))?;

    // Every proto/<package>/*.proto file: the same set the Go and Python
    // generators compile.
    let mut proto_files = Vec::new();
    for package in fs::read_dir(&proto_dir)? {
        let package = package?.path();
        if package.is_dir() {
            proto_files.extend(protos_in(&package)?);
        }
    }
    proto_files.sort();

    // prost-build writes one file per package and never deletes any, so a
    // package removed from proto/ would linger here and fail the check below.
    let out_dir = PathBuf::from(std::env::var("OUT_DIR")?);
    for name in generated_packages(&out_dir)? {
        fs::remove_file(out_dir.join(name))?;
    }

    let mut config = prost_build::Config::new();
    // Use Bytes for all bytes fields for zero-copy efficiency.
    config.bytes(["."]);
    config.compile_protos(&proto_files, &[&proto_dir, &validate_dir])?;
    check_every_package_is_included(manifest_dir, &out_dir)?;

    println!("cargo:rerun-if-changed={}", proto_dir.display());
    println!("cargo:rerun-if-changed={}", validate_dir.display());
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=build.rs");
    Ok(())
}

/// Fail if prost generated an `org.lfedge.eve.*` package that `src/lib.rs`
/// does not `include!`: its types would silently be missing from the crate.
fn check_every_package_is_included(manifest_dir: &Path, out_dir: &Path) -> Result<(), String> {
    let lib_rs = fs::read_to_string(manifest_dir.join("src/lib.rs"))
        .map_err(|e| format!("src/lib.rs: {e}"))?;
    let mut missing: Vec<String> = generated_packages(out_dir)
        .map_err(|e| format!("{}: {e}", out_dir.display()))?
        .into_iter()
        .filter(|name| !lib_rs.contains(&format!("\"/{name}\"")))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        missing.sort();
        Err(format!(
            "generated packages not included by src/lib.rs: {}. Add a module for each.",
            missing.join(", ")
        ))
    }
}

/// The `org.lfedge.eve.*.rs` files prost generated in `out_dir`.
fn generated_packages(out_dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(out_dir)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.starts_with("org.lfedge.eve.") && name.ends_with(".rs") {
            names.push(name);
        }
    }
    Ok(names)
}

/// `dir`, resolved; an error if it does not exist.
fn existing_dir(dir: &Path) -> Result<PathBuf, String> {
    dir.canonicalize().map_err(|e| {
        format!(
            "{}: {e}. This crate must be built inside the eve-api repository.",
            dir.display()
        )
    })
}

fn protos_in(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "proto") {
            files.push(path);
        }
    }
    Ok(files)
}
