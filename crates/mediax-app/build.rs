fn main() {
    slint_build::compile("ui/main.slint").expect("Slint UI compilation failed");
    println!("cargo:rerun-if-changed=ui/");

    // Embed the application icon + version metadata into the Windows binary.
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/MediaX.ico");
        res.set("ProductName", "MediaX");
        res.set("FileDescription", "MediaX - Download. Convert. Manage.");
        res.set("CompanyName", "PrivMITLab");
        res.set("LegalCopyright", "MIT License (c) 2026 PrivMITLab");
        res.set("OriginalFilename", "MediaX.exe");
        res.compile()
            .expect("failed to embed Windows version resource");
        println!("cargo:rerun-if-changed=../../assets/MediaX.ico");
    }
}
