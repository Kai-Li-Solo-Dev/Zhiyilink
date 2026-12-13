use std::fs;
use std::path::Path;

fn body_after_types(src: &str) -> &str {
    src.find("\npub fn ").map(|i| &src[i + 1..]).unwrap_or(src)
}

fn main() {
    let units = [
        "rust_units/core_verdict/core_verdict.rs",
        "rust_units/scope_rust/scope_rust.rs",
        "rust_units/readers_rust/readers_rust.rs",
        "rust_units/path_resolver_rust/path_resolver_rust.rs",
        "rust_units/linker_rust/linker_rust.rs",
        "rust_units/guide_rust/guide_rust.rs",
        "rust_units/cli_rust/cli_rust.rs",
    ];
    for u in &units {
        println!("cargo:rerun-if-changed={}", u);
    }
    let cli_src = fs::read_to_string(units[6]).expect("read cli_rust.rs");
    let header_end = cli_src.find("\npub fn ").expect("pub fn in cli_rust.rs");
    let mut bundle = String::from(&cli_src[..header_end]);
    bundle.push('\n');
    for u in &units {
        let src = fs::read_to_string(u).expect("read unit");
        bundle.push_str(body_after_types(&src));
        bundle.push('\n');
    }
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    fs::write(Path::new(&out_dir).join("zhiyilink_bundle.rs"), bundle).expect("write bundle");
}
