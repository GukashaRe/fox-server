// build.rs（项目根目录）
fn main() {
    println!("cargo:rerun-if-changed=migrations");

    #[cfg(windows)]
    check_win10_msvc_workaround();
}

/// Runs the PowerShell helper in diagnostic mode on Windows.
///
/// Cargo builds dependencies before this crate's build script, so an environment
/// variable set here cannot fix an already-failed dependency build. The actual
/// workaround lives in Cargo.toml's dev profile; this check warns if it is missing.
#[cfg(windows)]
fn check_win10_msvc_workaround() {
    use std::path::Path;
    use std::process::Command;

    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("scripts")
        .join("win10-msvc-workaround.ps1");

    if !script.is_file() {
        println!(
            "cargo:warning=Win10 MSVC workaround script not found: {}",
            script.display()
        );
        return;
    }

    println!("cargo:rerun-if-changed={}", script.display());

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-Check")
        .output();

    match output {
        Ok(output) => {
            for line in String::from_utf8_lossy(&output.stdout).lines() {
                let line = line.trim();
                if !line.is_empty() {
                    println!("cargo:warning={line}");
                }
            }
            for line in String::from_utf8_lossy(&output.stderr).lines() {
                let line = line.trim();
                if !line.is_empty() {
                    println!("cargo:warning={line}");
                }
            }
            if !output.status.success() {
                println!(
                    "cargo:warning=Win10 MSVC workaround check exited with {}",
                    output.status
                );
            }
        }
        Err(error) => {
            println!("cargo:warning=Failed to run Win10 MSVC workaround check: {error}");
        }
    }
}
