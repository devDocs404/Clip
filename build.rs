use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/clip.ico");

    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
        let ico_path = manifest_dir.join("assets").join("clip.ico");

        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id(ico_path.to_str().expect("valid UTF-8 ico path"), "1");
        res.set("ProductName", "Clip");
        res.set("CompanyName", "devDocs404");
        res.set("FileDescription", "Clip — Clipboard Optimizer");
        res.set("OriginalFilename", "clip.exe");
        res.set("LegalCopyright", "© 2026 devDocs404. MIT licensed.");
        if let Err(err) = res.compile() {
            panic!("winresource failed to compile icon resource: {err}");
        }
    }
}
