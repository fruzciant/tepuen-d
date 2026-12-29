//! Gives the Windows executable its icon and name.

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/windows/tepuen-d.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("../../packaging/windows/tepuen-d.ico")
        .set("ProductName", "Tepuen-D")
        .set("FileDescription", "Tepuen-D")
        .set("CompanyName", "Daniel Socarras")
        .set(
            "LegalCopyright",
            "© 2026 Daniel Socarras y Mauricio A. Licencia MIT.",
        )
        .compile()
        .expect("add the icon to the executable");
}
