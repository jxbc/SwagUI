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
    #[serde(default)]
    site: Option<usize>,
    #[serde(default)]
    steps: Vec<String>,
    #[serde(default)]
    nodes: Vec<FlowNode>,
}

#[derive(Clone, Serialize, Deserialize)]
struct FlowNode {
    kind: i32,
    source: String,
    profile: String,
    event: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct CloudConfig {
    kind: i32,
    name: String,
    value: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct ContentRecord {
    id: u64,
    kind: i32,
    prompt: String,
    body: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct CloudState {
    balance: f64,
    spent: f64,
    servers: Vec<Server>,
    sites: Vec<Site>,
    funnels: Vec<Funnel>,
    configs: Vec<CloudConfig>,
    #[serde(default)]
    content: Vec<ContentRecord>,
    #[serde(default)]
    ai_reset_at: u64,
    #[serde(default)]
    ai_provider: i32,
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
            content: Vec::new(),
            ai_reset_at: 0,
            ai_provider: 0,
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
        editing: Option<usize>,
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
                if self.sites.iter().enumerate().any(|(index, site)| {
                    Some(index) != editing && site.domain.eq_ignore_ascii_case(&domain)
                }) {
                    return Err("Этот домен уже используется".into());
                }
                if target < 0 || target as usize >= self.servers.len() {
                    return Err("Выберите сервер".into());
                }
                let site = Site {
                    name: name.into(),
                    domain,
                    server: target as usize,
                    html: if body.trim().is_empty() {
                        site_html(name)
                    } else {
                        body.into()
                    },
                };
                if let Some(index) = editing {
                    let previous = next
                        .sites
                        .get(index)
                        .ok_or("Сайт не найден")?
                        .domain
                        .clone();
                    for funnel in &mut next.funnels {
                        for node in &mut funnel.nodes {
                            if node.source == "Cloud Engine" && node.profile == previous {
                                node.profile = site.domain.clone();
                            }
                        }
                        if !funnel.nodes.is_empty() {
                            funnel.steps = funnel
                                .nodes
                                .iter()
                                .map(|node| {
                                    if node.kind == 0 {
                                        format!("{} / {}", node.source, node.profile)
                                    } else {
                                        node.event.clone()
                                    }
                                })
                                .collect();
                        }
                    }
                    *next.sites.get_mut(index).ok_or("Сайт не найден")? = site;
                } else {
                    next.sites.push(site);
                }
            }
            1 => {
                if detail.is_empty() || detail.chars().any(char::is_whitespace) {
                    return Err("Введите адрес сервера".into());
                }
                let server = Server {
                    name: name.into(),
                    address: detail.into(),
                };
                if let Some(index) = editing {
                    *next.servers.get_mut(index).ok_or("Сервер не найден")? = server;
                } else {
                    next.servers.push(server);
                }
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

    fn with_content(&self, kind: i32, id: &str, prompt: &str, body: &str) -> Result<Self, String> {
        if !(0..=4).contains(&kind) {
            return Err("Выберите тип контента".into());
        }
        if prompt.trim().is_empty() && body.trim().is_empty() {
            return Err("Введите запрос или текст".into());
        }
        let mut next = self.clone();
        let id = if id.is_empty() {
            self.content
                .iter()
                .map(|record| record.id)
                .max()
                .unwrap_or(0)
                + 1
        } else {
            let id = id.parse::<u64>().map_err(|_| "Черновик не найден")?;
            let index = next
                .content
                .iter()
                .position(|record| record.id == id)
                .ok_or("Черновик не найден")?;
            next.content.remove(index);
            id
        };
        next.content.push(ContentRecord {
            id,
            kind,
            prompt: prompt.trim().into(),
            body: body.into(),
        });
        Ok(next)
    }

    fn without_resource(&self, kind: i32, index: usize) -> Result<Self, String> {
        let mut next = self.clone();
        match kind {
            0 if index < next.sites.len() => {
                let domain = next.sites[index].domain.clone();
                next.sites.remove(index);
                next.funnels.retain(|funnel| {
                    funnel.site != Some(index)
                        && !funnel
                            .nodes
                            .iter()
                            .any(|node| node.source == "Cloud Engine" && node.profile == domain)
                });
                for funnel in &mut next.funnels {
                    if let Some(site) = &mut funnel.site {
                        if *site > index {
                            *site -= 1;
                        }
                    }
                }
            }
            1 if index < next.servers.len() => {
                if next.sites.iter().any(|site| site.server == index) {
                    return Err("Сначала перенесите сайты на другой сервер".into());
                }
                next.servers.remove(index);
                for site in &mut next.sites {
                    if site.server > index {
                        site.server -= 1;
                    }
                }
            }
            _ => return Err("Запись не найдена".into()),
        }
        Ok(next)
    }

    fn with_funnel(&self, name: &str, draft: &VecModel<FunnelNode>) -> Result<Self, String> {
        if name.trim().is_empty() {
            return Err("Введите название".into());
        }
        let mut nodes = Vec::new();
        let sources = ["Facebook", "TikTok", "Telegram", "Cloud Engine"];
        for (index, node) in draft.iter().enumerate() {
            if node.kind == 0 {
                let Some(source) = sources.get(node.source as usize) else {
                    return Err(format!("Выберите источник шага {}", index + 1));
                };
                let Some(profile) = node.profiles.row_data(node.profile as usize) else {
                    return Err(format!("Выберите профиль шага {}", index + 1));
                };
                nodes.push(FlowNode {
                    kind: 0,
                    source: source.to_string(),
                    profile: profile.to_string(),
                    event: String::new(),
                });
            } else {
                let Some(event) = node.events.row_data(node.event as usize) else {
                    return Err(format!("Выберите ивент шага {}", index + 1));
                };
                nodes.push(FlowNode {
                    kind: 1,
                    source: String::new(),
                    profile: String::new(),
                    event: event.to_string(),
                });
            }
        }
        if nodes.first().is_none_or(|node| node.kind != 0) {
            return Err("Добавьте первый источник".into());
        }
        let mut next = self.clone();
        let steps = nodes
            .iter()
            .map(|node| {
                if node.kind == 0 {
                    format!("{} / {}", node.source, node.profile)
                } else {
                    node.event.clone()
                }
            })
            .collect();
        next.funnels.push(Funnel {
            name: name.trim().into(),
            site: None,
            steps,
            nodes,
        });
        Ok(next)
    }
}

fn new_funnel_node(kind: i32) -> FunnelNode {
    FunnelNode {
        kind,
        source: -1,
        profile: -1,
        event: -1,
        profiles: ModelRc::default(),
        events: ModelRc::default(),
    }
}

fn refresh_funnel_events(draft: &VecModel<FunnelNode>) {
    let mut source = -1;
    for index in 0..draft.row_count() {
        let Some(mut node) = draft.row_data(index) else {
            continue;
        };
        if node.kind == 0 {
            source = node.source;
            continue;
        }
        let selected = node.events.row_data(node.event as usize);
        let options: Vec<&str> = match source {
            0 => vec!["Подписка на страницу", "Переход по ссылке"],
            1 => vec!["Подписка на профиль", "Просмотр видео", "Переход по ссылке"],
            2 => vec!["Подписка на канал", "Запуск бота", "Переход по ссылке"],
            3 => vec!["Отправка формы", "Покупка", "Переход по ссылке"],
            _ => Vec::new(),
        };
        node.event = selected
            .and_then(|value| options.iter().position(|option| *option == value.as_str()))
            .map(|index| index as i32)
            .unwrap_or(-1);
        node.events = strings(options);
        draft.set_row_data(index, node);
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
    fn update_ai_limit(&mut self, window: &AppWindow, now: u64) -> Result<(), String> {
        let period = 5 * 60 * 60;
        if self.cloud.ai_reset_at == 0 || now >= self.cloud.ai_reset_at {
            let mut next = self.cloud.clone();
            next.ai_reset_at = if next.ai_reset_at == 0 {
                now + period
            } else {
                next.ai_reset_at + ((now - next.ai_reset_at) / period + 1) * period
            };
            self.commit_cloud(next)?;
        }
        let remaining = self.cloud.ai_reset_at.saturating_sub(now);
        window.set_ai_limit_remaining(remaining as f32);
        window.set_ai_limit_label(
            format!(
                "{}:{:02}:{:02}",
                remaining / 3600,
                remaining / 60 % 60,
                remaining % 60
            )
            .into(),
        );
        window.set_ai_provider(self.cloud.ai_provider.clamp(0, 1));
        Ok(())
    }

    fn commit_cloud(&mut self, next: CloudState) -> Result<(), String> {
        next.save(&self.storage)
            .map_err(|_| "Не удалось сохранить данные".to_string())?;
        self.cloud = next;
        Ok(())
    }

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
        let content_modes = ["Видео", "Текст", "Сценарии", "Изображения", "Чат с ИИ"];
        window.set_content_history(
            Rc::new(VecModel::from(
                cloud
                    .content
                    .iter()
                    .rev()
                    .map(|record| swag_ui::SwagListItem {
                        id: record.id.to_string().into(),
                        title: (if record.prompt.is_empty() {
                            &record.body
                        } else {
                            &record.prompt
                        })
                        .lines()
                        .next()
                        .unwrap_or("")
                        .chars()
                        .take(100)
                        .collect::<String>()
                        .into(),
                        description: content_modes
                            .get(record.kind as usize)
                            .unwrap_or(&"Контент")
                            .to_string()
                            .into(),
                        meta: "Черновик".into(),
                        ..Default::default()
                    })
                    .collect::<Vec<_>>(),
            ))
            .into(),
        );
        if window.get_page() == 8 {
            return;
        }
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
                vec!["Воронка", "Маршрут"],
                cloud
                    .funnels
                    .iter()
                    .map(|funnel| vec![funnel.name.clone(), funnel.steps.join(" → ")])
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
    let limit_state = state.clone();
    window.on_tick_ai_limit(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if window.get_platform_index() != 3 || window.get_page() != 8 {
            return;
        }
        if let Err(error) = limit_state
            .borrow_mut()
            .update_ai_limit(&window, unix_seconds())
        {
            window.set_content_error(error.into());
        }
    });
    let weak = window.as_weak();
    let provider_state = state.clone();
    window.on_set_ai_provider(move |provider| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if !(0..=1).contains(&provider) {
            return;
        }
        let mut state = provider_state.borrow_mut();
        let mut next = state.cloud.clone();
        next.ai_provider = provider;
        if state.commit_cloud(next).is_err() {
            window.set_ai_provider(state.cloud.ai_provider.clamp(0, 1));
            window.set_content_error("Не удалось сохранить выбор".into());
        } else {
            window.set_ai_provider(provider);
            window.set_content_error("".into());
        }
    });
    let weak = window.as_weak();
    let content_state = state.clone();
    window.on_save_content(move |kind, id, prompt, body| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if window.get_platform_index() != 3 {
            return;
        }
        let next = content_state
            .borrow()
            .cloud
            .with_content(kind, &id, &prompt, &body);
        let result = next.and_then(|next| content_state.borrow_mut().commit_cloud(next));
        window.set_content_error(
            result
                .as_ref()
                .err()
                .map(String::as_str)
                .unwrap_or("")
                .into(),
        );
        if result.is_ok() {
            window.set_content_mode(-1);
            window.set_content_id("".into());
            window.set_content_prompt("".into());
            window.set_content_body("".into());
            content_state.borrow().refresh(&window);
        }
    });
    let weak = window.as_weak();
    let open_content_state = state.clone();
    window.on_open_content(move |id| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let Ok(id) = id.parse::<u64>() else {
            return;
        };
        let state = open_content_state.borrow();
        let Some(record) = state
            .cloud
            .content
            .iter()
            .find(|record| record.id == id && (0..=4).contains(&record.kind))
        else {
            return;
        };
        window.set_content_mode(record.kind);
        window.set_content_id(record.id.to_string().into());
        window.set_content_prompt(record.prompt.clone().into());
        window.set_content_body(record.body.clone().into());
        window.set_content_error("".into());
    });
    let draft = Rc::new(VecModel::from(vec![new_funnel_node(0)]));
    window.set_funnel_nodes(draft.clone().into());
    let reset_draft = draft.clone();
    window.on_reset_funnel(move || {
        while reset_draft.row_count() > 0 {
            reset_draft.remove(reset_draft.row_count() - 1);
        }
        reset_draft.push(new_funnel_node(0));
    });
    let add_draft = draft.clone();
    window.on_add_funnel_node(move |after, kind| {
        if after < 0 || after as usize >= add_draft.row_count() || !(0..=1).contains(&kind) {
            return;
        }
        add_draft.insert(after as usize + 1, new_funnel_node(kind));
        refresh_funnel_events(&add_draft);
    });
    let remove_draft = draft.clone();
    window.on_remove_funnel_node(move |index| {
        if index > 0 && (index as usize) < remove_draft.row_count() {
            remove_draft.remove(index as usize);
            refresh_funnel_events(&remove_draft);
        }
    });
    let source_draft = draft.clone();
    let source_state = state.clone();
    window.on_set_node_source(move |index, source| {
        let Some(mut node) = source_draft.row_data(index as usize) else {
            return;
        };
        if node.kind != 0 || !(0..=3).contains(&source) {
            return;
        }
        node.source = source;
        node.profile = -1;
        node.profiles = if source == 3 {
            strings(
                source_state
                    .borrow()
                    .cloud
                    .sites
                    .iter()
                    .map(|site| site.domain.clone()),
            )
        } else {
            strings([match source {
                0 => "facebook-01",
                1 => "tiktok-01",
                _ => "telegram-01",
            }])
        };
        source_draft.set_row_data(index as usize, node);
        refresh_funnel_events(&source_draft);
    });
    let profile_draft = draft.clone();
    window.on_set_node_profile(move |index, profile| {
        let Some(mut node) = profile_draft.row_data(index as usize) else {
            return;
        };
        if profile >= 0 && (profile as usize) < node.profiles.row_count() {
            node.profile = profile;
            profile_draft.set_row_data(index as usize, node);
        }
    });
    let event_draft = draft.clone();
    window.on_set_node_event(move |index, event| {
        let Some(mut node) = event_draft.row_data(index as usize) else {
            return;
        };
        if event >= 0 && (event as usize) < node.events.row_count() {
            node.event = event;
            event_draft.set_row_data(index as usize, node);
        }
    });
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
        let editing = if window.get_editing_id().is_empty() {
            None
        } else {
            match window.get_editing_id().parse() {
                Ok(index) => Some(index),
                Err(_) => {
                    window.set_resource_error("Запись не найдена".into());
                    return;
                }
            }
        };
        let result = if kind == 2 {
            cloud_state.borrow().cloud.with_funnel(&name, &draft)
        } else {
            cloud_state
                .borrow()
                .cloud
                .with_resource(kind, &name, &detail, target, &body, editing)
        };
        let next = match result {
            Ok(next) => next,
            Err(error) => {
                window.set_resource_error(error.into());
                return;
            }
        };
        if let Err(error) = cloud_state.borrow_mut().commit_cloud(next) {
            window.set_resource_error(error.into());
            return;
        }
        window.set_resource_error("".into());
        window.set_editing_id("".into());
        if kind == 0 || kind == 1 {
            window.set_infrastructure_tab(if kind == 0 { 1 } else { 0 });
            window.set_page(1);
        } else {
            window.set_page(kind);
        }
        window.set_query("".into());
        cloud_state.borrow().refresh(&window);
        window.invoke_close_cloud_editor();
    });
    let weak = window.as_weak();
    let inspect_state = state.clone();
    window.on_inspect_resource(move |kind, id| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let Ok(index) = id.parse::<usize>() else {
            return;
        };
        let state = inspect_state.borrow();
        window.set_server_in_use(
            kind == 1 && state.cloud.sites.iter().any(|site| site.server == index),
        );
        let message = if kind == 0 {
            let Some(site) = state.cloud.sites.get(index) else {
                return;
            };
            let count = state
                .cloud
                .funnels
                .iter()
                .filter(|funnel| {
                    funnel.site == Some(index)
                        || funnel.nodes.iter().any(|node| {
                            node.source == "Cloud Engine" && node.profile == site.domain
                        })
                })
                .count();
            if count > 0 {
                format!("{}\nБудут удалены связанные воронки: {count}.", site.name)
            } else {
                site.name.clone()
            }
        } else {
            let Some(server) = state.cloud.servers.get(index) else {
                return;
            };
            server.name.clone()
        };
        window.set_delete_message(message.into());
    });
    let weak = window.as_weak();
    let action_state = state.clone();
    window.on_resource_action(move |kind, id, action| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if window.get_platform_index() != 3 {
            return;
        }
        let Ok(index) = id.parse::<usize>() else {
            return;
        };
        let next = {
            let state = action_state.borrow();
            if action == "edit" {
                let (name, detail, target, body) = if kind == 0 {
                    let Some(site) = state.cloud.sites.get(index) else {
                        return;
                    };
                    (
                        site.name.clone(),
                        site.domain.clone(),
                        site.server as i32,
                        site.html.clone(),
                    )
                } else {
                    let Some(server) = state.cloud.servers.get(index) else {
                        return;
                    };
                    (
                        server.name.clone(),
                        server.address.clone(),
                        0,
                        String::new(),
                    )
                };
                window.set_resource_kind(kind);
                window.set_editing_id(id);
                window.set_resource_name(name.into());
                window.set_resource_detail(detail.into());
                window.set_resource_target(target);
                window.set_resource_body(body.into());
                window.set_resource_error("".into());
                window.invoke_open_cloud_editor();
                return;
            } else if action == "duplicate" && kind == 0 {
                let Some(site) = state.cloud.sites.get(index) else {
                    return;
                };
                let (host, suffix) = site
                    .domain
                    .split_once('.')
                    .unwrap_or((&site.domain, "local"));
                let mut number = 1;
                let domain = loop {
                    let number_text = if number == 1 {
                        String::new()
                    } else {
                        number.to_string()
                    };
                    let candidate = format!("{host}-copy{number_text}.{suffix}");
                    if !state
                        .cloud
                        .sites
                        .iter()
                        .any(|site| site.domain == candidate)
                    {
                        break candidate;
                    }
                    number += 1;
                };
                state.cloud.with_resource(
                    0,
                    &format!("{} (копия)", site.name),
                    &domain,
                    site.server as i32,
                    &site.html,
                    None,
                )
            } else if action == "delete" {
                state.cloud.without_resource(kind, index)
            } else {
                Err("Неизвестное действие".into())
            }
        };
        let result = next.and_then(|next| action_state.borrow_mut().commit_cloud(next));
        window.set_resource_error(
            result
                .as_ref()
                .err()
                .map(String::as_str)
                .unwrap_or("")
                .into(),
        );
        if result.is_ok() {
            window.set_selected_site("".into());
            action_state.borrow().refresh(&window);
        }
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
            let mut state = refresh_state.borrow_mut();
            if window.get_platform_index() == 3 && window.get_page() == 8 {
                if let Err(error) = state.update_ai_limit(&window, unix_seconds()) {
                    window.set_content_error(error.into());
                }
            }
            state.refresh(&window);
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

fn unix_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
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
    use std::cell::Cell;
    use std::time::Duration;

    struct TestPlatform(Rc<MinimalSoftwareWindow>, Rc<Cell<Duration>>);

    impl slint::platform::Platform for TestPlatform {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }

        fn duration_since_start(&self) -> Duration {
            self.1.get()
        }
    }

    #[test]
    fn dashboard_and_cloud_workflows_render_in_both_themes() {
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone(), time.clone())))
            .unwrap();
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
        window.invoke_set_node_source(0, 1);
        window.invoke_set_node_profile(0, 0);
        window.invoke_add_funnel_node(0, 0);
        window.invoke_set_node_source(1, 2);
        window.invoke_set_node_profile(1, 0);
        window.invoke_add_funnel_node(1, 1);
        window.invoke_set_node_event(2, 0);
        assert_eq!(
            window
                .get_funnel_nodes()
                .row_data(2)
                .unwrap()
                .events
                .row_data(0)
                .unwrap(),
            "Подписка на канал"
        );
        window.invoke_set_node_source(1, 1);
        assert_eq!(window.get_funnel_nodes().row_data(2).unwrap().event, -1);
        window.invoke_set_node_source(1, 2);
        window.invoke_set_node_profile(1, 0);
        window.invoke_set_node_event(2, 0);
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
        assert_eq!(saved.funnels[0].nodes[0].source, "TikTok");
        assert_eq!(saved.funnels[0].nodes[1].source, "Telegram");
        assert_eq!(saved.funnels[0].nodes[2].event, "Подписка на канал");
        window.invoke_reset_funnel();
        window.invoke_set_node_source(0, 3);
        window.invoke_set_node_profile(0, 2);
        window.invoke_add_funnel_node(0, 1);
        window.invoke_set_node_event(1, 0);
        window.invoke_create_cloud(2, "Site funnel".into(), "".into(), 0, "".into());
        assert!(window.get_resource_error().is_empty());
        window.invoke_inspect_resource(1, "0".into());
        assert!(window.get_server_in_use());
        window.invoke_resource_action(1, "0".into(), "delete".into());
        assert!(!window.get_resource_error().is_empty());
        assert_eq!(window.get_server_count(), "4");
        window.invoke_resource_action(0, "2".into(), "edit".into());
        assert_eq!(window.get_resource_name(), "Test");
        assert_eq!(window.get_resource_detail(), "test.local");
        window.invoke_create_cloud(
            0,
            "Edited site".into(),
            "edited.local".into(),
            1,
            "<h1>Edited</h1>".into(),
        );
        assert!(window.get_resource_error().is_empty());
        assert_eq!(window.get_site_count(), "3");
        for count in ["4", "5"] {
            window.invoke_resource_action(0, "2".into(), "duplicate".into());
            assert!(window.get_resource_error().is_empty());
            assert_eq!(window.get_site_count(), count);
        }
        window.invoke_inspect_resource(0, "2".into());
        assert!(window.get_delete_message().contains("воронки: 1"));
        window.invoke_resource_action(0, "2".into(), "delete".into());
        assert!(window.get_resource_error().is_empty());
        assert_eq!(window.get_site_count(), "4");
        window.invoke_resource_action(1, "2".into(), "edit".into());
        window.invoke_create_cloud(1, "Edited server".into(), "new.local".into(), 0, "".into());
        assert!(window.get_resource_error().is_empty());
        assert_eq!(window.get_server_count(), "4");
        window.invoke_resource_action(1, "2".into(), "delete".into());
        assert!(window.get_resource_error().is_empty());
        assert_eq!(window.get_server_count(), "3");
        let saved = CloudState::load(&storage).unwrap();
        assert_eq!(saved.sites.len(), 4);
        assert_eq!(saved.funnels.len(), 1);
        assert_eq!(saved.funnels[0].nodes[0].source, "TikTok");
        assert_eq!(saved.sites[2].domain, "edited-copy.local");
        assert_eq!(saved.sites[3].domain, "edited-copy2.local");
        assert!(
            saved
                .sites
                .iter()
                .all(|site| site.server < saved.servers.len())
        );
        window.set_page(8);
        window.invoke_refresh();
        assert_eq!(window.get_content_history().row_count(), 0);
        let reset_at = CloudState::load(&storage).unwrap().ai_reset_at;
        assert!(reset_at > unix_seconds());
        window.invoke_set_ai_provider(1);
        let ai_settings = CloudState::load(&storage).unwrap();
        assert_eq!(ai_settings.ai_provider, 1);
        assert_eq!(ai_settings.ai_reset_at, reset_at);
        window.invoke_set_ai_provider(2);
        assert_eq!(window.get_ai_provider(), 1);
        let mut limit_probe = Dashboard::demo();
        limit_probe.storage = storage.join("limit-probe");
        limit_probe.update_ai_limit(&window, 1000).unwrap();
        assert_eq!(window.get_ai_limit_remaining(), 18000.0);
        assert_eq!(window.get_ai_limit_label(), "5:00:00");
        limit_probe.update_ai_limit(&window, 1540).unwrap();
        assert_eq!(window.get_ai_limit_remaining(), 17460.0);
        assert_eq!(window.get_ai_limit_label(), "4:51:00");
        assert_eq!(
            CloudState::load(&limit_probe.storage).unwrap().ai_reset_at,
            19000
        );
        limit_probe.update_ai_limit(&window, 19000).unwrap();
        assert_eq!(window.get_ai_limit_remaining(), 18000.0);
        assert_eq!(limit_probe.cloud.ai_reset_at, 37000);
        limit_probe.update_ai_limit(&window, 199500).unwrap();
        assert_eq!(window.get_ai_limit_remaining(), 17500.0);
        window.invoke_tick_ai_limit();
        assert_eq!(window.get_ai_provider(), 1);
        window.invoke_save_content(0, "".into(), "".into(), "".into());
        assert!(!window.get_content_error().is_empty());
        for kind in 0..=4 {
            window.invoke_save_content(
                kind,
                "".into(),
                format!("Request {kind}").into(),
                "".into(),
            );
            assert!(window.get_content_error().is_empty());
        }
        assert_eq!(window.get_content_history().row_count(), 5);
        window.invoke_open_content("2".into());
        assert_eq!(window.get_content_mode(), 1);
        assert_eq!(window.get_content_prompt(), "Request 1");
        window.invoke_save_content(1, "2".into(), "Edited request".into(), "Saved text".into());
        assert_eq!(window.get_content_history().row_count(), 5);
        assert_eq!(window.get_content_history().row_data(0).unwrap().id, "2");
        let saved = CloudState::load(&storage).unwrap();
        assert_eq!(saved.content.len(), 5);
        assert_eq!(saved.content.last().unwrap().body, "Saved text");
        let mut legacy = serde_json::to_value(&saved).unwrap();
        legacy.as_object_mut().unwrap().remove("content");
        legacy.as_object_mut().unwrap().remove("ai_reset_at");
        legacy.as_object_mut().unwrap().remove("ai_provider");
        assert!(
            serde_json::from_value::<CloudState>(legacy)
                .unwrap()
                .content
                .is_empty()
        );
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
        window.set_platform_index(3);
        window.set_page(8);
        window.invoke_refresh();
        adapter.set_size(slint::PhysicalSize::new(1240, 820));
        let mut pixels = vec![slint::Rgb8Pixel::default(); 1240 * 820];
        for milliseconds in [0, 650, 1500, 2800, 3400] {
            time.set(Duration::from_millis(milliseconds));
            for _ in 0..3 {
                slint::platform::update_timers_and_animations();
                window.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(&mut pixels, 1240);
                });
            }
            if milliseconds == 650 {
                assert!(
                    window.get_studio_intro_progress() > 0.1
                        && window.get_studio_intro_progress() < 0.5
                );
            }
            if milliseconds >= 2800 {
                assert!((window.get_studio_intro_progress() - 1.0).abs() < 0.01);
            }
        }
        for (width, height) in [(1240, 820), (880, 680)] {
            adapter.set_size(slint::PhysicalSize::new(width, height));
            for mode in -1..=4 {
                window.set_content_mode(mode);
                for light in [true, false] {
                    window.global::<swag_ui::SwagTheme>().set_light(light);
                    let mut pixels =
                        vec![slint::Rgb8Pixel::default(); width as usize * height as usize];
                    window.window().request_redraw();
                    assert!(adapter.draw_if_needed(|renderer| {
                        renderer.render(&mut pixels, width as usize);
                    }));
                    assert!(pixels.windows(2).any(|pair| pair[0] != pair[1]));
                }
            }
        }
    }
}
