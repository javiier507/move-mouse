fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent-light".into());
    slint_build::compile_with_config("app-window.slint", config)
        .expect("Could not compile the interface");

    println!("cargo:rerun-if-changed=assets/icons/move-mouse.ico");
    // The .ico is the icon Explorer, the taskbar, and an installer show for the
    // executable. The window icon is set separately, in app-window.slint.
    if std::env::var("CARGO_CFG_TARGET_OS").ok().as_deref() == Some("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icons/move-mouse.ico")
            .compile()
            .expect("Could not embed the Windows application icon");
    }
}
