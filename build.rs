use std::{env, fs, path::PathBuf, process::Command};

fn resource_compiler() -> Option<PathBuf> {
    if let Some(rc) = env::var_os("PATH").and_then(|path| {
        env::split_paths(&path)
            .map(|p| p.join("rc.exe"))
            .find(|p| p.is_file())
    }) {
        return Some(rc);
    }
    let sdk = env::var_os("WindowsSdkDir").map(PathBuf::from);
    let default = PathBuf::from(
        env::var_os("ProgramFiles(x86)").unwrap_or_else(|| r"C:\Program Files (x86)".into()),
    )
    .join(r"Windows Kits\10");
    for root in sdk.into_iter().chain([default]) {
        let bin = root.join("bin");
        let mut candidates = vec![bin.join("x64/rc.exe")];
        if let Ok(versions) = fs::read_dir(bin) {
            candidates.extend(versions.flatten().map(|v| v.path().join("x64/rc.exe")));
        }
        if let Some(rc) = candidates.into_iter().filter(|p| p.is_file()).max() {
            return Some(rc);
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=assets/garast.ico");
    println!("cargo:rerun-if-changed=assets/garast.rc");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    println!("cargo:rerun-if-env-changed=PATH");
    let Some(rc) = resource_compiler() else {
        println!("cargo:warning=Windows SDK rc.exe unavailable. Garast will lack its embedded icon and version information.");
        return;
    };
    let resource = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("garast.res");
    let status = Command::new(rc)
        .current_dir("assets")
        .args(["/nologo", "/fo"])
        .arg(&resource)
        .arg("garast.rc")
        .status()
        .expect("run the Windows resource compiler");
    assert!(status.success(), "could not compile garast.rc");
    println!("cargo:rustc-link-arg-bin=garast={}", resource.display());
}
