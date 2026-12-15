use std::{env, fs, path::PathBuf};

include!("../../crates/larp-gpu/src/retired_shaders.rs");

fn emit_shipped_shaders() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let shaders_dir = manifest_dir.join("../../shaders/replace");
    println!("cargo:rerun-if-changed=../../crates/larp-gpu/src/retired_shaders.rs");
    println!("cargo:rerun-if-changed={}", shaders_dir.display());

    let mut names: Vec<String> = Vec::new();
    // The replacements that trace rays: each ships a ray-miss variant (apps/larp/build.rs).
    let mut ray_miss: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(&shaders_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
                continue;
            };
            let shipped = match ext.to_ascii_lowercase().as_str() {
                "hlsl" => {
                    let dxil = path.with_extension("dxil");
                    let traces = fs::read_to_string(&path).is_ok_and(|text| text.contains("RayQuery"));
                    if let Some(name) = dxil.file_name().and_then(|n| n.to_str())
                        && traces
                        && !name.rsplit_once('.').is_some_and(|(stem, _)| RETIRED.contains(&stem))
                    {
                        ray_miss.push(format!("ray-miss/{}", name.to_ascii_lowercase()));
                    }
                    dxil
                }
                "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs" => path,
                _ => continue,
            };
            if let Some(name) = shipped.file_name().and_then(|n| n.to_str()) {
                names.push(name.to_ascii_lowercase());
            }
        }
    }
    names.sort();
    names.dedup();

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut code = String::from("pub(crate) const SHIPPED_SHADERS: &[&str] = &[\n");
    for name in &names {
        code.push_str(&format!("    {name:?},\n"));
    }
    code.push_str("];\n");
    code.push_str("pub(crate) const RELEASE_SHADERS: &[&str] = &[\n");
    for name in &names {
        if let Some((stem, _)) = name.rsplit_once('.') && !RETIRED.contains(&stem) {
            code.push_str(&format!("    {name:?},\n"));
        }
    }
    code.push_str("];\n");
    ray_miss.sort();
    code.push_str("pub(crate) const RAY_MISS_SHADERS: &[&str] = &[\n");
    for name in &ray_miss {
        code.push_str(&format!("    {name:?},\n"));
    }
    code.push_str("];\n");
    let release: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|name| name.rsplit_once('.').is_some_and(|(stem, _)| !RETIRED.contains(&stem)))
        .collect();
    let pin = shader_pack_pin(&manifest_dir.join("../../target/shader-replace"), &release, &ray_miss);
    code.push_str(&format!("pub(crate) const SHADER_PACK_SHA256: Option<&str> = {pin:?};\n"));
    fs::write(out_dir.join("shipped_shaders.rs"), code).unwrap();
}

/// The digest `pcsetup::bundled_fingerprint` must find in the bundled `shader-replace`: the
/// shaders this checkout compiled (`apps/larp` builds them into `target/shader-replace`,
/// which `scripts/build-release.ps1` packages, building larp before the launcher), so a
/// release made here verifies against its own DXC's output. `None` when they are not built
/// (a launcher-only build), and the launcher then does not compare.
fn shader_pack_pin(dir: &std::path::Path, release: &[&str], ray_miss: &[String]) -> Option<String> {
    use sha2::{Digest, Sha256};

    let mut members: Vec<&str> = release.to_vec();
    members.push("nvidia-od/191ecaed66eea3b1.compute.dxil");
    members.extend(ray_miss.iter().map(String::as_str));
    members.sort_unstable();
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut pack = Sha256::new();
    for name in members {
        let path = dir.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = fs::read(&path).ok().filter(|b| (1..=16 * 1024 * 1024).contains(&b.len()));
        let Some(bytes) = bytes else {
            println!("cargo:warning=no compiled {name}: this launcher will not verify the bundled shader pack");
            return None;
        };
        pack.update(name.as_bytes());
        pack.update([0]);
        pack.update(Sha256::digest(&bytes));
    }
    Some(format!("{:x}", pack.finalize()))
}

fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");
    // Release identity checked by scripts/build-release.ps1 (see apps/larp/build.rs).
    println!("cargo:rerun-if-env-changed=VODKA_GTX_BUILD_ID");
    let id = env::var("VODKA_GTX_BUILD_ID").ok().filter(|v| !v.is_empty());
    println!("cargo:rustc-env=VODKA_GTX_BUILD_ID={}", id.as_deref().unwrap_or("dev"));
    println!("cargo:rerun-if-env-changed=VODKA_GTX_SOURCE_COMMIT");
    let commit = env::var("VODKA_GTX_SOURCE_COMMIT").unwrap_or_else(|_| "dev".into());
    println!("cargo:rustc-env=VODKA_GTX_SOURCE_COMMIT={commit}");
    emit_shipped_shaders();
    tauri_build::build();
}
