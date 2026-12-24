//! Windows: puts the icon and version information into soliddraw.exe (the Explorer, the taskbar and
//! the installer's shortcuts show them). Needs the Windows SDK's resource compiler, so it only
//! runs when building on Windows.
fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/soliddraw.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && cfg!(windows) {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("packaging/windows/soliddraw.ico");
        res.set("ProductName", "SolidDraw");
        res.set("FileDescription", "SolidDraw – 2D-CAD");
        res.set("CompanyName", "DWI-INC");
        res.set("LegalCopyright", "MIT License");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon resource not embedded: {e}");
        }
    }
}
