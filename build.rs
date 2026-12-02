use std::env;
use std::fs;
use std::path::Path;

fn main() {
    if cfg!(target_os = "windows") {
        write_version_header();
        embed_resource::compile("resources/app.rc", embed_resource::NONE);
    }
}

/// Writes `version.h` into OUT_DIR (which embed-resource passes to rc.exe as an
/// include directory) so the VERSIONINFO resource always matches Cargo.toml.
fn write_version_header() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is set by Cargo");
    let version = env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION is set by Cargo");
    let part = |name: &str| -> u16 {
        env::var(name)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(0)
    };
    let (major, minor, patch) = (
        part("CARGO_PKG_VERSION_MAJOR"),
        part("CARGO_PKG_VERSION_MINOR"),
        part("CARGO_PKG_VERSION_PATCH"),
    );

    let header = format!(
        "#define APP_VERSION_BIN {major},{minor},{patch},0\n\
         #define APP_VERSION_STR \"{version}\"\n"
    );
    fs::write(Path::new(&out_dir).join("version.h"), header).expect("write version.h");
}
