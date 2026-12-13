#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();
include!(concat!(env!("OUT_DIR"), "/component-help.rs"));

use slint::Model;
use slint::winit_030::{
    CustomApplicationHandler, EventResult, WinitWindowAccessor,
    winit::{
        event::WindowEvent,
        event_loop::{ActiveEventLoop, ControlFlow},
        window::{Window, WindowId},
    },
};
use swag_ui::{MynaIcon, MynaIcons};

const TARGET_FPS: u32 = 144;

struct FramePacer {
    window: std::rc::Rc<std::cell::RefCell<Option<slint::Weak<AppWindow>>>>,
    next_frame: std::time::Instant,
    pending_redraw: bool,
    occluded: bool,
}

impl CustomApplicationHandler for FramePacer {
    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        _winit_window: Option<&Window>,
        _slint_window: Option<&slint::Window>,
        event: &WindowEvent,
    ) -> EventResult {
        let Some(window) = self.window.borrow().as_ref().and_then(slint::Weak::upgrade) else {
            return EventResult::Propagate;
        };
        if window.window().with_winit_window(|native| native.id()) != Some(window_id) {
            return EventResult::Propagate;
        }
        match event {
            WindowEvent::Occluded(occluded) => self.occluded = *occluded,
            WindowEvent::RedrawRequested => {
                let now = std::time::Instant::now();
                if now < self.next_frame {
                    self.pending_redraw = true;
                    return EventResult::PreventDefault;
                }
                let interval = std::time::Duration::from_secs_f64(1.0 / TARGET_FPS as f64);
                self.next_frame += interval;
                if self.next_frame <= now {
                    self.next_frame = now + interval;
                }
                self.pending_redraw = false;
            }
            _ => {}
        }
        EventResult::Propagate
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) -> EventResult {
        let Some(window) = self.window.borrow().as_ref().and_then(slint::Weak::upgrade) else {
            return EventResult::Propagate;
        };
        let visible = window.window().with_winit_window(|native| {
            native.is_visible() != Some(false) && native.is_minimized() != Some(true)
        }) == Some(true);
        if self.occluded || !visible {
            self.pending_redraw = false;
            return EventResult::Propagate;
        }
        if !self.pending_redraw && !window.window().has_active_animations() {
            return EventResult::Propagate;
        }
        let now = std::time::Instant::now();
        let mut wake = self.next_frame;
        if now >= wake {
            window.window().with_winit_window(Window::request_redraw);
            wake = now + std::time::Duration::from_secs_f64(1.0 / TARGET_FPS as f64);
        }
        if let Some(timer) = slint::platform::duration_until_next_timer_update() {
            wake = wake.min(now + timer);
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(wake));
        EventResult::Propagate
    }
}

fn search_suggestions(query: &str) -> Vec<slint::SharedString> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }

    [
        "Solid button",
        "Soft button",
        "Muted button",
        "Glass button",
        "Success button",
        "Danger button",
        "Blue button",
        "Icon button",
        "Small icons",
        "Alerts",
        "Code block",
        "Select",
        "Multi-select",
        "Checkboxes",
        "Radio buttons",
        "Password input",
        "File picker",
        "Drag and drop",
        "Small buttons",
        "Rounded buttons",
        "Flexible",
        "Jelly",
        "Tabs",
        "Animated tabs",
        "Navigation bar",
        "Collapse",
        "Text input",
        "Rounded inputs",
        "Textarea",
        "Key code input",
        "Masked phone input",
        "Slider",
        "Liquid slider",
        "Number input",
        "Progress and loading",
        "Spinner",
        "Tooltip",
        "Badges and chips",
        "Menus and overlays",
        "Context menu",
        "Popover",
        "Drawer",
        "Bottom sheet",
        "Lists and tables",
        "TreeView",
        "Date picker",
        "Time picker",
        "MynaUI icons",
        "Typography",
        "Headings",
        "Body text",
        "Default modal",
        "Confirmation modal",
        "Danger modal",
    ]
    .into_iter()
    .filter(|item| item.to_lowercase().contains(&query))
    .map(slint::SharedString::from)
    .collect()
}

fn filter_icons(icons: &[MynaIcon], query: &str) -> Vec<MynaIcon> {
    let query = query.trim().to_lowercase();
    icons
        .iter()
        .filter(|icon| icon.name.to_lowercase().contains(&query))
        .cloned()
        .collect()
}

fn main() -> Result<(), slint::PlatformError> {
    let paced_window = std::rc::Rc::new(std::cell::RefCell::new(None));
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_custom_application_handler(FramePacer {
            window: paced_window.clone(),
            next_frame: std::time::Instant::now(),
            pending_redraw: false,
            occluded: false,
        })
        .select()?;
    let window = AppWindow::new()?;
    let api_help = window.global::<swag_ui::SwagApiHelp>();
    api_help.on_describe(|name| describe_component(name.as_str()));
    api_help.set_enabled(true);
    *paced_window.borrow_mut() = Some(window.as_weak());
    let weak_window = window.as_weak();
    window.on_search_edited(move |query| {
        if let Some(window) = weak_window.upgrade() {
            window.set_search_suggestions(
                std::rc::Rc::new(slint::VecModel::from(search_suggestions(&query))).into(),
            );
        }
    });
    let icons: Vec<MynaIcon> = window.global::<MynaIcons>().get_all().iter().collect();
    window.set_icon_items(std::rc::Rc::new(slint::VecModel::from(icons.clone())).into());
    let icons_window = window.as_weak();
    window.on_icon_search_edited(move |query| {
        if let Some(window) = icons_window.upgrade() {
            window.set_icon_items(
                std::rc::Rc::new(slint::VecModel::from(filter_icons(&icons, &query))).into(),
            );
        }
    });
    window.run()
}

#[cfg(test)]
mod tests {
    use super::{MynaIcon, filter_icons, search_suggestions};

    mod widget_probe {
        include!(concat!(env!("OUT_DIR"), "/widget-probe.rs"));
    }

    mod event_probe {
        include!(concat!(env!("OUT_DIR"), "/event-probe.rs"));
    }

    mod form_probe {
        include!(concat!(env!("OUT_DIR"), "/form-probe.rs"));
    }

