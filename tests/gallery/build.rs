fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    for probe in ["widget-probe", "event-probe", "form-probe"] {
        slint_build::compile_with_config(format!("ui/{probe}.slint"), config.clone())
            .expect("Failed to compile widget checks");
    }
}
