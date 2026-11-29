slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    AppWindow::new()?.run()
}

#[cfg(test)]
mod tests {
    use super::AppWindow;
    use slint::ComponentHandle;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use std::rc::Rc;

    struct TestPlatform(Rc<MinimalSoftwareWindow>);

    impl slint::platform::Platform for TestPlatform {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn imported_components_render_and_initialize_independently() {
        let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(TestPlatform(adapter.clone()))).unwrap();
        let window = AppWindow::new().unwrap();
        assert!(window.global::<swag_ui::InputLogic>().get_ready());
        let code = window.global::<swag_ui::InputLogic>().invoke_edit_code(
            Rc::new(slint::VecModel::<slint::SharedString>::default()).into(),
            0,
            "a1-2b3".into(),
            3,
            swag_ui::CodeInputMode::Number,
        );
        assert_eq!(code.value, "123");
        assert!(code.complete);
        let phone = window.global::<swag_ui::InputLogic>().invoke_edit_mask(
            "XXX-XXX-XXX".into(),
            "".into(),
            "12a345".into(),
            -1,
            0,
        );
        assert_eq!(phone.value, "12345");
        assert_eq!(phone.text, "123-45");
        adapter.set_size(slint::PhysicalSize::new(480, 420));
        window.show().unwrap();
        let mut pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(480, 420);
        adapter.draw_if_needed(|renderer| {
            renderer.render(pixels.make_mut_slice(), 480);
        });
        assert!(
            pixels
                .as_slice()
                .iter()
                .any(|pixel| pixel.b > 150 && pixel.b > pixel.r.saturating_add(70))
        );
        window.hide().unwrap();
        window.global::<swag_ui::InputLogic>().set_ready(false);
        let second = AppWindow::new().unwrap();
        assert!(second.global::<swag_ui::InputLogic>().get_ready());
        assert!(!window.global::<swag_ui::InputLogic>().get_ready());
    }
}
