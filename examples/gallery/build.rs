fn main() {
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=assets/phone-wallpaper.png");
    image::open("assets/phone-wallpaper.png")
        .expect("Failed to load phone wallpaper")
        .resize(360, 640, image::imageops::FilterType::Triangle)
        .blur(25.0)
        .save(output.join("phone-wallpaper-blurred.png"))
        .expect("Failed to prepare blurred phone wallpaper");
    let config = slint_build::CompilerConfiguration::new()
        .with_include_paths(vec![output])
        .with_style("fluent-dark".into())
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/widget-probe.slint", config.clone())
        .expect("Failed to compile widget checks");
    slint_build::compile_with_config("ui/app-window.slint", config)
        .expect("Failed to compile component gallery");
}
