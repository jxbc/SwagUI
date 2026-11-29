fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .as_library("swagui")
        .with_style("fluent-dark".into())
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/swag.slint", config).expect("Failed to compile SwagUI");
    let generated = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("swag.rs");
    let mut source = std::fs::read_to_string(&generated).unwrap();
    let marker = "pub fn init_globals (self : & sp :: Rc < Self >) {";
    assert_eq!(
        source.matches(marker).count(),
        1,
        "Slint library initialization changed"
    );
    let start = source.find(marker).unwrap();
    let next = source[start..]
        .find("pub fn clone_with_window_adapter")
        .unwrap()
        + start;
    let end = source[..next].rfind('}').unwrap();
    source.insert_str(
        end,
        r#"
        let root = self.root_item_tree_weak.clone();
        crate::initialize_globals(self, move || {
            let root = root.upgrade()?;
            let mut adapter = None;
            sp::VRc::borrow_pin(&root).as_ref().window_adapter(true, &mut adapter);
            adapter
        });
    "#,
    );
    std::fs::write(generated, source).unwrap();
}
