//! The icon and version information Explorer shows for seshat.exe.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    winresource::WindowsResource::new().set_icon("assets/icon.ico").compile().expect("needs the Windows SDK's rc.exe");
}
