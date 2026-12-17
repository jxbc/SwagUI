#[derive(Default)]
struct ComponentApi {
    base: String,
    exported: bool,
    parameters: Vec<(String, String)>,
    events: Vec<String>,
    methods: Vec<String>,
}

fn scan_depth(text: &str, depth: &mut i32, quoted: &mut bool, escaped: &mut bool) {
    for character in text.chars() {
        if *quoted {
            if *escaped {
                *escaped = false;
            } else if character == '\\' {
                *escaped = true;
            } else if character == '"' {
                *quoted = false;
            }
        } else if character == '"' {
            *quoted = true;
        } else if character == '{' {
            *depth += 1;
        } else if character == '}' {
            *depth -= 1;
        }
    }
}

fn generate_component_help(output: &std::path::Path) {
    let path = "../../ui/swag.slint";
    println!("cargo:rerun-if-changed={path}");
    let entry = std::fs::read_to_string(path).expect("Failed to read component exports");
    let mut source = String::new();
    let mut public_names = std::collections::BTreeSet::new();
    for line in entry.lines() {
        let Some((names, module)) = line
            .strip_prefix("export { ")
            .and_then(|line| line.split_once(" } from \""))
        else {
            continue;
        };
        public_names.extend(names.split(',').map(|name| name.trim().to_string()));
        let module = std::path::Path::new(path)
            .parent()
            .unwrap()
            .join(module.trim_end_matches("\";"));
        println!("cargo:rerun-if-changed={}", module.display());
        source.push_str(&std::fs::read_to_string(module).expect("Failed to read component API"));
        source.push('\n');
    }
    let mut components = std::collections::BTreeMap::<String, ComponentApi>::new();
    let mut current: Option<(String, ComponentApi)> = None;
    let (mut depth, mut quoted, mut escaped) = (0, false, false);
    for line in source.lines() {
        let trimmed = line.trim();
        if current.is_none() {
            let declaration = trimmed.strip_prefix("export ").unwrap_or(trimmed);
            if let Some(header) = declaration.strip_prefix("component ") {
                let name = header.split_whitespace().next().unwrap().to_string();
                let base = header
                    .split_once("inherits ")
                    .unwrap()
                    .1
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .trim_end_matches('{')
                    .to_string();
                let exported = public_names.contains(&name);
                current = Some((
                    name,
                    ComponentApi {
                        base,
                        exported,
                        ..Default::default()
                    },
                ));
                depth = 0;
                scan_depth(line, &mut depth, &mut quoted, &mut escaped);
            }
        } else {
            if depth == 1 {
                let api = &mut current.as_mut().unwrap().1;
                for prefix in ["in property <", "in-out property <", "out property <"] {
                    if let Some(property) = trimmed.strip_prefix(prefix) {
                        let (kind, rest) = property.split_once('>').unwrap();
                        let name = rest
                            .trim_start()
                            .split(|character: char| {
                                !character.is_alphanumeric() && character != '-'
                            })
                            .next()
                            .unwrap();
                        if !name.starts_with("api-") {
                            let choices = match kind {
                                "ButtonKind" => {
                                    " (solid, soft, muted, glass, success, danger, blue, ghost, jelly)"
                                }
                                "PerformanceMode" => " (balanced, super-performance)",
                                "ChartKind" => {
                                    " (line, area, step, steam, bars, horizontal-bars, scatter, donut)"
                                }
                                "ButtonSize" => " (regular, small)",
                                "CodeInputMode" => " (number, text, key)",
                                "TextKind" => " (body, h1, h2, h3, h4, h5, h6, caption)",
                                _ => "",
                            };
                            let read_only = if prefix == "out property <" {
                                " [read only]"
                            } else {
                                ""
                            };
                            api.parameters
                                .push((name.into(), format!("{name}: {kind}{choices}{read_only}")));
                        }
                    }
                }
                if let Some(event) = trimmed
                    .strip_prefix("callback ")
                    .or_else(|| trimmed.strip_prefix("pure callback "))
                {
                    let event = event.split(';').next().unwrap().trim();
                    api.events.push(if event.contains('(') {
                        event.into()
                    } else {
                        format!("{event}()")
                    });
                }
                if let Some(method) = trimmed.strip_prefix("public function ") {
                    api.methods
                        .push(method.split('{').next().unwrap().trim().into());
                }
            }
            scan_depth(line, &mut depth, &mut quoted, &mut escaped);
        }
        if current.is_some() && depth == 0 {
            let (name, api) = current.take().unwrap();
            components.insert(name, api);
        }
    }
    components.insert(
        "Text".into(),
        ComponentApi {
            parameters: [
                ("text", "string"),
                ("font-family", "string"),
                ("font-size", "length"),
                ("font-weight", "int"),
                ("color", "color"),
                ("wrap", "TextWrap"),
                ("overflow", "TextOverflow"),
            ]
            .into_iter()
            .map(|(name, kind)| (name.into(), format!("{name}: {kind}")))
            .collect(),
            ..Default::default()
        },
    );
    let mut generated = String::from(
        "fn describe_component(name: &str) -> swag_ui::SwagComponentInfo {\nmatch name {\n",
    );
    for (name, own) in &components {
        if !own.exported {
            continue;
        }
        let mut parameters = Vec::new();
        let mut events = Vec::new();
        let mut methods = Vec::new();
        let mut parameter_names = std::collections::BTreeSet::new();
        let mut event_names = std::collections::BTreeSet::new();
        let mut method_names = std::collections::BTreeSet::new();
        let mut ancestor = Some(own);
        while let Some(api) = ancestor {
            for (key, declaration) in &api.parameters {
                if parameter_names.insert(key.clone()) {
                    parameters.push((key.clone(), declaration.clone()));
                }
            }
            for event in &api.events {
                if event_names.insert(event.split('(').next().unwrap().to_string()) {
                    events.push(event.clone());
                }
            }
            for method in &api.methods {
                if method_names.insert(method.split('(').next().unwrap().to_string()) {
                    methods.push(method.clone());
                }
            }
            ancestor = components.get(&api.base);
        }
        let priority: &[&str] = match name.as_str() {
            "SwagButton" => &[
                "text",
                "icon",
                "kind",
                "size",
                "flexible",
                "enabled",
                "loading",
                "horizontal-padding",
            ],
            "SwagText" => &[
                "text",
                "kind",
                "font-size",
                "font-weight",
                "color",
                "wrap",
                "overflow",
                "font-family",
            ],
            "SwagInput" => &[
                "text",
                "label",
                "placeholder",
                "type",
                "with-eye-hide",
                "suggestions",
                "enabled",
                "read-only",
            ],
            "SwagTextArea" => &[
                "text",
                "label",
                "placeholder",
                "field-height",
                "enabled",
                "read-only",
            ],
            "SwagTabs" | "liquid-tabs" | "jelly-tabs" => &[
                "tabs",
                "current-index",
                "animated",
                "liquid",
                "scale",
                "enabled",
                "jelly",
                "jelly-blur",
            ],
            "mi-switcher" | "android-switcher" | "ios-switcher" | "switcher"
            | "liquid-switcher" | "jelly-switcher" => &[
                "checked",
                "text",
                "scale",
                "enabled",
                "jelly",
                "jelly-blur",
                "jelly-strength",
            ],
            "SwagSelect" => &[
                "options",
                "current-index",
                "value",
                "placeholder",
                "label",
                "enabled",
            ],
            "SwagDatePicker" => &[
                "value",
                "minimum",
                "maximum",
                "highlight-today",
                "disable-past",
                "enabled",
                "size",
            ],
            "SwagMultiSelect" => &[
                "options",
                "selected-indices",
                "show-badges",
                "values",
                "placeholder",
                "label",
                "enabled",
            ],
            _ => &[],
        };
        parameters.sort_by_key(|(key, _)| {
            priority
                .iter()
                .position(|candidate| *candidate == key.as_str())
                .unwrap_or(priority.len())
        });
        let parameters = parameters
            .into_iter()
            .take(8)
            .map(|(_, value)| value)
            .collect::<Vec<_>>()
            .join("\n");
        let events = events.join("\n");
        let methods = methods.join("\n");
        let usage = format!("import {{ {name} }} from \"@swagui\";");
        generated.push_str(&format!("{name:?} => swag_ui::SwagComponentInfo {{ name: {name:?}.into(), usage: {usage:?}.into(), parameters: {parameters:?}.into(), events: {events:?}.into(), methods: {methods:?}.into() }},\n"));
    }
    generated.push_str(r#"
_ if name.starts_with("MynaIcons.") => swag_ui::SwagComponentInfo {
    name: name.into(),
    usage: format!("import {{ MynaIcons }} from \"@swagui\";\nicon: {name};").into(),
    parameters: "icon / Image.source: image\nImage.width / height: length\nImage.colorize: color".into(),
    ..Default::default()
},
_ => swag_ui::SwagComponentInfo { name: name.into(), ..Default::default() }
}
}
"#);
    std::fs::write(output.join("component-help.rs"), generated)
        .expect("Failed to generate component help");
}

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg-bin=swag-ui=/STACK:8388608");
    }
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    generate_component_help(&output);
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
    slint_build::compile_with_config("ui/app-window.slint", config)
        .expect("Failed to compile component gallery");
}
