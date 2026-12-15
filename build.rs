fn main() {
    println!("cargo:rerun-if-changed=Packsmith.ico");
    winresource::WindowsResource::new()
        .set_icon("Packsmith.ico")
        .compile()
        .unwrap();
}
