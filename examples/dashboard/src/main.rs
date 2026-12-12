use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use swag_ui::SwagTableRow;

slint::include_modules!();

#[derive(Clone, Serialize, Deserialize)]
struct Server {
    name: String,
    address: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Site {
    name: String,
    domain: String,
    server: usize,
    html: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Funnel {
    name: String,
    site: usize,
    steps: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct CloudConfig {
    kind: i32,
    name: String,
    value: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct CloudState {
    balance: f64,
    spent: f64,
    servers: Vec<Server>,
    sites: Vec<Site>,
    funnels: Vec<Funnel>,
    configs: Vec<CloudConfig>,
}

impl CloudState {
    fn demo() -> Self {
        Self {
            balance: 86.4,
            spent: 13.0,
            servers: (1..=3)
                .map(|index| Server {
                    name: format!("server-{index:02}"),
                    address: format!("server-{index:02}.local"),
                })
                .collect(),
            sites: (1..=2)
                .map(|index| Site {
                    name: format!("site-{index:02}"),
                    domain: format!("site-{index:02}.local"),
                    server: index - 1,
                    html: site_html(&format!("site-{index:02}")),
                })
                .collect(),
            funnels: Vec::new(),
            configs: Vec::new(),
        }
    }

    fn load(storage: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        match std::fs::read(storage.join("cloud.json")) {
            Ok(data) => Ok(serde_json::from_slice(&data)?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::demo()),
            Err(error) => Err(error.into()),
        }
    }

    fn save(&self, storage: &Path) -> Result<(), Box<dyn std::error::Error>> {
        std::fs::create_dir_all(storage)?;
        for (index, site) in self.sites.iter().enumerate() {
            let path = storage.join("sites").join(index.to_string());
            std::fs::create_dir_all(&path)?;
            std::fs::write(path.join("index.html"), &site.html)?;
        }
        let temporary = storage.join("cloud.json.tmp");
        std::fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(temporary, storage.join("cloud.json"))?;
        Ok(())
    }

    fn with_resource(
        &self,
        kind: i32,
        name: &str,
        detail: &str,
        target: i32,
        body: &str,
    ) -> Result<Self, String> {
        let name = name.trim();
        let detail = detail.trim();
        if name.is_empty() {
            return Err("Введите название".into());
        }
        let mut next = self.clone();
        match kind {
            0 => {
                let domain = detail.to_ascii_lowercase();
                if !domain.contains('.')
                    || domain.split('.').any(|part| {
                        part.is_empty()
                            || part.starts_with('-')
                            || part.ends_with('-')
                            || !part.chars().all(|character| {
                                character.is_ascii_alphanumeric() || character == '-'
                            })
                    })
                {
                    return Err("Введите домен, например site.local".into());
                }
                if self
                    .sites
                    .iter()
                    .any(|site| site.domain.eq_ignore_ascii_case(&domain))
                {
                    return Err("Этот домен уже используется".into());
                }
                if target < 0 || target as usize >= self.servers.len() {
                    return Err("Выберите сервер".into());
                }
                next.sites.push(Site {
                    name: name.into(),
                    domain,
                    server: target as usize,
                    html: if body.trim().is_empty() {
                        site_html(name)
                    } else {
                        body.into()
                    },
                });
            }
            1 => {
                if detail.is_empty() || detail.chars().any(char::is_whitespace) {
                    return Err("Введите адрес сервера".into());
                }
                next.servers.push(Server {
                    name: name.into(),
                    address: detail.into(),
                });
            }
            2 => {
                if target < 0 || target as usize >= self.sites.len() {
                    return Err("Выберите сайт".into());
                }
                let steps: Vec<String> = body
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(String::from)
                    .collect();
                if steps.is_empty() {
                    return Err("Добавьте шаги, каждый с новой строки".into());
                }
                next.funnels.push(Funnel {
                    name: name.into(),
                    site: target as usize,
                    steps,
                });
            }
            3..=6 => {
                if detail.is_empty() {
                    return Err("Заполните параметры".into());
                }
                next.configs.push(CloudConfig {
                    kind,
                    name: name.into(),
                    value: detail.into(),
                });
            }
            _ => return Err("Неизвестный раздел".into()),
        }
        Ok(next)
    }
}

fn site_html(name: &str) -> String {
    let name = name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    format!(
        "<!doctype html><html lang=\"ru\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{name}</title></head><body><h1>{name}</h1></body></html>"
    )
}

#[derive(Clone)]
struct Link {
    platform: i32,
    name: String,
    url: String,
    clicks: u32,
    earnings: f64,
}

struct Dashboard {
    links: Vec<Link>,
    events: Vec<(i32, String)>,
    cloud: CloudState,
    storage: PathBuf,
}

impl Dashboard {
    fn demo() -> Self {
        Self {
            links: [
                (0, "Facebook", "https://facebook.com/", 6053, 12408.0),
                (0, "Campaign 01", "https://facebook.com/ads/", 4200, 8610.5),
                (
                    0,
                    "Campaign 02",
                    "https://facebook.com/business/",
                    2047,
                    4196.83,
                ),
                (0, "Campaign 03", "https://facebook.com/", 818, 1677.0),
                (1, "TikTok", "https://tiktok.com/", 0, 0.0),
                (2, "Telegram", "https://t.me/", 0, 0.0),
            ]
            .into_iter()
            .map(|(platform, name, url, clicks, earnings)| Link {
                platform,
                name: name.into(),
                url: url.into(),
                clicks,
                earnings,
            })
            .collect(),
            events: Vec::new(),
            cloud: CloudState::demo(),
            storage: PathBuf::new(),
        }
    }

    fn create_link(&mut self, platform: i32, name: &str, url: &str) -> Result<(), &'static str> {
        if !(0..3).contains(&platform) {
            return Err("Select Facebook, TikTok or Telegram");
        }
        let name = name.trim();
        let url = url.trim();
        if name.is_empty() {
            return Err("Enter a name");
        }
        let host = url
            .strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
            .unwrap_or("")
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("");
        if host.is_empty()
            || host.starts_with('.')
            || host.ends_with('.')
            || host.contains('@')
            || url.chars().any(char::is_whitespace)
            || url.contains('\\')
        {
            return Err("Enter a valid http or https URL");
        }
        self.links.push(Link {
            platform,
            name: name.into(),
            url: url.into(),
            clicks: 0,
            earnings: 0.0,
        });
        self.events.push((platform, format!("Created {name}")));
        Ok(())
    }

    fn refresh(&self, window: &AppWindow) {
        if window.get_platform_index() == 3 {
            self.refresh_cloud(window);
            return;
        }
        let platform = window.get_platform_index();
        let page = window.get_page();
        let query = window.get_query().to_lowercase();
        let links: Vec<_> = self
            .links
            .iter()
            .filter(|link| link.platform == platform)
            .collect();
        let factor = match window.get_period_index() {
            0 => 0.24,
            2 => 2.7,
            _ => 1.0,
        };
        let total: f64 = links.iter().map(|link| link.earnings).sum::<f64>() * factor;
        let clicks =
            (links.iter().map(|link| link.clicks).sum::<u32>() as f64 * factor).round() as u32;
        window.set_earnings(money(total).into());
        window.set_clicks(clicks.to_string().into());
        window.set_epc(
            money(if clicks > 0 {
                total / clicks as f64
            } else {
                0.0
            })
            .into(),
        );
        window.set_link_count(links.len().to_string().into());
        let shape: &[f32] = match window.get_period_index() {
            0 => &[0.3, 0.5, 0.15, 1.8, 0.6, 0.3, 1.4],
            2 => &[
                0.2, 0.3, 0.8, 2.4, 0.3, 0.2, 0.6, 1.7, 0.5, 0.3, 1.0, 3.4, 0.4, 0.6, 0.9, 1.3,
                0.4, 1.6,
            ],
            _ => &[
                0.06, 0.06, 0.08, 4.2, 0.08, 0.07, 0.06, 0.08, 0.05, 0.2, 2.4, 1.5, 1.1, 0.08,
                0.18, 0.07, 0.8, 0.17, 0.75, 0.08, 0.6, 0.16, 0.07, 0.6, 0.08, 1.3, 0.5, 0.2, 0.07,
                0.07, 1.1,
            ],
        };
        let sum: f32 = shape.iter().sum();
        let chart_total = if page == 4 {
            clicks as f32
        } else {
            total as f32
        };
        window.set_earnings_data(
            Rc::new(VecModel::from(
                shape
                    .iter()
                    .map(|value| value / sum * chart_total)
                    .collect::<Vec<_>>(),
            ))
            .into(),
        );
        let (columns, values): (Vec<&str>, Vec<Vec<String>>) = match page {
            2 => (vec!["From", "Message", "Date"], Vec::new()),
            3 => (
                vec!["Link", "Clicks", "Earnings"],
                links
                    .iter()
                    .map(|link| {
                        vec![
                            link.name.clone(),
                            ((link.clicks as f64 * factor).round() as u32).to_string(),
                            money(link.earnings * factor),
                        ]
                    })
                    .collect(),
            ),
            5 => (
                vec!["Event", "Platform"],
                self.events
                    .iter()
                    .rev()
                    .filter(|(source, _)| *source == platform)
                    .map(|(_, event)| {
                        vec![
                            event.clone(),
                            window
                                .get_platforms()
                                .row_data(platform as usize)
                                .unwrap_or_default()
                                .to_string(),
                        ]
                    })
                    .collect(),
            ),
            6 => (vec!["Customer", "Email", "Earnings"], Vec::new()),
            _ => (
                vec!["Name", "URL", "Clicks", "Earnings"],
                links
                    .iter()
                    .map(|link| {
                        vec![
                            link.name.clone(),
                            link.url.clone(),
                            ((link.clicks as f64 * factor).round() as u32).to_string(),
                            money(link.earnings * factor),
                        ]
                    })
                    .collect(),
            ),
        };
        show_table(window, columns, values, &query);
    }

    fn refresh_cloud(&self, window: &AppWindow) {
        let cloud = &self.cloud;
        window.set_balance(money(cloud.balance).into());
        window.set_spent(money(cloud.spent).into());
        window.set_server_count(cloud.servers.len().to_string().into());
        window.set_site_count(cloud.sites.len().to_string().into());
        window.set_server_options(strings(
            cloud.servers.iter().map(|server| server.name.clone()),
        ));
        window.set_site_options(strings(cloud.sites.iter().map(|site| site.name.clone())));
        let daily = [
            0.1_f32, 0.2, 0.15, 0.25, 0.2, 0.3, 0.2, 0.4, 0.6, 0.3, 0.35, 0.3, 0.5, 0.7, 0.4, 0.6,
            0.4, 0.3, 0.5, 0.8, 0.6, 0.4, 0.35, 0.7, 0.5, 0.65, 0.4, 0.5, 0.7, 0.85,
        ];
        let sum: f32 = daily.iter().sum();
        window.set_earnings_data(
            Rc::new(VecModel::from(
                daily
                    .iter()
                    .map(|value| value / sum * cloud.spent as f32)
                    .collect::<Vec<_>>(),
            ))
            .into(),
        );
        let (columns, values, empty): (Vec<&str>, Vec<Vec<String>>, &str) = match window.get_page()
        {
            1 if window.get_infrastructure_tab() == 0 => (
                vec!["Сервер", "Адрес", "Сайты"],
                cloud
                    .servers
                    .iter()
                    .enumerate()
                    .map(|(index, server)| {
                        vec![
                            server.name.clone(),
                            server.address.clone(),
                            cloud
                                .sites
                                .iter()
                                .filter(|site| site.server == index)
                                .count()
                                .to_string(),
                        ]
                    })
                    .collect(),
                "Нет серверов",
            ),
            0 | 1 => (
                vec!["Сайт", "Домен", "Сервер", "Статус"],
                cloud
                    .sites
                    .iter()
                    .map(|site| {
                        vec![
                            site.name.clone(),
                            site.domain.clone(),
                            cloud
                                .servers
                                .get(site.server)
                                .map(|server| server.name.clone())
                                .unwrap_or_default(),
                            "Локально".into(),
                        ]
                    })
                    .collect(),
                "Нет сайтов",
            ),
            2 => (
                vec!["Воронка", "Сайт", "Шаги"],
                cloud
                    .funnels
                    .iter()
                    .map(|funnel| {
                        vec![
                            funnel.name.clone(),
                            cloud
                                .sites
                                .get(funnel.site)
                                .map(|site| site.name.clone())
                                .unwrap_or_default(),
                            funnel.steps.join(" → "),
                        ]
                    })
                    .collect(),
                "Нет воронок",
            ),
            page => {
                let (detail, empty) = match page {
                    3 => ("Провайдер", "Нет платежных систем"),
                    4 => ("Адрес", "Нет подключений"),
                    5 => ("Браузер", "Нет профилей"),
                    _ => ("Версия Android", "Нет эмуляторов"),
                };
                (
                    vec!["Название", detail, "Статус"],
                    cloud
                        .configs
                        .iter()
                        .filter(|config| config.kind == page)
                        .map(|config| {
                            vec![config.name.clone(), config.value.clone(), "Настроен".into()]
                        })
                        .collect(),
                    empty,
                )
            }
        };
        window.set_empty_message(empty.into());
        show_table(window, columns, values, &window.get_query().to_lowercase());
    }
}

fn show_table(window: &AppWindow, columns: Vec<&str>, values: Vec<Vec<String>>, query: &str) {
    window.set_columns(strings(columns));
    window.set_rows(
        Rc::new(VecModel::from(
            values
                .into_iter()
                .enumerate()
                .filter(|(_, cells)| {
                    cells
                        .iter()
                        .any(|cell| cell.to_lowercase().contains(&query))
                })
                .map(|(index, cells)| SwagTableRow {
                    id: index.to_string().into(),
                    cells: strings(cells),
                })
                .collect::<Vec<_>>(),
        ))
        .into(),
    );
}

fn strings(values: impl IntoIterator<Item = impl Into<SharedString>>) -> ModelRc<SharedString> {
    Rc::new(VecModel::from(
        values.into_iter().map(Into::into).collect::<Vec<_>>(),
    ))
    .into()
}

fn money(value: f64) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    let formatted = format!("{value:.2}");
    let (whole, fraction) = formatted.split_once('.').unwrap();
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("${grouped}.{fraction}")
}

fn setup(window: &AppWindow, storage: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let mut dashboard = Dashboard::demo();
    dashboard.cloud = CloudState::load(&storage)?;
    dashboard.storage = storage;
    let state = Rc::new(RefCell::new(dashboard));
    let weak = window.as_weak();
    let cloud_state = state.clone();
    window.on_create_cloud(move |kind, name, detail, target, body| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if window.get_platform_index() != 3 {
            window.set_resource_error("Выберите Cloud Engine".into());
            return;
        }
        let result = cloud_state
            .borrow()
            .cloud
            .with_resource(kind, &name, &detail, target, &body);
        let next = match result {
            Ok(next) => next,
            Err(error) => {
                window.set_resource_error(error.into());
                return;
            }
        };
        if next.save(&cloud_state.borrow().storage).is_err() {
            window.set_resource_error("Не удалось сохранить данные".into());
            return;
        }
        cloud_state.borrow_mut().cloud = next;
        window.set_resource_error("".into());
        if kind == 0 || kind == 1 {
            window.set_infrastructure_tab(if kind == 0 { 1 } else { 0 });
            window.set_page(1);
        } else {
            window.set_page(kind);
        }
        window.set_query("".into());
        cloud_state.borrow().refresh(&window);
    });
    let weak = window.as_weak();
    let preview_state = state.clone();
    window.on_open_site(move |id| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let state = preview_state.borrow();
        let Some(index) = id
            .parse::<usize>()
            .ok()
            .filter(|index| *index < state.cloud.sites.len())
        else {
            return;
        };
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let path = state.storage.join("sites").join(index.to_string());
            std::fs::create_dir_all(&path)?;
            std::fs::write(path.join("index.html"), &state.cloud.sites[index].html)?;
            let file = path.join("index.html");
            #[cfg(target_os = "windows")]
            std::process::Command::new("explorer.exe")
                .arg(&file)
                .spawn()?;
            #[cfg(target_os = "macos")]
            std::process::Command::new("open").arg(&file).spawn()?;
            #[cfg(all(unix, not(target_os = "macos")))]
            std::process::Command::new("xdg-open").arg(&file).spawn()?;
            Ok(())
        })();
        window.set_resource_error(
            if result.is_err() {
                "Не удалось открыть сайт"
            } else {
                ""
            }
            .into(),
        );
    });
    let weak = window.as_weak();
    let refresh_state = state.clone();
    window.on_refresh(move || {
        if let Some(window) = weak.upgrade() {
            refresh_state.borrow().refresh(&window);
        }
    });
    let weak = window.as_weak();
    window.on_create_link(move |name, url| {
        if let Some(window) = weak.upgrade() {
            let result = state
                .borrow_mut()
                .create_link(window.get_platform_index(), &name, &url);
            window.set_link_error(result.err().unwrap_or("").into());
            if result.is_ok() {
                window.set_page(1);
                window.set_query("".into());
                state.borrow().refresh(&window);
            }
        }
    });
    window.invoke_refresh();
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = AppWindow::new()?;
    let storage = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(window.get_workspace_name().as_str())
        .join("cloud-engine");
    setup(&window, storage)?;
    window.run()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};

    struct TestPlatform(Rc<MinimalSoftwareWindow>);

    impl slint::platform::Platform for TestPlatform {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn dashboard_and_cloud_workflows_render_in_both_themes() {
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone()))).unwrap();
        let window = AppWindow::new().unwrap();
        let storage = std::env::temp_dir().join(format!(
            "swag-dashboard-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        setup(&window, storage.clone()).unwrap();
        assert_eq!(window.get_rows().row_count(), 4);
        assert_eq!(window.get_earnings(), "$26,892.33");
        window.set_query("campaign 02".into());
        window.invoke_refresh();
        assert_eq!(window.get_rows().row_count(), 1);
        window.set_query("".into());
        window.set_platform_index(2);
        window.invoke_refresh();
        assert_eq!(window.get_rows().row_count(), 1);
        assert_eq!(window.get_earnings(), "$0.00");
        window.invoke_create_link("Engine".into(), "javascript:alert(1)".into());
        assert!(!window.get_link_error().is_empty());
        assert_eq!(window.get_rows().row_count(), 1);
        window.invoke_create_link("Engine".into(), "https://example.com/engine".into());
        assert!(window.get_link_error().is_empty());
        assert_eq!(window.get_rows().row_count(), 2);
        window.set_page(5);
        window.invoke_refresh();
        assert_eq!(window.get_rows().row_count(), 1);
        window.set_page(0);
        window.set_platform_index(0);
        window.set_period_index(0);
        window.invoke_refresh();
        assert_eq!(window.get_earnings_data().row_count(), 7);
        assert_eq!(window.get_earnings(), "$6,454.16");
        window.set_platform_index(3);
        window.set_page(0);
        window.invoke_refresh();
        assert_eq!(window.get_balance(), "$86.40");
        assert_eq!(window.get_spent(), "$13.00");
        assert_eq!(window.get_server_count(), "3");
        assert_eq!(window.get_site_count(), "2");
        assert_eq!(window.get_rows().row_count(), 2);
        window.invoke_create_cloud(0, "Test".into(), "site-01.local".into(), 0, "".into());
        assert!(!window.get_resource_error().is_empty());
        window.invoke_create_cloud(
            0,
            "Test".into(),
            "test.local".into(),
            0,
            "<h1>Test</h1>".into(),
        );
        assert!(window.get_resource_error().is_empty());
        assert_eq!(window.get_site_count(), "3");
        assert_eq!(
            std::fs::read_to_string(storage.join("sites/2/index.html")).unwrap(),
            "<h1>Test</h1>"
        );
        window.invoke_create_cloud(1, "Test server".into(), "server.local".into(), 0, "".into());
        assert_eq!(window.get_server_count(), "4");
        window.invoke_create_cloud(2, "Test funnel".into(), "".into(), 2, "".into());
        assert!(!window.get_resource_error().is_empty());
        window.invoke_create_cloud(
            2,
            "Test funnel".into(),
            "".into(),
            2,
            "Страница\nЗаказ\nОплата".into(),
        );
        assert!(window.get_resource_error().is_empty());
        assert_eq!(window.get_page(), 2);
        assert_eq!(window.get_rows().row_count(), 1);
        window.set_query("missing".into());
        window.invoke_refresh();
        assert_eq!(window.get_rows().row_count(), 0);
        window.set_query("".into());
        for kind in 3..=6 {
            window.invoke_create_cloud(
                kind,
                "Test config".into(),
                "Test value".into(),
                0,
                "".into(),
            );
            assert!(window.get_resource_error().is_empty());
            assert_eq!(window.get_rows().row_count(), 1);
        }
        let saved = CloudState::load(&storage).unwrap();
        assert_eq!(saved.sites.len(), 3);
        assert_eq!(saved.servers.len(), 4);
        assert_eq!(saved.funnels[0].steps.len(), 3);
        assert_eq!(saved.configs.len(), 4);
        for (width, height) in [(1240, 820), (880, 680)] {
            adapter.set_size(slint::PhysicalSize::new(width, height));
            for platform in [0, 3] {
                window.set_platform_index(platform);
                for page in 0..=7 {
                    window.set_page(page);
                    window.invoke_refresh();
                    for light in [true, false] {
                        window.global::<swag_ui::SwagTheme>().set_light(light);
                        let mut buffer =
                            vec![slint::Rgb8Pixel::default(); width as usize * height as usize];
                        assert!(adapter.draw_if_needed(|renderer| {
                            renderer.render(&mut buffer, width as usize);
                        }));
                        assert!(buffer.windows(2).any(|pixels| pixels[0] != pixels[1]));
                    }
                }
            }
        }
    }
}
