fn main() {
    slint_build::compile("ui/main.slint").expect("Slint UI compilation failed");
    println!("cargo:rerun-if-changed=ui/");
}
