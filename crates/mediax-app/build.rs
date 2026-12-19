fn main() {
    // Version SSOT: the repository-root VERSION file is the single source of
    // truth. It is injected into the binary and the Windows resource block,
    // and CI (scripts/version.py check) verifies every other surface matches.
    let version = std::fs::read_to_string("../../VERSION")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string());
    let channel = if let Some((_, pre)) = version.split_once('-') {
        if pre.starts_with("alpha") {
            "alpha"
        } else if pre.starts_with("beta") {
            "beta"
        } else if pre.starts_with("rc") {
            "rc"
        } else {
            "prerelease"
        }
    } else {
        "stable"
    };
    let git_sha = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=MEDIAX_VERSION={version}");
    println!("cargo:rustc-env=MEDIAX_CHANNEL={channel}");
    println!("cargo:rustc-env=MEDIAX_GIT_SHA={git_sha}");
    println!("cargo:rerun-if-changed=../../VERSION");

    slint_build::compile("ui/main.slint").expect("Slint UI compilation failed");
    println!("cargo:rerun-if-changed=ui/");

    // Embed the application icon + version metadata into the Windows binary.
    #[cfg(target_os = "windows")]
    {
        // Numeric core for Windows PE FileVersion / ProductVersion (strips -alpha.1, etc.).
        let core_version = version.split('-').next().unwrap_or(&version);
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/MediaX.ico");
        res.set("ProductName", "MediaX");
        res.set("FileDescription", "MediaX - Download. Convert. Manage.");
        res.set("CompanyName", "PrivMITLab");
        res.set("LegalCopyright", "MIT License (c) 2026 PrivMITLab");
        res.set("OriginalFilename", "MediaX.exe");
        res.set("ProductVersion", &format!("{core_version}.0"));
        res.set("FileVersion", &format!("{core_version}.0"));
        res.compile()
            .expect("failed to embed Windows version resource");
        println!("cargo:rerun-if-changed=../../assets/MediaX.ico");
    }
}
