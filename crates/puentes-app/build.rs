//! Gives the Windows executable its icon and name.

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/windows/puentes.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("../../packaging/windows/puentes.ico")
        .set("ProductName", "Puentes")
        .set("FileDescription", "Puentes")
        .compile()
        .expect("add the icon to the executable");
}
