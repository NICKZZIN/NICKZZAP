//! Compiles translations and embeds the icons and version information in
//! Windows executables.

fn main() {
    fastframe_i18n::build::compile_catalogs("assets/i18n");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        const EXTRA_ICONS: &[(&str, &str)] = &[
            ("packaging/windows/icons/whatsapp-purple.ico", "2"),
            ("packaging/windows/icons/whatsapp-classic.ico", "3"),
            ("packaging/windows/icons/whatsapp-flat.ico", "4"),
            ("packaging/windows/icons/whatsapp-circle.ico", "5"),
            ("packaging/windows/icons/whatsapp-solid.ico", "6"),
            ("packaging/windows/icons/whatsapp-outline.ico", "7"),
            ("packaging/windows/icons/whatsapp-cyan.ico", "8"),
        ];
        println!("cargo:rerun-if-changed=packaging/windows/zapfast.ico");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("packaging/windows/zapfast.ico")
            .set("ProductName", "ZapFast Plus")
            .set("FileDescription", "ZapFast Plus");
        for &(path, id) in EXTRA_ICONS {
            println!("cargo:rerun-if-changed={path}");
            resource.set_icon_with_id(path, id);
        }
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Windows resources not embedded: {error}");
        }
    }
}