    #[test]
    fn layouts_align_mixed_controls_and_form_data_collects_named_fields() {
        use slint::platform::WindowAdapter;
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::{ComponentHandle, Model};
        use std::rc::Rc;
        struct TestPlatform(Rc<MinimalSoftwareWindow>);
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone()))).unwrap();
        let window = form_probe::FormProbe::new().unwrap();
        let files = Rc::new(slint::VecModel::from(vec![
            "C:/one.txt".into(),
            "C:/two.txt".into(),
        ]));
        window.set_files(files.clone().into());
        adapter.set_size(slint::PhysicalSize::new(760, 700));
        window.show().unwrap();
        for _ in 0..3 {
            slint::platform::update_timers_and_animations();
        }
        let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(760, 700);
        adapter.draw_if_needed(|renderer| {
            renderer.render(pixels.make_mut_slice(), 760);
        });
        assert!((window.get_cancel_center() - window.get_open_center()).abs() < 0.1);
        assert!((window.get_small_center() - window.get_regular_center()).abs() < 0.1);
        assert!((window.get_small_center() - window.get_grid_center()).abs() < 0.1);
        assert!(
            (window.get_small_horizontal_center() - window.get_small_cell_center()).abs() < 0.1
        );
        assert!(
            (window.get_regular_horizontal_center() - window.get_regular_cell_center()).abs() < 0.1
        );
        assert!((window.get_action_gap() - 12.0).abs() < 0.1);
        assert_eq!(window.get_host_height(), window.get_unnamed_height());
        let data = window.invoke_collect();
        assert_eq!(data.name, "connection");
        assert_eq!(
            data.fields.row_count(),
            14,
            "Fields: {:?}",
            data.fields
                .iter()
                .map(|field| field.name)
                .collect::<Vec<_>>()
        );
        assert_eq!(data.field("host").unwrap().value, "example.org");
        assert_eq!(data.field("port").unwrap().number, 443.0);
        assert!(data.field("verify").unwrap().checked);
        assert!(!data.field("proxy").unwrap().checked);
        assert_eq!(
            data.field("protocols")
                .unwrap()
                .values
                .iter()
                .collect::<Vec<_>>(),
            vec!["HTTP", "SOCKS"]
        );
        assert_eq!(data.field("family").unwrap().value, "IPv6");
        assert_eq!(
            data.field("family").unwrap().kind,
            swag_ui::SwagFieldKind::RadioGroup
        );
        assert_eq!(data.field("phone").unwrap().value, "123456");
        assert!(!data.field("disabled").unwrap().enabled);
        assert_eq!(data.field("volume").unwrap().number, 25.0);
        assert_eq!(data.field("files").unwrap().values.row_count(), 2);
        files.push("C:/three.txt".into());
        assert_eq!(data.field("files").unwrap().values.row_count(), 2);
        assert_eq!(
            window
                .invoke_collect()
                .field("files")
                .unwrap()
                .values
                .row_count(),
            3
        );
        assert_eq!(data.field("date").unwrap().value, "2026-12-06");
        assert_eq!(data.field("time").unwrap().value, "13:07");
        assert_eq!(
            data.field("code").unwrap().kind,
            swag_ui::SwagFieldKind::Code
        );
        assert_eq!(data.field("custom").unwrap().value, "42");
        assert!(data.field("nested-only").is_none());
        let nested = window.invoke_collect_nested();
        assert_eq!(nested.name, "nested");
        assert_eq!(nested.fields.row_count(), 1);
        window.invoke_edit();
        for _ in 0..3 {
            slint::platform::update_timers_and_animations();
        }
        let changed = window.invoke_collect();
        assert_eq!(changed.field("host").unwrap().value, "changed.example");
        assert_eq!(changed.field("port").unwrap().number, 8080.0);
        assert!(changed.field("proxy").unwrap().checked);
        assert_eq!(data.field("host").unwrap().value, "example.org");
        window.set_include_disabled(false);
        assert_eq!(window.invoke_collect().fields.row_count(), 13);
        if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
            std::fs::create_dir_all(&directory).unwrap();
            image::save_buffer(
                std::path::PathBuf::from(directory).join("layouts-and-form.png"),
                pixels.as_bytes(),
                760,
                700,
                image::ColorType::Rgb8,
            )
            .unwrap();
        }
        window.hide().unwrap();
    }

    #[test]
    fn tables_follow_mutable_models_and_report_right_clicked_source_rows() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{PointerEventButton, WindowAdapter, WindowEvent};
        use slint::{ComponentHandle, Model, ModelRc, VecModel};
        use std::rc::Rc;
        struct TestPlatform(Rc<MinimalSoftwareWindow>);
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone()))).unwrap();
        let window = widget_probe::WidgetProbe::new().unwrap();
        adapter.set_size(slint::PhysicalSize::new(1000, 900));
        let first_cells = Rc::new(VecModel::from(vec!["First".into(), "10".into()]));
        let rows = Rc::new(VecModel::from(vec![
            swag_ui::SwagTableRow {
                id: "a".into(),
                cells: first_cells.clone().into(),
            },
            swag_ui::SwagTableRow {
                id: "b".into(),
                cells: Rc::new(VecModel::from(vec!["Second".into(), "20".into()])).into(),
            },
        ]));
        window.set_table_rows(rows.clone().into());
        window.show().unwrap();
        window.invoke_sort_table(1, true);
        let order = |model: ModelRc<i32>| model.iter().collect::<Vec<_>>();
        assert_eq!(order(window.get_table_order()), vec![0, 1]);
        rows.push(swag_ui::SwagTableRow {
            id: "c".into(),
            cells: Rc::new(VecModel::from(vec!["Third".into(), "5".into()])).into(),
        });
        assert_eq!(order(window.get_table_order()), vec![2, 0, 1]);
        first_cells.set_row_data(1, "40".into());
        assert_eq!(order(window.get_table_order()), vec![2, 1, 0]);
        rows.remove(2);
        assert_eq!(order(window.get_table_order()), vec![1, 0]);
        slint::platform::update_timers_and_animations();
        let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(1000, 900);
        adapter.draw_if_needed(|renderer| {
            renderer.render(pixels.make_mut_slice(), 1000);
        });
        for pressed in [true, false] {
            let position = slint::LogicalPosition::new(320.0, 342.0);
            adapter.window().dispatch_event(if pressed {
                WindowEvent::PointerPressed {
                    position,
                    button: PointerEventButton::Right,
                }
            } else {
                WindowEvent::PointerReleased {
                    position,
                    button: PointerEventButton::Right,
                }
            });
        }
        assert_eq!(window.get_table_context_index(), 1);
        assert_eq!(window.get_table_context_id(), "b");
        assert_eq!(window.get_table_selection(), -1);
        assert!((window.get_table_context_position().x - 20.0).abs() < 0.1);
        assert!((window.get_table_context_position().y - 62.0).abs() < 0.1);
        window.hide().unwrap();
    }

    #[test]
    fn charts_render_variants_track_edits_and_clear_hover() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{PointerEventButton, WindowAdapter, WindowEvent};
        use slint::{ComponentHandle, Model};
        use std::rc::Rc;
        struct TestPlatform(Rc<MinimalSoftwareWindow>);
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone()))).unwrap();
        adapter.set_size(slint::PhysicalSize::new(640, 360));
        let window = event_probe::ChartProbe::new().unwrap();
        let values = Rc::new(slint::VecModel::from(vec![
            18.0, 25.0, 22.0, 40.0, 34.0, 46.0, 42.0, 60.0,
        ]));
        window.set_values(values.clone().into());
        window.show().unwrap();
        let render = || {
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(640, 360);
            for _ in 0..3 {
                slint::platform::update_timers_and_animations();
                adapter.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(pixels.make_mut_slice(), 640);
                });
            }
            pixels
        };
        let config = window.global::<swag_ui::SwagConfig>();
        assert_eq!(config.get_render_margin(), 200.0);
        assert_eq!(config.get_render_retain_margin(), 100.0);
        config.set_performance_mode(swag_ui::PerformanceMode::SuperPerformance);
        assert_eq!(config.get_render_margin(), 200.0);
        assert_eq!(config.get_render_retain_margin(), 100.0);
        let mut baseline_frames = Vec::new();
        for mode in [
            swag_ui::PerformanceMode::Balanced,
            swag_ui::PerformanceMode::SuperPerformance,
        ] {
            config.set_performance_mode(mode);
            values.set_vec(vec![18.0, 25.0, 22.0, 40.0, 34.0, 46.0, 42.0, 60.0]);
            window.set_kind(swag_ui::ChartKind::Area);
            window.set_clicks(0);
            render();
            let position = slint::LogicalPosition::new(71.0, 100.0);
            window
                .window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            render();
            assert_eq!(window.get_hover_index(), 0);
            for value in [18.0, 33.0] {
                values.set_row_data(0, value);
                render();
                window.window().dispatch_event(WindowEvent::PointerPressed {
                    position,
                    button: PointerEventButton::Left,
                });
                window
                    .window()
                    .dispatch_event(WindowEvent::PointerReleased {
                        position,
                        button: PointerEventButton::Left,
                    });
                render();
                assert_eq!(window.get_selected_value(), value);
            }
            assert_eq!(window.get_clicks(), 2);
            window.window().dispatch_event(WindowEvent::PointerExited);
            render();
            assert_eq!(window.get_hover_index(), -1);
            let mut frame_index = 0;
            for kind in [
                swag_ui::ChartKind::Line,
                swag_ui::ChartKind::Area,
                swag_ui::ChartKind::Step,
                swag_ui::ChartKind::Steam,
                swag_ui::ChartKind::Bars,
                swag_ui::ChartKind::HorizontalBars,
                swag_ui::ChartKind::Scatter,
                swag_ui::ChartKind::Donut,
            ] {
                window.set_kind(kind);
                let image = render();
                if mode == swag_ui::PerformanceMode::Balanced {
                    baseline_frames.push(image.as_bytes().to_vec());
                } else {
                    assert_eq!(
                        image.as_bytes(),
                        baseline_frames[frame_index].as_slice(),
                        "Visual difference in {kind:?}"
                    );
                }
                frame_index += 1;
                let colored = image
                    .as_slice()
                    .iter()
                    .filter(|p| p.r.max(p.g).max(p.b) - p.r.min(p.g).min(p.b) > 20)
                    .count();
                assert!(colored > 100, "Missing chart data for {kind:?}");
                assert!(!window.window().has_active_animations());
            }
            window.set_kind(swag_ui::ChartKind::Line);
            values.set_vec(
                (0..10_000)
                    .map(|index| (index % 31) as f32)
                    .collect::<Vec<_>>(),
            );
            render();
            let position = slint::LogicalPosition::new(70.0 + 5001.0 / 9999.0 * 530.0, 100.0);
            window
                .window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            render();
            assert_eq!(window.get_hover_index(), 5001);
            window.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            window
                .window()
                .dispatch_event(WindowEvent::PointerReleased {
                    position,
                    button: PointerEventButton::Left,
                });
            render();
            assert_eq!(window.get_selected_value(), (5001 % 31) as f32);
            values.set_vec(Vec::new());
            render();
            assert_eq!(window.get_hover_index(), -1);
            values.push(42.0);
            values.push(24.0);
            render();
            window
                .window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            render();
            assert!(window.get_hover_index() >= 0);
        }
        config.set_render_margin(80.0);
        config.set_performance_mode(swag_ui::PerformanceMode::Balanced);
        assert_eq!(config.get_render_margin(), 80.0);
        let geometry_updates = Rc::new(std::cell::Cell::new(0));
        let latest = Rc::new(std::cell::Cell::new(0.0));
        let updates = geometry_updates.clone();
        let captured = latest.clone();
        window
            .global::<swag_ui::WidgetLogic>()
            .on_chart(move |_, data, _, _| {
                updates.set(updates.get() + 1);
                captured.set(data.row_data(0).unwrap_or_default());
                Default::default()
            });
        values.set_vec(vec![1.0, 2.0]);
        config.set_performance_mode(swag_ui::PerformanceMode::SuperPerformance);
        render();
        assert!(geometry_updates.get() > 0);
        window.set_chart_y(1000.0);
        render();
        let before = geometry_updates.get();
        values.set_row_data(0, 42.0);
        render();
        assert_eq!(geometry_updates.get(), before);
        window.set_chart_y(30.0);
        render();
        assert_eq!(geometry_updates.get(), before + 1);
        assert_eq!(latest.get(), 42.0);
        window.hide().unwrap();
    }

    #[test]
    fn compact_controls_submenus_and_bottom_panels_follow_content() {
        use slint::ComponentHandle;
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{WindowAdapter, WindowEvent};
        use std::{cell::Cell, rc::Rc, time::Duration};

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            time: Rc<Cell<Duration>>,
        }
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.adapter.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.time.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            time: time.clone(),
        }))
        .unwrap();
        let window = event_probe::CompactProbe::new().unwrap();
        adapter.set_size(slint::PhysicalSize::new(760, 620));
        window.show().unwrap();
        let render = |ms, name: &str| {
            time.set(time.get() + Duration::from_millis(ms));
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(760, 620);
            for _ in 0..3 {
                slint::platform::update_timers_and_animations();
                adapter.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(pixels.make_mut_slice(), 760);
                });
            }
            if !name.is_empty() {
                if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
                    std::fs::create_dir_all(&directory).unwrap();
                    image::save_buffer(
                        std::path::PathBuf::from(directory).join(format!("compact-{name}.png")),
                        pixels.as_bytes(),
                        760,
                        620,
                        image::ColorType::Rgb8,
                    )
                    .unwrap();
                }
            }
            pixels
        };
        render(0, "plain");
        assert_eq!(window.get_select_height(), 36.0);
        assert_eq!(window.get_input_height(), 36.0);
        let expanded_height = window.get_menu_height();
        window.invoke_choose(2, -1);
        render(0, "");
        render(280, "collapsed");
        assert!(window.get_menu_height() < expanded_height - 90.0);
        window.invoke_choose(2, -1);
        render(0, "");
        render(280, "");
        window.invoke_choose(2, 1);
        assert_eq!(window.get_selected_id(), "euroleague");
        assert_eq!(window.get_selections(), 1);
        window.invoke_choose(1, -1);
        window.invoke_choose(2, 2);
        window.invoke_choose(99, 0);
        assert_eq!(window.get_selections(), 1);
        window.set_controls_enabled(false);
        window.invoke_choose(0, -1);
        assert_eq!(window.get_selections(), 1);
        window.set_controls_enabled(true);

        for jelly in [false, true] {
            window.set_jelly(jelly);
            window.invoke_show_select();
            render(0, "");
            assert!(window.get_select_open());
            window.window().dispatch_event(WindowEvent::KeyPressed {
                text: slint::platform::Key::DownArrow.into(),
            });
            window.window().dispatch_event(WindowEvent::KeyPressed {
                text: slint::platform::Key::Return.into(),
            });
            render(0, "");
            assert!(!window.get_select_open());
            assert_eq!(window.get_selected_index(), if jelly { 0 } else { 1 });
        }
        window.set_animated(false);
        render(0, "jelly");
        window.set_sheet_open(true);
        render(0, "sheet");
        let short_height = window.get_sheet_height();
        assert!(
            short_height > 150.0 && short_height < 300.0,
            "{short_height}"
        );
        assert_eq!(window.get_sheet_y() + short_height, 608.0);
        window.set_tall(true);
        render(0, "tall-sheet");
        assert!(window.get_sheet_height() > short_height);
        assert!(window.get_sheet_height() <= 596.0);
        window.set_tall(false);
        window.set_flush(true);
        render(0, "edge-sheet");
        assert_eq!(window.get_sheet_y() + window.get_sheet_height(), 620.0);
        assert_eq!(window.get_sheet_width(), 760.0);
        window.set_sheet_panel_width(480.0);
        render(0, "narrow-edge-sheet");
        assert_eq!(window.get_sheet_width(), 480.0);
        assert_eq!(window.get_sheet_y() + window.get_sheet_height(), 620.0);
        window.set_sheet_panel_width(1000.0);
        render(0, "");
        assert_eq!(window.get_sheet_width(), 760.0);
        window.set_sheet_panel_width(760.0);
        window.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Escape.into(),
        });
        assert!(!window.get_sheet_open());
        window.set_flush(false);
        window.set_animated(true);
        window.set_sheet_open(true);
        render(0, "");
        render(100, "sheet-motion");
        assert!(window.get_sheet_y() > 620.0 - window.get_sheet_height() - 12.0);
        render(300, "");
        assert_eq!(window.get_sheet_y() + window.get_sheet_height(), 608.0);
        window.set_sheet_open(false);
        render(0, "");
        render(400, "");
        window.set_animated(false);
        window.set_modal_open(true);
        render(0, "bottom-modal");
        assert_eq!(window.get_modal_width(), 460.0);
        window.set_flush(true);
        window.set_modal_panel_width(480.0);
        render(0, "narrow-edge-modal");
        assert_eq!(window.get_modal_width(), 480.0);
        window.set_modal_panel_width(1000.0);
        render(0, "");
        assert_eq!(window.get_modal_width(), 760.0);
        window.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Escape.into(),
        });
        assert!(!window.get_modal_open());

        window.window().dispatch_event(WindowEvent::PointerExited);
        let idle = render(0, "");
        for x in [44.0, 176.0] {
            window.window().dispatch_event(WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x, 98.0),
            });
            let hovered = render(0, "bright-hover");
            for (px, py) in [(x as usize, 98usize), (x as usize + 5, 102usize)] {
                let before = idle.as_slice()[py * 760 + px];
                let after = hovered.as_slice()[py * 760 + px];
                assert!(
                    after.r.saturating_add(2) >= before.r
                        && after.g.saturating_add(2) >= before.g
                        && after.b.saturating_add(2) >= before.b,
                    "Hover darkened the surface: {before:?} -> {after:?}"
                );
            }
        }
        window.hide().unwrap();
    }

    #[test]
    fn jelly_controls_preserve_input_dragging_and_settle_after_release() {
        use slint::ComponentHandle;
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{PointerEventButton, WindowAdapter, WindowEvent};
        use std::{cell::Cell, rc::Rc, time::Duration};

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            time: Rc<Cell<Duration>>,
        }
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.adapter.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.time.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            time: time.clone(),
        }))
        .unwrap();
        let window = event_probe::JellyProbe::new().unwrap();
        window.set_blur_enabled(false);
        adapter.set_size(slint::PhysicalSize::new(860, 560));
        window.show().unwrap();
        let render = |ms, name: &str| {
            time.set(time.get() + Duration::from_millis(ms));
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(860, 560);
            for _ in 0..3 {
                slint::platform::update_timers_and_animations();
                adapter.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(pixels.make_mut_slice(), 860);
                });
            }
            if !name.is_empty() {
                if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
                    std::fs::create_dir_all(&directory).unwrap();
                    image::save_buffer(
                        std::path::PathBuf::from(directory).join(format!("jelly-{name}.png")),
                        pixels.as_bytes(),
                        860,
                        560,
                        image::ColorType::Rgb8,
                    )
                    .unwrap();
                }
            }
            pixels
        };
        let pointer = |x, y, pressed| {
            let position = slint::LogicalPosition::new(x, y);
            window.window().dispatch_event(if pressed {
                WindowEvent::PointerPressed {
                    position,
                    button: PointerEventButton::Left,
                }
            } else {
                WindowEvent::PointerReleased {
                    position,
                    button: PointerEventButton::Left,
                }
            });
        };
        let moved = |x, y| {
            window.window().dispatch_event(WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x, y),
            })
        };
        let idle = render(1000, "idle");
        assert!(!window.window().has_active_animations());
        assert_eq!(window.get_button_height(), 48.0);
        assert!(window.get_button_width() < 200.0);
        moved(43.0, 100.0);
        render(0, "");
        let left = render(180, "hover-left");
        moved(40.0 + window.get_button_width() - 3.0, 100.0);
        render(0, "");
        let right = render(180, "hover-right");
        assert!(idle.as_bytes() != left.as_bytes());
        assert!(left.as_bytes() != right.as_bytes());
        window.window().dispatch_event(WindowEvent::PointerExited);
        render(0, "");
        render(60, "hover-fading");
        let unhovered = render(180, "hover-ended");
        assert!(idle.as_bytes() == unhovered.as_bytes());
        assert!(!window.window().has_active_animations());
        pointer(80.0, 100.0, true);
        render(0, "");
        render(80, "press");
        assert_eq!(window.get_clicks(), 0);
        pointer(80.0, 100.0, false);
        assert_eq!(window.get_clicks(), 1);
        render(0, "");
        render(80, "wave");
        render(100, "wave-late");
        render(140, "wave-far");
        render(140, "wave-return");
        render(420, "");
        render(16, "button-settled");
        assert!(!window.window().has_active_animations());
        pointer(80.0, 100.0, true);
        render(0, "");
        render(40, "");
        pointer(80.0, 100.0, false);
        render(0, "");
        let single = render(80, "single-click");
        pointer(80.0, 100.0, true);
        render(0, "");
        render(40, "");
        pointer(80.0, 100.0, false);
        render(0, "");
        let double = render(80, "double-click");
        assert!(single.as_bytes() != double.as_bytes());
        assert_eq!(window.get_clicks(), 3);
        render(800, "");
        pointer(80.0, 100.0, true);
        render(0, "");
        moved(260.0, 160.0);
        render(80, "button-drag");
        pointer(260.0, 160.0, false);
        render(0, "");
        let button_recoil = render(140, "button-recoil");
        let glow_delta = |pixels: &slint::SharedPixelBuffer<slint::Rgb8Pixel>, x: usize| {
            let point = pixels.as_slice()[110 * 860 + x];
            let base = idle.as_slice()[110 * 860 + x];
            i32::from(point.r) + i32::from(point.g) + i32::from(point.b)
                - i32::from(base.r)
                - i32::from(base.g)
                - i32::from(base.b)
        };
        assert!(glow_delta(&button_recoil, 190) > glow_delta(&button_recoil, 55) + 10);
        render(1100, "");
        assert_eq!(window.get_clicks(), 3);
        assert!(!window.window().has_active_animations());
        pointer(434.0, 100.0, true);
        pointer(434.0, 100.0, false);
        assert!(window.get_checked());
        assert_eq!(window.get_check_events(), 1);
        moved(180.0, 280.0);
        render(0, "");
        render(180, "input-hover-center");
        moved(350.0, 280.0);
        render(0, "");
        render(180, "input-hover-right");
        pointer(80.0, 280.0, true);
        render(0, "");
        render(80, "input-press");
        pointer(80.0, 280.0, false);
        assert!(window.get_input_focused());
        window.invoke_select_input();
        window.window().dispatch_event(WindowEvent::KeyPressed {
            text: "Hello 🌍".into(),
        });
        assert_eq!(window.get_value(), "Hello 🌍");
        assert_eq!(window.get_edits(), 1);
        let input_wave = render(80, "input-click-wave");
        let input_wave_late = render(140, "input-click-wave-late");
        assert!(input_wave.as_bytes() != input_wave_late.as_bytes());
        render(700, "input");
        pointer(80.0, 280.0, true);
        render(0, "");
        moved(410.0, 345.0);
        render(80, "input-drag");
        pointer(410.0, 345.0, false);
        render(0, "");
        render(140, "input-recoil");
        render(1100, "");
        assert_eq!(window.get_value(), "Hello 🌍");
        assert!(!window.window().has_active_animations());
        pointer(550.0, 280.0, true);
        render(0, "");
        moved(840.0, 345.0);
        render(80, "rounded-input-drag");
        pointer(840.0, 345.0, false);
        render(0, "");
        render(140, "rounded-input-recoil");
        window.window().dispatch_event(WindowEvent::PointerExited);
        render(1100, "");
        assert!(!window.window().has_active_animations());
        moved(650.0, 85.0);
        render(0, "");
        let switch_left = render(180, "switch-hover-left");
        moved(705.0, 109.0);
        render(0, "");
        let switch_right = render(180, "switch-hover-right");
        assert!(switch_left.as_bytes() != switch_right.as_bytes());
        moved(800.0, 220.0);
        render(0, "");
        render(60, "switch-hover-fading");
        render(180, "switch-hover-ended");
        assert!(!window.window().has_active_animations());
        pointer(662.0, 100.0, true);
        render(40, "switch-tap-down");
        pointer(662.0, 100.0, false);
        render(0, "");
        render(110, "switch-hop");
        assert!(window.get_switch_checked());
        render(240, "");
        pointer(694.0, 100.0, true);
        pointer(694.0, 100.0, false);
        render(0, "");
        render(400, "");
        assert!(!window.get_switch_checked());
        pointer(662.0, 100.0, true);
        render(0, "");
        render(120, "");
        render(220, "switch-held");
        moved(750.0, 158.0);
        render(16, "switch-pulled");
        assert!(window.get_switch_dragging());
        assert!(!window.get_switch_checked());
        pointer(750.0, 158.0, false);
        assert!(!window.get_switch_dragging());
        assert!(window.get_switch_checked());
        assert_eq!(window.get_switch_events(), 3);
        render(130, "switch-rebound");
        render(600, "switch-settled");
        pointer(172.0, 394.0, true);
        render(120, "tabs-held");
        moved(435.0, 442.0);
        render(16, "tabs-pulled");
        assert!(window.get_tab_dragging());
        pointer(435.0, 442.0, false);
        assert!(!window.get_tab_dragging());
        assert_eq!(window.get_tab_index(), 1);
        assert_eq!(window.get_tab_events(), 1);
        render(130, "tabs-rebound");
        window.window().dispatch_event(WindowEvent::PointerExited);
        render(1000, "settled");
        assert!(!window.window().has_active_animations());
        window.set_effects_animated(false);
        pointer(80.0, 100.0, true);
        render(0, "");
        pointer(80.0, 100.0, false);
        render(0, "");
        assert!(!window.window().has_active_animations());
        window.set_controls_enabled(false);
        let clicks = window.get_clicks();
        pointer(80.0, 100.0, true);
        pointer(80.0, 100.0, false);
        assert_eq!(window.get_clicks(), clicks);
        window.hide().unwrap();
    }

    #[test]
    fn super_preparation_is_bounded_and_nested_rows_are_unloaded() {
        use slint::{
            ComponentHandle,
            platform::{
                WindowAdapter,
                software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
            },
        };
        use std::{cell::Cell, rc::Rc, time::Duration};
        struct Platform(Rc<MinimalSoftwareWindow>, Rc<Cell<Duration>>);
        impl slint::platform::Platform for Platform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.1.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(Platform(adapter.clone(), time.clone()))).unwrap();
        adapter.set_size(slint::PhysicalSize::new(640, 360));
        let render = |milliseconds| {
            time.set(time.get() + Duration::from_millis(milliseconds));
            slint::platform::update_timers_and_animations();
            adapter.window().request_redraw();
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(640, 360);
            adapter.draw_if_needed(|renderer| {
                renderer.render(pixels.make_mut_slice(), 640);
            });
        };
        let preparation = event_probe::PreparationProbe::new().unwrap();
        preparation.show().unwrap();
        for _ in 0..3 {
            render(1);
        }
        assert_eq!(preparation.get_visible_created(), 1);
        assert!((1..=2).contains(&preparation.get_prepared()));
        let before = preparation.get_prepared();
        preparation.set_offset(20000.0);
        for _ in 0..12 {
            render(20);
        }
        assert_eq!(preparation.get_prepared(), before);
        preparation.hide().unwrap();
        drop(preparation);
        let window = event_probe::GranularProbe::new().unwrap();
        window.show().unwrap();
        let count = || {
            use i_slint_core::{accessibility::AccessibleStringProperty, item_tree::ItemRc};
            let inner = i_slint_core::window::WindowInner::from_pub(window.window());
            let mut views = 0;
            ItemRc::new_root(inner.try_component().unwrap()).visit_descendants::<()>(|item| {
                if item
                    .accessible_string_property(AccessibleStringProperty::Id)
                    .as_deref()
                    == Some("granular-view")
                {
                    views += 1;
                }
                std::ops::ControlFlow::Continue(())
            });
            views
        };
        for _ in 0..12 {
            render(20);
        }
        assert_eq!(count(), 20);
        window
            .global::<swag_ui::SwagConfig>()
            .set_performance_mode(swag_ui::PerformanceMode::SuperPerformance);
        for _ in 0..20 {
            render(20);
        }
        assert!((4..12).contains(&count()));
        window.set_scroll_y(-800.0);
        for _ in 0..20 {
            render(20);
        }
        assert!((4..12).contains(&count()));
        assert!(!window.window().has_active_animations());
        window.hide().unwrap();
    }

    #[test]
    fn background_sender_coalesces_workers_and_preserves_queue_limits() {
        use slint::{
            ComponentHandle,
            platform::{
                EventLoopProxy, WindowAdapter,
                software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
            },
        };
        use std::{
            cell::Cell,
            rc::Rc,
            sync::{
                Arc, Mutex,
                atomic::{AtomicUsize, Ordering},
            },
            time::Duration,
        };
        type Work = Arc<Mutex<Vec<Box<dyn FnOnce() + Send>>>>;
        struct Proxy(Work, Arc<AtomicUsize>);
        impl EventLoopProxy for Proxy {
            fn quit_event_loop(&self) -> Result<(), slint::EventLoopError> {
                Ok(())
            }
            fn invoke_from_event_loop(
                &self,
                event: Box<dyn FnOnce() + Send>,
            ) -> Result<(), slint::EventLoopError> {
                self.1.fetch_add(1, Ordering::Relaxed);
                self.0.lock().unwrap().push(event);
                Ok(())
            }
        }
        struct Platform(
            Rc<MinimalSoftwareWindow>,
            Rc<Cell<Duration>>,
            Work,
            Arc<AtomicUsize>,
        );
        impl slint::platform::Platform for Platform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.1.get()
            }
            fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
                Some(Box::new(Proxy(self.2.clone(), self.3.clone())))
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        let work: Work = Default::default();
        let wakes = Arc::new(AtomicUsize::new(0));
        slint::platform::set_platform(Box::new(Platform(
            adapter.clone(),
            time.clone(),
            work.clone(),
            wakes.clone(),
        )))
        .unwrap();
        adapter.set_size(slint::PhysicalSize::new(640, 480));
        let window = event_probe::StateProbe::new().unwrap();
        window.set_mounted(false);
        window.show().unwrap();
        let render = || {
            for event in std::mem::take(&mut *work.lock().unwrap()) {
                event();
            }
            time.set(time.get() + Duration::from_millis(20));
            slint::platform::update_timers_and_animations();
            adapter.window().request_redraw();
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(640, 480);
            adapter.draw_if_needed(|renderer| {
                renderer.render(pixels.make_mut_slice(), 640);
            });
        };
        let sender = swag_ui::state_sender(&window);
        let worker = sender.clone();
        std::thread::spawn(move || {
            for index in 0..1000 {
                worker
                    .send(swag_ui::SwagStateUpdate {
                        key: "draft".into(),
                        value: format!("Update {index}"),
                        ..Default::default()
                    })
                    .unwrap();
            }
        })
        .join()
        .unwrap();
        assert_eq!(wakes.load(Ordering::Relaxed), 1);
        for _ in 0..4 {
            render();
        }
        assert_eq!(window.get_creations(), 1);
        assert_eq!(
            window
                .global::<swag_ui::SwagState>()
                .invoke_get("draft".into())
                .value,
            "Update 999"
        );
        window.set_mounted(true);
        for _ in 0..4 {
            render();
        }
        assert_eq!(window.get_displayed_text(), "Update 999");
        assert!(matches!(
            sender.send(swag_ui::SwagStateUpdate {
                key: "large".into(),
                value: "x".repeat(4 * 1024 * 1024),
                ..Default::default()
            }),
            Err(swag_ui::SwagStateSendError::QueueFull)
        ));
        for index in 0..4096 {
            sender
                .send(swag_ui::SwagStateUpdate {
                    key: format!("key.{index}"),
                    ..Default::default()
                })
                .unwrap();
        }
        assert!(matches!(
            sender.send(swag_ui::SwagStateUpdate {
                key: "extra".into(),
                ..Default::default()
            }),
            Err(swag_ui::SwagStateSendError::QueueFull)
        ));
        sender
            .send(swag_ui::SwagStateUpdate {
                key: "key.0".into(),
                value: "latest".into(),
                ..Default::default()
            })
            .unwrap();
        for _ in 0..4 {
            render();
        }
        assert_eq!(
            window
                .global::<swag_ui::SwagState>()
                .invoke_get("key.0".into())
                .value,
            "latest"
        );
        sender
            .send(swag_ui::SwagStateUpdate {
                key: "closed".into(),
                ..Default::default()
            })
            .unwrap();
        window.hide().unwrap();
        drop(window);
        render();
        assert!(matches!(
            sender.send(Default::default()),
            Err(swag_ui::SwagStateSendError::EmptyKey)
        ));
        assert!(matches!(
            sender.send(swag_ui::SwagStateUpdate {
                key: "closed".into(),
                ..Default::default()
            }),
            Err(swag_ui::SwagStateSendError::Closed)
        ));
    }

    #[test]
    fn state_survives_unloading_and_updates_without_recreating_views() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{WindowAdapter, WindowEvent};
        use slint::{ComponentHandle, Model};
        use std::{cell::Cell, rc::Rc, time::Duration};
        struct TestPlatform(Rc<MinimalSoftwareWindow>, Rc<Cell<Duration>>);
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.1.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone(), time.clone())))
            .unwrap();
        let window = event_probe::StateProbe::new().unwrap();
        adapter.set_size(slint::PhysicalSize::new(640, 480));
        adapter
            .window()
            .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: 1.0 });
        window.show().unwrap();
        let render = || {
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(640, 480);
            for _ in 0..8 {
                time.set(time.get() + Duration::from_millis(100));
                slint::platform::update_timers_and_animations();
                adapter.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(pixels.make_mut_slice(), 640);
                });
            }
        };
        render();
        let state = window.global::<swag_ui::SwagState>();
        assert_eq!(window.get_displayed_text(), "Initial");
        let position = slint::LogicalPosition::new(60.0, 40.0);
        adapter
            .window()
            .dispatch_event(WindowEvent::PointerPressed {
                position,
                button: slint::platform::PointerEventButton::Left,
            });
        adapter
            .window()
            .dispatch_event(WindowEvent::PointerReleased {
                position,
                button: slint::platform::PointerEventButton::Left,
            });
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: "!".into() });
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: "!".into() });
        render();
        assert!(window.get_displayed_text().contains('!'));
        assert_eq!(
            state.invoke_get("draft".into()).value,
            window.get_displayed_text()
        );
        let user_edits = window.get_edits();
        window.set_mounted(false);
        render();
        let creations = window.get_creations();
        for index in 0..1000 {
            state.invoke_set(
                "draft".into(),
                swag_ui::SwagFormValue {
                    value: format!("Update {index}").into(),
                    ..Default::default()
                },
            );
        }
        state.invoke_set(
            "toggle".into(),
            swag_ui::SwagFormValue {
                checked: true,
                ..Default::default()
            },
        );
        state.invoke_set(
            "tabs".into(),
            swag_ui::SwagFormValue {
                number: 2.0,
                ..Default::default()
            },
        );
        state.invoke_set(
            "select".into(),
            swag_ui::SwagFormValue {
                values: [slint::SharedString::from("Slint")].into(),
                ..Default::default()
            },
        );
        state.invoke_set(
            "multi".into(),
            swag_ui::SwagFormValue {
                values: [slint::SharedString::from("Rust"), "Slint".into()].into(),
                ..Default::default()
            },
        );
        state.invoke_set(
            "mask".into(),
            swag_ui::SwagFormValue {
                value: "123456789".into(),
                ..Default::default()
            },
        );
        state.invoke_set(
            "code".into(),
            swag_ui::SwagFormValue {
                values: [slint::SharedString::from("1"), "2".into(), "3".into()].into(),
                ..Default::default()
            },
        );
        state.invoke_set(
            "number".into(),
            swag_ui::SwagFormValue {
                number: 42.0,
                ..Default::default()
            },
        );
        state.invoke_set(
            "slider".into(),
            swag_ui::SwagFormValue {
                number: 75.0,
                ..Default::default()
            },
        );
        state.invoke_set(
            "date".into(),
            swag_ui::SwagFormValue {
                values: [slint::SharedString::from("2027"), "2".into(), "18".into()].into(),
                ..Default::default()
            },
        );
        state.invoke_set(
            "time".into(),
            swag_ui::SwagFormValue {
                number: 995.0,
                ..Default::default()
            },
        );
        render();
        assert_eq!(window.get_creations(), creations);
        window.set_mounted(true);
        render();
        assert_eq!(window.get_creations(), creations + 1);
        assert_eq!(window.get_displayed_text(), "Update 999");
        assert!(window.get_displayed_toggle());
        assert_eq!(window.get_displayed_tab(), 2);
        assert_eq!(window.get_displayed_select(), 1);
        assert_eq!(window.get_displayed_multi(), 2);
        assert_eq!(window.get_displayed_mask(), "123456789");
        assert_eq!(window.get_displayed_code(), "123");
        assert_eq!(window.get_displayed_number(), 42.0);
        assert_eq!(window.get_displayed_slider(), 75.0);
        assert_eq!(window.get_displayed_year(), 2027);
        assert_eq!(window.get_displayed_minute(), 35);
        assert_eq!(window.get_edits(), user_edits);
        let list_tracker = Box::pin(i_slint_core::properties::PropertyTracker::<false>::default());
        let mut selected = list_tracker
            .as_ref()
            .evaluate(|| state.invoke_get("multi".into()));
        selected.values = [slint::SharedString::from("Rust"), "Slint".into()].into();
        state.invoke_set("multi".into(), selected);
        assert!(!list_tracker.is_dirty());
        let external = Rc::new(slint::VecModel::from(vec![slint::SharedString::from(
            "Rust",
        )]));
        state.invoke_set(
            "snapshot".into(),
            swag_ui::SwagFormValue {
                values: external.clone().into(),
                ..Default::default()
            },
        );
        external.push("Slint".into());
        assert_eq!(state.invoke_get("snapshot".into()).values.row_count(), 1);
        let idle_tracker = Box::pin(i_slint_core::properties::PropertyTracker::<false>::default());
        idle_tracker
            .as_ref()
            .evaluate(|| state.invoke_get("code".into()));
        render();
        assert!(!idle_tracker.is_dirty());
        let tracker = Box::pin(i_slint_core::properties::PropertyTracker::<false>::default());
        tracker
            .as_ref()
            .evaluate(|| state.invoke_get("draft".into()));
        state.invoke_set("unrelated".into(), Default::default());
        assert!(!tracker.is_dirty());
        state.invoke_set(
            "draft".into(),
            swag_ui::SwagFormValue {
                value: "Live".into(),
                ..Default::default()
            },
        );
        assert!(tracker.is_dirty());
        render();
        assert_eq!(window.get_displayed_text(), "Live");
        state.invoke_update(
            [
                swag_ui::SwagFormValue {
                    name: "draft".into(),
                    value: "Batch".into(),
                    ..Default::default()
                },
                swag_ui::SwagFormValue {
                    name: "unrelated".into(),
                    value: "Other".into(),
                    ..Default::default()
                },
            ]
            .into(),
        );
        render();
        assert_eq!(window.get_displayed_text(), "Batch");
        window.set_draft_key("other-draft".into());
        render();
        assert_eq!(window.get_displayed_text(), "Initial");
        state.invoke_set(
            "other-draft".into(),
            swag_ui::SwagFormValue {
                value: "Other draft".into(),
                ..Default::default()
            },
        );
        render();
        assert_eq!(window.get_displayed_text(), "Other draft");
        window.set_draft_key("draft".into());
        render();
        assert_eq!(window.get_displayed_text(), "Batch");
        window.set_mounted(false);
        render();
        state.invoke_remove("unrelated".into());
        assert!(!state.invoke_contains("unrelated".into()));
        state.invoke_clear();
        assert!(!state.invoke_contains("draft".into()));
        window.set_mounted(true);
        render();
        assert_eq!(window.get_displayed_text(), "Initial");
        window.hide().unwrap();
    }

    #[test]
    fn super_performance_keeps_lazy_loading_when_the_lazy_flag_is_off() {
        use slint::ComponentHandle;
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{WindowAdapter, WindowEvent};
        use std::{cell::Cell, rc::Rc, time::Duration};

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            time: Rc<Cell<Duration>>,
        }
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.adapter.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.time.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            time: time.clone(),
        }))
        .unwrap();
        let window = event_probe::RenderingProbe::new().unwrap();
        let config = window.global::<swag_ui::SwagConfig>();
        window.set_clip_height(60.0);
        config.set_lazy_rendering(false);
        adapter.set_size(slint::PhysicalSize::new(640, 480));
        adapter
            .window()
            .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: 1.0 });
        window.show().unwrap();
        let render = || {
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(640, 480);
            for _ in 0..8 {
                time.set(time.get() + Duration::from_millis(20));
                slint::platform::update_timers_and_animations();
                adapter.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(pixels.make_mut_slice(), 640);
                });
            }
        };
        render();
        assert!(window.get_active());
        assert!(window.get_measured_active());
        config.set_performance_mode(swag_ui::PerformanceMode::SuperPerformance);
        render();
        assert!(!window.get_active());
        assert!(!window.get_measured_active());
        assert!(!config.get_lazy_rendering());
        window.set_scroll_y(-80.0);
        render();
        assert!(window.get_active());
        let creations = window.get_creations();
        for offset in [-78.0, -82.0, 0.0, -80.0, 0.0] {
            window.set_scroll_y(offset);
            render();
            assert!(window.get_active());
        }
        assert_eq!(window.get_creations(), creations);
        window.set_scroll_y(-600.0);
        render();
        assert!(window.get_measured_active());
        window.set_scroll_y(0.0);
        render();
        assert!(!window.get_measured_active());
        config.set_performance_mode(swag_ui::PerformanceMode::Balanced);
        render();
        assert!(window.get_active());
        assert!(window.get_measured_active());
        window.hide().unwrap();
    }

    #[test]
    fn lazy_rendering_unloads_content_preserves_space_and_sizes_flexible_buttons() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{PointerEventButton, WindowAdapter, WindowEvent};
        use slint::{ComponentHandle, Model};
        use std::{cell::Cell, rc::Rc, time::Duration};

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            time: Rc<Cell<Duration>>,
        }
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.adapter.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.time.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            time: time.clone(),
        }))
        .unwrap();
        let window = event_probe::RenderingProbe::new().unwrap();
        let messages = Rc::new(slint::VecModel::from(
            (0..1000)
                .map(|index| slint::SharedString::from(format!("Message {index}")))
                .collect::<Vec<_>>(),
        ));
        window.set_messages(messages.clone().into());
        let config = window.global::<swag_ui::SwagConfig>();
        config.set_render_margin(40.0);
        config.set_render_retain_margin(0.0);
        adapter.set_size(slint::PhysicalSize::new(640, 480));
        window.show().unwrap();
        let render = || {
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(640, 480);
            for _ in 0..8 {
                time.set(time.get() + Duration::from_millis(20));
                slint::platform::update_timers_and_animations();
                adapter.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(pixels.make_mut_slice(), 640);
                });
            }
            pixels
        };
        render();
        let first_views = window.get_message_views();
        assert!(first_views > 0 && first_views < 100);
        window.set_history_y(-20000.0);
        render();
        assert!(window.get_message_views() > first_views);
        assert!(window.get_message_views() < 100);
        messages.push("Newest message".into());
        window.set_history_y(0.0);
        render();
        assert_eq!(window.get_messages().row_count(), 1001);
        assert_eq!(messages.row_data(0).unwrap(), "Message 0");
        assert!(std::ptr::eq(
            window
                .get_messages()
                .as_any()
                .downcast_ref::<slint::VecModel<slint::SharedString>>()
                .unwrap(),
            messages.as_ref(),
        ));
        assert!(!window.get_active());
        assert_eq!(window.get_creations(), 0);
        assert_eq!(window.get_lazy_height(), 140.0);
        assert!(!window.get_measured_active());
        assert_eq!(window.get_measurements(), 1);
        assert_eq!(window.get_measured_height(), 80.0);
        window.set_section_width(300.0);
        render();
        assert!(!window.get_measured_active());
        assert_eq!(window.get_measured_height(), 80.0);
        assert_eq!(window.get_measurements(), 1);
        window.set_section_width(240.0);
        render();
        assert!(!window.get_measured_active());
        assert_eq!(window.get_measured_height(), 80.0);
        assert!(!window.window().has_active_animations());
        assert_eq!(window.get_flexible_height(), window.get_regular_height());
        assert_eq!(window.get_flexible_height(), 48.0);
        assert_eq!(window.get_ghost_height(), 48.0);
        assert_eq!(window.get_small_height(), 36.0);
        assert!((window.get_flexible_width() - window.get_label_width() - 44.0).abs() < 1.0);
        let short_width = window.get_flexible_width();
        window.set_button_icon(true);
        render();
        assert!((window.get_flexible_width() - short_width - 28.0).abs() < 1.0);
        window.set_button_padding(30.0);
        render();
        assert!((window.get_flexible_width() - short_width - 44.0).abs() < 1.0);
        window.set_button_text("Save all changes".into());
        render();
        assert!(window.get_flexible_width() > short_width + 80.0);
        window.set_button_icon(false);
        window.set_button_text("OK".into());
        window.set_button_padding(22.0);
        window.set_button_stretch(true);
        render();
        assert!(
            window.get_flexible_width() > short_width + 40.0,
            "Stretched width: {}, content width: {short_width}",
            window.get_flexible_width(),
        );
        window.set_button_stretch(false);
        render();
        let click = || {
            let position = slint::LogicalPosition::new(45.0, 300.0);
            window.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            window
                .window()
                .dispatch_event(WindowEvent::PointerReleased {
                    position,
                    button: PointerEventButton::Left,
                });
        };
        click();
        assert_eq!(window.get_clicks(), 1);
        window.set_button_loading(true);
        render();
        assert!((window.get_flexible_width() - short_width).abs() < 1.0);
        click();
        assert_eq!(window.get_clicks(), 1);
        window.set_button_loading(false);
        window.set_scroll_y(-140.0);
        render();
        assert!(window.get_active());
        assert_eq!(window.get_creations(), 1);
        window.set_scroll_y(0.0);
        render();
        assert!(!window.get_active());
        assert_eq!(window.get_lazy_height(), 140.0);
        assert!(!window.window().has_active_animations());
        window.set_value("Changed".into());
        window.set_scroll_y(-220.0);
        render();
        let position = slint::LogicalPosition::new(90.0, 120.0);
        window.window().dispatch_event(WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        window
            .window()
            .dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: "!".into() });
        assert!(window.get_value().contains('!'));
        let edited = window.get_value();
        window.set_scroll_y(0.0);
        render();
        assert!(!window.get_active());
        window.set_scroll_y(-220.0);
        let pixels = render();
        assert!(window.get_active());
        assert_eq!(window.get_creations(), 3);
        assert_eq!(window.get_value(), edited);
        if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
            std::fs::create_dir_all(&directory).unwrap();
            image::save_buffer(
                std::path::PathBuf::from(directory).join("lazy-flexible.png"),
                pixels.as_bytes(),
                640,
                480,
                image::ColorType::Rgb8,
            )
            .unwrap();
        }
        window.set_scroll_y(-80.0);
        window.set_clip_height(300.0);
        render();
        assert!(window.get_active());
        window.set_clip_height(140.0);
        render();
        assert!(!window.get_active());
        config.set_lazy_rendering(false);
        render();
        assert!(window.get_active());
        assert!(window.get_measured_active());
        config.set_lazy_rendering(true);
        render();
        assert!(!window.get_active());
        assert!(!window.get_measured_active());
        window.set_keep_alive(true);
        window.set_scroll_y(-220.0);
        render();
        let creations = window.get_creations();
        window.set_scroll_y(0.0);
        render();
        assert!(window.get_active());
        assert_eq!(window.get_creations(), creations);
        window.set_keep_alive(false);
        config.set_render_retain_margin(100.0);
        window.set_scroll_y(0.0);
        render();
        let measured_before = window.get_measurements();
        for width in 240..300 {
            window.set_section_width(width as f32);
            render();
        }
        assert_eq!(window.get_measurements(), measured_before);
        assert!(!window.get_measured_active());
        window.set_scroll_y(-600.0);
        render();
        assert!(window.get_measured_active());
        assert!((window.get_measured_height() - 299.0 / 3.0).abs() < 0.1);
        window.set_scroll_y(0.0);
        render();
        let before_boundary = window.get_creations();
        for _ in 0..20 {
            window.set_scroll_y(-122.0);
            render();
            window.set_scroll_y(-118.0);
            render();
        }
        assert!(window.get_active());
        assert_eq!(window.get_creations(), before_boundary + 1);
        window.set_scroll_y(0.0);
        render();
        assert!(!window.get_active());
        assert!(!window.window().has_active_animations());
        window.hide().unwrap();
        drop(config);
        drop(window);

        let window = super::AppWindow::new().unwrap();
        adapter.set_size(slint::PhysicalSize::new(1280, 900));
        window.show().unwrap();
        let config = window.global::<swag_ui::SwagConfig>();
        let render = || {
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(1280, 900);
            for _ in 0..8 {
                time.set(time.get() + Duration::from_millis(100));
                slint::platform::update_timers_and_animations();
                adapter.window().request_redraw();
                adapter.draw_if_needed(|renderer| {
                    renderer.render(pixels.make_mut_slice(), 1280);
                });
            }
            pixels
        };
        render();
        assert!(!window.window().has_active_animations());
        config.set_lazy_rendering(false);
        render();
        config.set_lazy_rendering(true);
        let pixels = render();
        assert!(!window.window().has_active_animations());
        if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
            image::save_buffer(
                std::path::PathBuf::from(directory).join("gallery-lazy.png"),
                pixels.as_bytes(),
                1280,
                900,
                image::ColorType::Rgb8,
            )
            .unwrap();
        }
        window
            .window()
            .dispatch_event(WindowEvent::PointerScrolled {
                position: slint::LogicalPosition::new(300.0, 500.0),
                delta_x: 0.0,
                delta_y: -650.0,
            });
        for light in [false, true] {
            window.global::<swag_ui::SwagTheme>().set_light(light);
            let pixels = render();
            if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
                image::save_buffer(
                    std::path::PathBuf::from(directory).join(if light {
                        "gallery-flexible-light.png"
                    } else {
                        "gallery-flexible-dark.png"
                    }),
                    pixels.as_bytes(),
                    1280,
                    900,
                    image::ColorType::Rgb8,
                )
                .unwrap();
            }
        }
        window.hide().unwrap();
    }

    #[test]
    fn optional_events_observe_controls_scroll_and_independent_motion() {
        use slint::ComponentHandle;
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{PointerEventButton, WindowAdapter, WindowEvent};
        use std::{cell::Cell, rc::Rc, time::Duration};

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            time: Rc<Cell<Duration>>,
        }
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.adapter.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.time.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            time: time.clone(),
        }))
        .unwrap();
        let window = event_probe::EventProbe::new().unwrap();
        adapter.set_size(slint::PhysicalSize::new(640, 480));
        window.show().unwrap();
        let render = || {
            for _ in 0..3 {
                slint::platform::update_timers_and_animations();
            }
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(640, 480);
            adapter.window().request_redraw();
            adapter.draw_if_needed(|renderer| {
                renderer.render(pixels.make_mut_slice(), 640);
            });
            pixels
        };
        let advance = |ms| {
            time.set(time.get() + Duration::from_millis(ms));
            render();
        };
        let capture = |name: &str| {
            let pixels = render();
            if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
                std::fs::create_dir_all(&directory).unwrap();
                image::save_buffer(
                    std::path::PathBuf::from(directory).join(name),
                    pixels.as_bytes(),
                    640,
                    480,
                    image::ColorType::Rgb8,
                )
                .unwrap();
            }
            pixels
        };
        let moved = |x, y| {
            adapter.window().dispatch_event(WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x, y),
            })
        };
        let down = |x, y| {
            adapter
                .window()
                .dispatch_event(WindowEvent::PointerPressed {
                    position: slint::LogicalPosition::new(x, y),
                    button: PointerEventButton::Left,
                })
        };
        let up = |x, y| {
            adapter
                .window()
                .dispatch_event(WindowEvent::PointerReleased {
                    position: slint::LogicalPosition::new(x, y),
                    button: PointerEventButton::Left,
                })
        };
        render();
        moved(100.0, 120.0);
        render();
        assert!(window.get_hovering());
        assert_eq!(window.get_moves(), 1);
        assert_eq!(window.get_move_alias(), 1);
        for _ in 0..3 {
            down(100.0, 120.0);
            up(100.0, 120.0);
        }
        render();
        assert_eq!(window.get_actions(), 3);
        assert_eq!(window.get_clicks(), 3);
        assert_eq!(window.get_doubles(), 1);
        assert_eq!(window.get_triples(), 1);
        assert_eq!(window.get_triple_alias(), 1);
        window.set_overlaid(true);
        render();
        moved(100.0, 120.0);
        down(100.0, 120.0);
        up(100.0, 120.0);
        assert!(!window.get_hovering());
        assert_eq!(window.get_clicks(), 3);
        assert_eq!(window.get_actions(), 3);
        window.set_overlaid(false);
        render();
        down(40.0, 120.0);
        moved(200.0, 120.0);
        assert!(window.get_pressed());
        assert_eq!(window.get_last_pointer().start_x, 20.0);
        assert_eq!(window.get_last_pointer().delta_x, 160.0);
        assert!((window.get_last_pointer().progress_x - 180.0 / 280.0).abs() < 0.001);
        moved(310.0, 180.0);
        up(310.0, 180.0);
        assert!(!window.get_pressed());
        assert_eq!(window.get_last_pointer().x, 290.0);
        assert_eq!(window.get_ends(), 4);
        assert_eq!(window.get_clicks(), 3);
        down(40.0, 120.0);
        adapter
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(false));
        assert_eq!(window.get_cancels(), 1);
        assert!(!window.get_pressed());
        adapter
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        up(40.0, 120.0);
        down(60.0, 44.0);
        up(60.0, 44.0);
        render();
        assert!(window.get_focused());
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: "Я".into() });
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: "Я".into() });
        render();
        assert!(window.get_changes() > 0);
        assert_eq!(window.get_last_key(), "Я");
        assert!(window.get_last_change().contains('Я'));
        window.invoke_set_text("Привет 🌍".into());
        render();
        assert_eq!(window.get_last_change(), "Привет 🌍");
        window.invoke_select(17, 2);
        render();
        let selection = window.get_last_selection();
        assert_eq!(selection.text, "ривет 🌍");
        assert_eq!((selection.start, selection.end), (2, 17));
        assert_eq!((selection.start_character, selection.end_character), (1, 8));
        assert!(selection.reversed);
        assert!(selection.width > 200.0);
        assert!(selection.cursor_height > 0.0);
        assert_eq!(selection.source, "title");
        down(410.0, 244.0);
        up(410.0, 244.0);
        let keys = window.get_keys();
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: "z".into() });
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: "z".into() });
        assert_eq!(window.get_keys(), keys);
        window.set_global_keys(true);
        render();
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: "q".into() });
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: "q".into() });
        assert_eq!(window.get_keys(), keys + 1);
        window.set_global_keys(false);
        render();
        window.invoke_submit();
        advance(100);
        window.invoke_submit();
        advance(199);
        assert_eq!(window.get_debounces(), 0);
        advance(1);
        assert_eq!(window.get_debounces(), 1);
        window.invoke_submit();
        window.invoke_cancel_debounce();
        advance(250);
        assert_eq!(window.get_debounces(), 1);
        assert!(!window.get_on_screen());
        assert!(!window.get_on_lazy_screen());
        window.set_scroll_y(-70.0);
        render();
        assert!(!window.get_on_screen());
        assert!(window.get_on_lazy_screen());
        window.set_scroll_y(-130.0);
        render();
        assert!(window.get_on_screen());
        window.set_scroll_y(0.0);
        render();
        assert!(!window.get_on_screen());
        assert!(!window.get_on_lazy_screen());
        window.set_lazy_once(true);
        render();
        window.set_scroll_y(-70.0);
        render();
        let lazy_events = window.get_lazy_events();
        window.set_scroll_y(0.0);
        render();
        window.set_scroll_y(-70.0);
        render();
        assert_eq!(window.get_lazy_events(), lazy_events);
        moved(100.0, 244.0);
        render();
        assert!(window.get_motion_hovered());
        window.set_motion_active(true);
        render();
        advance(50);
        assert!(window.get_progress() > 0.1 && window.get_progress() < 0.9);
        advance(60);
        assert_eq!(window.get_progress(), 1.0);
        window.invoke_play();
        advance(1);
        advance(50);
        assert!(window.get_progress() > 0.1 && window.get_progress() < 0.9);
        window.invoke_stop();
        let stopped = window.get_progress();
        let finishes = window.get_finishes();
        advance(100);
        assert_eq!(window.get_progress(), stopped);
        assert_eq!(window.get_finishes(), finishes);
        window.invoke_reverse();
        advance(110);
        assert_eq!(window.get_progress(), 0.0);
        window.set_debounce_delay(0);
        window.set_auto_debounce(true);
        render();
        let debounces = window.get_debounces();
        down(100.0, 120.0);
        up(100.0, 120.0);
        assert_eq!(window.get_debounces(), debounces + 1);
        window.set_auto_debounce(false);
        window.set_observing(false);
        render();
        let (moves, changes, keys) = (window.get_moves(), window.get_changes(), window.get_keys());
        moved(80.0, 120.0);
        window.invoke_set_text("Disabled".into());
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: "x".into() });
        render();
        assert_eq!(
            (window.get_moves(), window.get_changes(), window.get_keys()),
            (moves, changes, keys)
        );
        moved(630.0, 450.0);
        render();
        let tooltip_pixels = |pixels: &slint::SharedPixelBuffer<slint::Rgb8Pixel>| {
            pixels
                .as_slice()
                .chunks(640)
                .skip(268)
                .take(80)
                .flat_map(|row| row[320..640].iter())
                .filter(|pixel| pixel.r > 70 || pixel.g > 70 || pixel.b > 70)
                .count()
        };
        let baseline = tooltip_pixels(&render());
        moved(410.0, 244.0);
        advance(499);
        assert_eq!(tooltip_pixels(&render()), baseline);
        moved(415.0, 244.0);
        advance(499);
        assert_eq!(tooltip_pixels(&render()), baseline);
        advance(2);
        let shown = capture("tooltip-delayed.png");
        assert!(
            tooltip_pixels(&shown) > baseline + 20,
            "Tooltip pixels: {}, baseline: {baseline}",
            tooltip_pixels(&shown)
        );
        moved(420.0, 244.0);
        render();
        assert_eq!(tooltip_pixels(&render()), baseline);
        moved(630.0, 450.0);
        render();
        window.set_tooltip_freeze(false);
        render();
        moved(410.0, 244.0);
        render();
        for x in [412.0, 414.0, 416.0, 418.0] {
            advance(100);
            moved(x, 244.0);
            render();
        }
        advance(101);
        assert!(tooltip_pixels(&render()) > baseline + 20);
        moved(422.0, 244.0);
        render();
        assert!(tooltip_pixels(&render()) > baseline + 20);
        moved(630.0, 450.0);
        render();
        assert_eq!(tooltip_pixels(&render()), baseline);
        window.set_tooltip_delay(0);
        render();
        moved(410.0, 244.0);
        let pixels = render();
        assert!(tooltip_pixels(&pixels) > baseline + 20);
        if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
            std::fs::create_dir_all(&directory).unwrap();
            image::save_buffer(
                std::path::PathBuf::from(directory).join("events-and-tooltip.png"),
                pixels.as_bytes(),
                640,
                480,
                image::ColorType::Rgb8,
            )
            .unwrap();
        }
        window.hide().unwrap();
    }

    #[test]
    fn inputs_paste_with_latin_and_cyrillic_shortcuts() {
        use slint::ComponentHandle;
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{Clipboard, Key, PointerEventButton, WindowAdapter, WindowEvent};
        use std::{cell::RefCell, rc::Rc};

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            clipboard: Rc<RefCell<String>>,
        }

        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(
                &self,
            ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
                Ok(self.adapter.clone())
            }

            fn clipboard_text(&self, clipboard: Clipboard) -> Option<String> {
                (clipboard == Clipboard::DefaultClipboard).then(|| self.clipboard.borrow().clone())
            }
        }

        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let clipboard = Rc::new(RefCell::new(String::new()));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            clipboard: clipboard.clone(),
        }))
        .unwrap();
        let window = widget_probe::WidgetProbe::new().unwrap();
        adapter.set_size(slint::PhysicalSize::new(1000, 900));
        window.show().unwrap();
        slint::platform::update_timers_and_animations();
        adapter
            .window()
            .dispatch_event(WindowEvent::PointerPressed {
                position: slint::LogicalPosition::new(100.0, 844.0),
                button: PointerEventButton::Left,
            });
        adapter
            .window()
            .dispatch_event(WindowEvent::PointerReleased {
                position: slint::LogicalPosition::new(100.0, 844.0),
                button: PointerEventButton::Left,
            });
        adapter.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Control.into(),
        });
        for (index, key) in ["v", "V", "м", "М"].into_iter().enumerate() {
            let expected = format!("https://example.com/source/{index}");
            *clipboard.borrow_mut() = expected.clone();
            for text in ["a", key] {
                adapter
                    .window()
                    .dispatch_event(WindowEvent::KeyPressed { text: text.into() });
                adapter
                    .window()
                    .dispatch_event(WindowEvent::KeyReleased { text: text.into() });
            }
            assert_eq!(window.get_rounded_text(), expected, "Ctrl+{key}");
        }
        adapter.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Control.into(),
        });
        window.hide().unwrap();
    }

    #[test]
    fn date_picker_highlights_today_and_blocks_past_dates() {
        use slint::ComponentHandle;
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{Key, PointerEventButton, WindowAdapter, WindowEvent};
        use std::rc::Rc;

        struct TestPlatform(Rc<MinimalSoftwareWindow>);
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone()))).unwrap();
        let window = widget_probe::WidgetProbe::new().unwrap();
        fn date(year: i32, month: i32, day: i32) -> swag_ui::SwagDate {
            swag_ui::SwagDate { year, month, day }
        }
        window
            .global::<swag_ui::WidgetLogic>()
            .on_today(|| date(2024, 2, 29));
        adapter.set_size(slint::PhysicalSize::new(1000, 900));
        window.show().unwrap();
        let render = |name: &str| {
            slint::platform::update_timers_and_animations();
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(1000, 900);
            adapter.window().request_redraw();
            adapter.draw_if_needed(|renderer| {
                renderer.render(pixels.make_mut_slice(), 1000);
            });
            if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
                std::fs::create_dir_all(&directory).unwrap();
                image::save_buffer(
                    std::path::PathBuf::from(directory).join(format!("{name}.png")),
                    pixels.as_bytes(),
                    1000,
                    900,
                    image::ColorType::Rgb8,
                )
                .unwrap();
            }
            pixels
        };
        let key = |key: Key| {
            let text: slint::SharedString = key.into();
            adapter
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            adapter
                .window()
                .dispatch_event(WindowEvent::KeyReleased { text });
        };
        render("date-default");
        window.invoke_show_date();
        let plain = render("date-no-outline");
        window.set_date_highlight_today(true);
        let outlined = render("date-today-outline");
        let changed_pixels = (385..420)
            .flat_map(|y| (355..394).map(move |x| y * 1000 + x))
            .filter(|&index| plain.as_slice()[index] != outlined.as_slice()[index])
            .count();
        assert!(
            changed_pixels > 40,
            "Today's outline must be visible independently of selection"
        );
        key(Key::Escape);
        window.set_date_disable_past(true);
        render("date-clamped");
        assert_eq!(window.get_date_value(), date(2024, 2, 29));
        window.invoke_show_date();
        render("date-disabled-past");
        let position = slint::LogicalPosition::new(333.0, 402.0);
        adapter
            .window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        adapter
            .window()
            .dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
        adapter
            .window()
            .dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        assert!(window.get_date_open());
        assert_eq!(window.get_date_value(), date(2024, 2, 29));
        window.invoke_choose_date(date(2024, 2, 28));
        assert!(window.get_date_open());
        key(Key::LeftArrow);
        key(Key::Return);
        assert!(!window.get_date_open());
        assert_eq!(window.get_date_value(), date(2024, 2, 29));
        window.invoke_show_date();
        render("date-today-selected");
        key(Key::RightArrow);
        key(Key::Return);
        assert_eq!(window.get_date_value(), date(2024, 3, 1));
        window.set_date_minimum(date(2024, 3, 5));
        render("date-minimum");
        assert_eq!(window.get_date_value(), date(2024, 3, 5));
        window.invoke_choose_date(date(2024, 3, 4));
        assert_eq!(window.get_date_value(), date(2024, 3, 5));
        window.set_date_maximum(date(2024, 3, 6));
        render("date-maximum");
        window.invoke_choose_date(date(2024, 3, 7));
        assert_eq!(window.get_date_value(), date(2024, 3, 5));
        window.invoke_choose_date(date(2024, 3, 6));
        assert_eq!(window.get_date_value(), date(2024, 3, 6));
        window.set_date_minimum(date(2024, 1, 1));
        window.set_date_disable_past(false);
        render("date-unrestricted");
        window.invoke_choose_date(date(2024, 2, 28));
        assert_eq!(window.get_date_value(), date(2024, 2, 28));
        window.set_date_disable_past(true);
        window.invoke_show_date();
        render("date-before-rollover");
        key(Key::Escape);
        window
            .global::<swag_ui::WidgetLogic>()
            .on_today(|| date(2024, 3, 1));
        window.invoke_show_date();
        render("date-after-rollover");
        assert_eq!(window.get_date_value(), date(2024, 3, 1));
        window.invoke_choose_date(date(2024, 2, 29));
        assert!(window.get_date_open());
        key(Key::Escape);
        window.hide().unwrap();
    }

    #[test]
    fn widgets_handle_pointer_keyboard_popups_and_themes() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{Key, PointerEventButton, WindowAdapter, WindowEvent};
        use slint::{ComponentHandle, Model};
        use std::{cell::Cell, rc::Rc, time::Duration};

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            time: Rc<Cell<Duration>>,
        }
        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.adapter.clone())
            }
            fn duration_since_start(&self) -> Duration {
                self.time.get()
            }
        }
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let time = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            time: time.clone(),
        }))
        .unwrap();
        let window = widget_probe::WidgetProbe::new().unwrap();
        adapter.set_size(slint::PhysicalSize::new(1000, 900));
        window.show().unwrap();
        let capture = |name: &str| {
            for _ in 0..2 {
                slint::platform::update_timers_and_animations();
            }
            let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(1000, 900);
            adapter.window().request_redraw();
            adapter.draw_if_needed(|renderer| {
                renderer.render(pixels.make_mut_slice(), 1000);
            });
            if !name.is_empty() {
                if let Some(directory) = std::env::var_os("SWAG_UI_SNAPSHOT_DIR") {
                    std::fs::create_dir_all(&directory).unwrap();
                    image::save_buffer(
                        std::path::PathBuf::from(directory).join(format!("{name}.png")),
                        pixels.as_bytes(),
                        1000,
                        900,
                        image::ColorType::Rgb8,
                    )
                    .unwrap();
                }
            }
            pixels
        };
        let settle = || {
            capture("");
            time.set(time.get() + Duration::from_millis(400));
            capture("");
        };
        let pointer = |x, y| slint::LogicalPosition::new(x, y);
        let move_to = |x, y| {
            adapter.window().dispatch_event(WindowEvent::PointerMoved {
                position: pointer(x, y),
            })
        };
        let press = |x, y, button| {
            move_to(x, y);
            adapter
                .window()
                .dispatch_event(WindowEvent::PointerPressed {
                    position: pointer(x, y),
                    button,
                });
        };
        let release = |x, y, button| {
            adapter
                .window()
                .dispatch_event(WindowEvent::PointerReleased {
                    position: pointer(x, y),
                    button,
                })
        };
        let click = |x, y| {
            press(x, y, PointerEventButton::Left);
            release(x, y, PointerEventButton::Left);
        };
        let key = |key: Key| {
            let text: slint::SharedString = key.into();
            adapter
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            adapter
                .window()
                .dispatch_event(WindowEvent::KeyReleased { text });
        };

        settle();
        capture("widgets-dark");
        move_to(100.0, 44.0);
        capture("");
        for x in [110.0, 120.0, 100.0] {
            time.set(time.get() + Duration::from_millis(200));
            move_to(x, 44.0);
            let moving = capture("");
            assert!(moving.as_slice()[80 * 1000 + 140].r < 20);
        }
        time.set(time.get() + Duration::from_millis(700));
        let tooltip = capture("widgets-tooltip");
        let tooltip_text_pixels = (52..95)
            .flat_map(|y| (100..320).map(move |x| y * 1000 + x))
            .filter(|index| {
                let pixel = tooltip.as_slice()[*index];
                pixel.r > 180 && pixel.g > 180 && pixel.b > 180
            })
            .count();
        assert!(tooltip_text_pixels > 40, "Tooltip text is not visible");
        assert!(
            tooltip.as_slice()[80 * 1000 + 120].r > 20,
            "Tooltip size does not include its content"
        );
        let backdrop = tooltip.as_slice()[54 * 1000 + 90];
        assert_eq!(
            tooltip.as_slice()[54 * 1000 + 102],
            backdrop,
            "Native tooltip frame is visible outside the rounded corner"
        );
        capture("");
        move_to(110.0, 44.0);
        let moving = capture("widgets-tooltip-moving");
        assert!(moving.as_slice()[80 * 1000 + 140].r < 20);
        time.set(time.get() + Duration::from_millis(400));
        let waiting = capture("");
        assert!(waiting.as_slice()[80 * 1000 + 140].r < 20);
        time.set(time.get() + Duration::from_millis(300));
        let stopped = capture("");
        assert!(stopped.as_slice()[80 * 1000 + 140].r > 20);
        window.set_tooltip_freeze(false);
        capture("");
        capture("");
        move_to(120.0, 44.0);
        let unfrozen = capture("widgets-tooltip-unfrozen");
        assert!(unfrozen.as_slice()[80 * 1000 + 140].r > 20);
        window.set_tooltip_freeze(true);
        capture("");
        capture("");
        move_to(100.0, 44.0);
        let frozen = capture("");
        assert!(frozen.as_slice()[80 * 1000 + 140].r < 20);
        window.set_tooltip_freeze(false);
        capture("");
        time.set(time.get() + Duration::from_millis(700));
        capture("");
        capture("");
        move_to(110.0, 44.0);
        let reconfigured = capture("");
        assert!(reconfigured.as_slice()[80 * 1000 + 140].r > 20);
        window.set_tooltip_freeze(true);
        capture("");
        move_to(100.0, 44.0);
        capture("");
        let button_api = super::describe_component("SwagButton");
        assert!(button_api.parameters.contains("kind: ButtonKind"));
        assert_eq!(button_api.events, "clicked()");
        assert!(button_api.methods.contains("focus-from-keyboard()"));
        assert!(!button_api.parameters.contains("api-help"));
        let textarea_api = super::describe_component("SwagTextArea");
        assert!(textarea_api.events.contains("edited(string)"));
        assert!(textarea_api.methods.contains("select-all()"));
        let help = window.global::<swag_ui::SwagApiHelp>();
        help.on_describe(|name| super::describe_component(name.as_str()));
        help.set_enabled(true);
        move_to(980.0, 750.0);
        capture("");
        move_to(100.0, 44.0);
        capture("");
        time.set(time.get() + Duration::from_millis(700));
        let api_tooltip = capture("widgets-api-tooltip");
        assert_eq!(api_tooltip.as_slice()[54 * 1000 + 102], backdrop);
        move_to(930.0, 822.0);
        capture("");
        time.set(time.get() + Duration::from_millis(700));
        capture("widgets-api-tooltip-edge");
        help.set_enabled(false);
        move_to(980.0, 750.0);
        capture("");
        click(100.0, 44.0);
        assert_eq!(window.get_button_clicks(), 1);
        window.set_loading(true);
        capture("widgets-loading");
        click(100.0, 44.0);
        assert_eq!(window.get_button_clicks(), 1);
        window.set_loading(false);
        settle();
        press(370.0, 40.0, PointerEventButton::Left);
        move_to(400.0, 40.0);
        assert!(window.get_slider_dragging());
        assert_eq!(window.get_slider_value(), 61.0);
        assert!(window.get_slider_edits() > 0);
        move_to(950.0, 40.0);
        release(950.0, 40.0, PointerEventButton::Left);
        assert_eq!(window.get_slider_value(), 100.0);
        assert_eq!(window.get_slider_accepts(), 1);
        assert!(!window.get_slider_dragging());
        key(Key::Home);
        assert_eq!(window.get_slider_value(), 0.0);
        window.set_slider_enabled(false);
        click(420.0, 40.0);
        assert_eq!(window.get_slider_value(), 0.0);
        window.set_slider_enabled(true);
        press(700.0, 40.0, PointerEventButton::Left);
        move_to(730.0, 90.0);
        assert!(window.get_liquid_dragging());
        assert!((window.get_liquid_value() - 61.02941).abs() < 0.01);
        capture("widgets-liquid");
        release(730.0, 90.0, PointerEventButton::Left);
        assert!(!window.get_liquid_dragging());
        settle();

        window.invoke_increment_number();
        assert_eq!(window.get_number_value(), 2.0);
        window.set_number_value(10.0);
        window.invoke_increment_number();
        assert_eq!(window.get_number_value(), 10.0);
        window.invoke_decrement_number();
        assert_eq!(window.get_number_value(), 9.5);
        click(45.0, 192.0);
        assert!(window.get_chip_selected());
        move_to(91.0, 192.0);
        settle();
        capture("widgets-chip-hover");
        click(100.0, 310.0);
        assert_eq!(window.get_list_selection(), 0);
        key(Key::DownArrow);
        assert_eq!(window.get_list_selection(), 2);
        window.invoke_sort_table(1, true);
        capture("");
        click(400.0, 340.0);
        assert_eq!(window.get_table_selection(), 1);
        key(Key::DownArrow);
        assert_eq!(window.get_table_selection(), 0);
        assert_eq!(window.get_tree_count(), 3);
        window.invoke_collapse_tree();
        assert_eq!(window.get_tree_count(), 2);
        window.invoke_expand_tree();
        assert_eq!(window.get_tree_count(), 3);
        click(810.0, 340.0);
        assert_eq!(window.get_tree_selection(), "child");
        key(Key::LeftArrow);
        assert_eq!(window.get_tree_selection(), "root");
        key(Key::LeftArrow);
        assert_eq!(window.get_tree_count(), 2);
        key(Key::RightArrow);
        assert_eq!(window.get_tree_count(), 3);

        window.invoke_show_date();
        assert!(window.get_date_open());
        capture("widgets-calendar");
        window.invoke_choose_date(swag_ui::SwagDate {
            year: 2023,
            month: 2,
            day: 28,
        });
        assert!(window.get_date_open());
        key(Key::RightArrow);
        key(Key::Return);
        assert!(!window.get_date_open());
        assert_eq!(
            window.get_date_value(),
            swag_ui::SwagDate {
                year: 2024,
                month: 2,
                day: 29
            }
        );
        window.invoke_show_time();
        assert!(window.get_time_open());
        capture("widgets-time");
        window.invoke_confirm_time();
        assert!(!window.get_time_open());
        assert_eq!(
            window.get_time_value(),
            swag_ui::SwagTime {
                hour: 10,
                minute: 30
            }
        );
        window.invoke_show_menu();
        assert!(window.get_menu_open());
        capture("widgets-menu");
        key(Key::DownArrow);
        key(Key::Return);
        assert_eq!(window.get_menu_action(), "remove");
        assert!(!window.get_menu_open());
        click(120.0, 550.0);
        assert_eq!(window.get_context_clicks(), 1);
        press(120.0, 550.0, PointerEventButton::Right);
        release(120.0, 550.0, PointerEventButton::Right);
        capture("widgets-context-menu");
        assert!(window.get_context_open());
        key(Key::Return);
        assert_eq!(window.get_context_action(), "open");
        assert!(!window.get_context_open());
        press(120.0, 550.0, PointerEventButton::Right);
        release(120.0, 550.0, PointerEventButton::Right);
        capture("");
        key(Key::DownArrow);
        key(Key::Return);
        assert_eq!(window.get_context_action(), "remove");
        assert!(!window.get_context_open());
        window.invoke_show_popover();
        assert!(window.get_popover_open());
        capture("widgets-popover");
        click(900.0, 850.0);
        assert!(!window.get_popover_open());
        window.set_drawer_open(true);
        settle();
        capture("widgets-drawer");
        key(Key::Escape);
        assert!(!window.get_drawer_open());
        settle();
        window.set_sheet_open(true);
        settle();
        capture("widgets-sheet");
        click(900.0, 100.0);
        assert!(!window.get_sheet_open());
        settle();

        assert_eq!(window.get_navigation_height(), 72.0);
        let navigation_before = capture("");
        click(226.0, 658.0);
        assert_eq!(window.get_navigation_selection(), 2);
        assert_eq!(window.get_navigation_action(), "projects");
        assert_eq!(window.get_navigation_events(), 1);
        capture("");
        time.set(time.get() + Duration::from_millis(120));
        let navigation_motion = capture("widgets-navigation-motion");
        assert!(
            navigation_motion.as_slice()[636 * 1000 + 146].r
                > navigation_before.as_slice()[636 * 1000 + 146].r + 20,
            "Navigation indicator does not slide through the intermediate item"
        );
        settle();
        click(146.0, 658.0);
        assert_eq!(window.get_navigation_events(), 1);
        key(Key::Tab);
        key(Key::Return);
        assert_eq!(window.get_navigation_selection(), 3);
        assert_eq!(window.get_navigation_action(), "settings");
        window.set_navigation_selection(0);
        settle();
        assert_eq!(window.get_navigation_events(), 2);
        window.invoke_choose_navigation(-1);
        window.invoke_choose_navigation(99);
        window.invoke_choose_navigation(1);
        assert_eq!(window.get_navigation_events(), 2);
        let navigation_items = Rc::new(slint::VecModel::from(
            window.get_navigation_items().iter().collect::<Vec<_>>(),
        ));
        window.set_navigation_items(navigation_items.clone().into());
        navigation_items.push(swag_ui::SwagNavigationItem {
            id: "extra".into(),
            text: "Extra".into(),
            ..Default::default()
        });
        settle();
        click(386.0, 658.0);
        assert_eq!(window.get_navigation_selection(), 4);
        assert_eq!(window.get_navigation_action(), "extra");
        window.set_navigation_enabled(false);
        window.invoke_choose_navigation(0);
        click(66.0, 658.0);
        assert_eq!(window.get_navigation_events(), 3);
        window.set_navigation_enabled(true);
        window.set_navigation_labels(false);
        settle();
        assert_eq!(window.get_navigation_height(), 56.0);
        assert_eq!(window.get_navigation_width(), 276.0);
        window.set_navigation_gap(10.0);
        settle();
        assert_eq!(window.get_navigation_width(), 292.0);
        click(166.0, 650.0);
        assert_eq!(window.get_navigation_selection(), 2);
        assert_eq!(window.get_navigation_events(), 4);
        settle();
        capture("widgets-navigation-gap");
        window.set_navigation_items(Rc::new(slint::VecModel::default()).into());
        settle();
        window.invoke_choose_navigation(0);
        assert_eq!(window.get_navigation_events(), 4);
        window.set_navigation_items(navigation_items.into());
        window.set_navigation_gap(0.0);
        window.set_navigation_labels(true);
        window.set_navigation_selection(0);

        assert_eq!(window.get_collapse_height(), 48.0);
        click(550.0, 644.0);
        settle();
        assert!(window.get_collapse_expanded());
        assert!(window.get_collapse_height() > 100.0);
        assert_eq!(window.get_collapse_events(), 1);
        capture("widgets-navigation-collapse");
        key(Key::Return);
        settle();
        assert!(!window.get_collapse_expanded());
        assert_eq!(window.get_collapse_height(), 48.0);
        key(Key::Tab);
        adapter.window().dispatch_event(WindowEvent::KeyPressed {
            text: "Search".into(),
        });
        assert_eq!(window.get_rounded_text(), "Search");
        window.set_collapse_enabled(false);
        click(550.0, 644.0);
        assert!(!window.get_collapse_expanded());
        assert_eq!(window.get_collapse_events(), 2);
        window.set_collapse_enabled(true);
        window.set_collapse_expanded(true);
        settle();
        assert!(window.get_collapse_height() > 100.0);

        let large = (0..10000)
            .map(|index| swag_ui::SwagTableRow {
                id: index.to_string().into(),
                cells: Rc::new(slint::VecModel::from(vec![
                    format!("Row {index}").into(),
                    index.to_string().into(),
                ]))
                .into(),
            })
            .collect::<Vec<_>>();
        window.set_table_rows(Rc::new(slint::VecModel::from(large)).into());
        window.invoke_sort_table(1, false);
        capture("");
        click(400.0, 340.0);
        assert_eq!(window.get_table_selection(), 9999);
        window.global::<swag_ui::SwagTheme>().set_light(true);
        window
            .global::<swag_ui::SwagTheme>()
            .set_accent(slint::Color::from_rgb_u8(136, 100, 238));
        window
            .global::<swag_ui::SwagTheme>()
            .set_control_radius(10.0);
        settle();
        let light = capture("widgets-light");
        assert!(light.as_slice()[850 * 1000 + 900].r > 200);
        assert_eq!(window.get_table_rows().row_count(), 10000);
        move_to(980.0, 850.0);
        settle();
        assert!(!window.window().has_active_animations());
        window.set_show_typography(true);
        settle();
        capture("typography-light");
        let heading_size = window.get_heading_size();
        window.global::<swag_ui::SwagTheme>().set_font_size(18.0);
        settle();
        assert!(window.get_heading_size() > heading_size);
        let narrow_height = window.get_paragraph_height();
        window.set_typography_width(600.0);
        settle();
        assert!(window.get_paragraph_height() < narrow_height);
        window.global::<swag_ui::SwagTheme>().set_font_size(15.0);
        window.global::<swag_ui::SwagTheme>().set_light(false);
        window.set_typography_width(260.0);
        settle();
        capture("typography-dark");
        let text_api = super::describe_component("SwagText");
        assert!(text_api.parameters.contains("text: string"));
        assert!(text_api.parameters.contains("h1, h2, h3, h4, h5, h6"));
        assert!(text_api.parameters.contains("font-size: length"));
        window.hide().unwrap();
    }

    #[test]
    fn library_services_are_ready_without_application_setup() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::{ComponentHandle, Model};
        use std::rc::Rc;

        struct TestPlatform {
            adapter: Rc<MinimalSoftwareWindow>,
            creations: Rc<std::cell::Cell<usize>>,
        }

        impl slint::platform::Platform for TestPlatform {
            fn create_window_adapter(
                &self,
            ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
                self.creations.set(self.creations.get() + 1);
                Ok(self.adapter.clone())
            }
        }

        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let creations = Rc::new(std::cell::Cell::new(0));
        slint::platform::set_platform(Box::new(TestPlatform {
            adapter: adapter.clone(),
            creations: creations.clone(),
        }))
        .unwrap();
        let window = super::AppWindow::new().unwrap();
        assert!(window.global::<swag_ui::InputLogic>().get_ready());
        assert!(window.global::<swag_ui::CodeLogic>().get_ready());
        let icons = window.global::<swag_ui::MynaIcons>().get_all();
        assert_eq!(icons.row_count(), 2622);
        let mut names = std::collections::HashSet::new();
        for icon in icons.iter() {
            assert!(
                names.insert(icon.name.to_string()),
                "Duplicate icon: {}",
                icon.name
            );
            let size = icon.source.size();
            assert_eq!(
                (size.width, size.height),
                (24, 24),
                "Invalid SVG: {}",
                icon.name
            );
        }
        assert!(names.contains("accessibility"));
        assert!(names.contains("accessibility-solid"));
        assert!(names.contains("component"));
        assert!(names.contains("component-solid"));
        window.set_icon_items(icons);
        let styled = window
            .global::<swag_ui::CodeLogic>()
            .invoke_highlight("fn main() {}".into(), "rust".into());
        assert_ne!(styled, slint::StyledText::from_plain_text("fn main() {}"));
        let files = Rc::new(slint::VecModel::from(vec![slint::SharedString::from(
            "/tmp/report.pdf",
        )]))
        .into();
        assert_eq!(
            window.global::<swag_ui::FileLogic>().invoke_label(files),
            "report.pdf"
        );
        adapter.set_size(slint::PhysicalSize::new(1280, 900));
        window.show().unwrap();
        let previous_creations = creations.get();
        slint::platform::update_timers_and_animations();
        assert_eq!(creations.get(), previous_creations);
        let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(1280, 900);
        adapter.draw_if_needed(|renderer| {
            renderer.render(pixels.make_mut_slice(), 1280);
        });
        assert!(
            pixels
                .as_slice()
                .iter()
                .any(|pixel| pixel.b > 150 && pixel.b > pixel.r.saturating_add(70))
        );
        window.hide().unwrap();
    }

    #[test]
    fn icon_search_matches_names_and_solid_variants_without_case_sensitivity() {
        let icons: Vec<MynaIcon> = ["arrow-left", "home", "home-solid"]
            .into_iter()
            .map(|name| MynaIcon {
                name: name.into(),
                source: slint::Image::default(),
            })
            .collect();
        assert_eq!(filter_icons(&icons, " HOME ").len(), 2);
        assert_eq!(filter_icons(&icons, "solid")[0].name, "home-solid");
        assert_eq!(filter_icons(&icons, "").len(), 3);
        assert!(filter_icons(&icons, "missing").is_empty());
    }

    #[test]
    fn search_matches_case_insensitively_and_ignores_surrounding_spaces() {
        assert_eq!(search_suggestions("  GLASS  "), vec!["Glass button"]);
        assert_eq!(search_suggestions("mate"), vec!["Animated tabs"]);
    }

    #[test]
    fn search_handles_empty_and_missing_queries() {
        assert!(search_suggestions("   ").is_empty());
        assert!(search_suggestions("missing").is_empty());
    }

    #[test]
    fn search_returns_all_matches_for_scrolling() {
        let results = search_suggestions("button");
        assert_eq!(results.len(), 11);
        assert!(results.iter().any(|item| item == "Icon button"));
    }
}
