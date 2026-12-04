use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if let Ok(output) = Command::new("pkg-config")
        .args(["--libs-only-L", "--libs-only-l", "dbus-1"])
        .output()
    {
        if output.status.success() {
            let flags = String::from_utf8_lossy(&output.stdout);
            let mut linked = false;
            for tok in flags.split_whitespace() {
                if let Some(dir) = tok.strip_prefix("-L") {
                    if !dir.is_empty() {
                        println!("cargo:rustc-link-search=native={dir}");
                    }
                } else if let Some(lib) = tok.strip_prefix("-l") {
                    if !lib.is_empty() {
                        println!("cargo:rustc-link-lib={lib}");
                        linked = true;
                    }
                }
            }
            if linked {
                return;
            }
        }
    }

    println!("cargo:rustc-link-lib=dbus-1");
}
