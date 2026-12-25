use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect_svgs(dir: &Path, out: &mut Vec<PathBuf>) {
    if !dir.exists() {
        return;
    }
    let mut children = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", dir.display()))
        .map(|entry| entry.expect("failed to read asset directory entry").path())
        .collect::<Vec<_>>();
    children.sort();
    for child in children {
        if child.is_dir() {
            collect_svgs(&child, out);
        } else if child
            .extension()
            .is_some_and(|extension| extension == "svg")
        {
            out.push(child);
        }
    }
}

fn compress_tree(
    manifest_dir: &Path,
    out_dir: &Path,
    source_dir: &str,
    key_prefix: &str,
    generated: &mut Vec<String>,
    index: &mut usize,
) {
    let root = manifest_dir.join(source_dir);
    let mut files = Vec::new();
    collect_svgs(&root, &mut files);
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        let relative = file
            .strip_prefix(&root)
            .expect("asset path must be inside its asset root")
            .to_string_lossy()
            .replace('\\', "/");
        let source = fs::read(&file)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", file.display()));
        let compressed = miniz_oxide::deflate::compress_to_vec(&source, 10);
        let output_name = format!("map_asset_{index}.bin");
        let output_path = out_dir.join(&output_name);
        fs::write(&output_path, compressed)
            .unwrap_or_else(|error| panic!("failed to write {}: {error}", output_path.display()));
        generated.push(format!(
            "    EmbeddedMapAsset {{ key: {:?}, compressed: include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{}\")) }},",
            format!("{key_prefix}/{relative}"),
            output_name
        ));
        *index += 1;
    }
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("out dir"));
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("assets").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("assets/catalog.json").display()
    );

    let mut generated = Vec::new();
    let mut index = 0usize;
    compress_tree(
        &manifest_dir,
        &out_dir,
        "assets/maps",
        "maps",
        &mut generated,
        &mut index,
    );
    compress_tree(
        &manifest_dir,
        &out_dir,
        "assets/variants",
        "variants",
        &mut generated,
        &mut index,
    );

    let source = format!(
        "pub struct EmbeddedMapAsset {{\n    pub key: &'static str,\n    pub compressed: &'static [u8],\n}}\n\npub static EMBEDDED_MAP_ASSETS: &[EmbeddedMapAsset] = &[\n{}\n];\n",
        generated.join("\n")
    );
    fs::write(out_dir.join("map_assets.rs"), source).expect("failed to write generated map assets");
}
