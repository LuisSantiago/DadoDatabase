//! Headless native software-rendering smoke test using only fictional data.
//! Set DADO_RENDER_PREVIEW_DIR to export PNGs for visual review.
use crate::*;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PlatformError, WindowAdapter};
use slint::{ComponentHandle, ModelRc, PhysicalSize, Rgb8Pixel, SharedString, VecModel};
use std::rc::Rc;

struct PreviewPlatform(Rc<MinimalSoftwareWindow>);
impl Platform for PreviewPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}
fn render(window: &MinimalSoftwareWindow, name: &str, width: u32, height: u32) {
    window.set_size(PhysicalSize::new(width, height));
    window.request_redraw();
    let mut buffer = vec![Rgb8Pixel::default(); (width * height) as usize];
    assert!(window.draw_if_needed(|renderer| {
        renderer.render(&mut buffer, width as usize);
    }));
    assert!(
        buffer.iter().any(|pixel| *pixel != buffer[0]),
        "{name}: blank frame"
    );
    if let Some(dir) = std::env::var_os("DADO_RENDER_PREVIEW_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let pixels: Vec<u8> = buffer.into_iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        image::save_buffer(
            dir.join(format!("{name}.png")),
            &pixels,
            width,
            height,
            image::ColorType::Rgb8,
        )
        .unwrap();
    }
}

#[test]
fn renders_native_screens() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(PreviewPlatform(window.clone()))).unwrap();
    let ui = AppWindow::new().unwrap();
    ui.set_es(true);
    ui.set_dark(false);
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_ready(true);
    ui.set_profiles(model(vec![
        ProfileRow {
            id: "1".into(),
            title: "Desarrollo local".into(),
            subtitle: "sqlite · demo.sqlite".into(),
        },
        ProfileRow {
            id: "2".into(),
            title: "Inventario".into(),
            subtitle: "postgres · inventory".into(),
        },
    ]));
    ui.set_objects(model(vec![
        "products".into(),
        "customers".into(),
        "orders".into(),
    ]));
    ui.set_selected("1".into());
    ui.set_connection_name("Desarrollo local".into());
    ui.set_connection_state("Connected".into());
    ui.set_sql("SELECT id, name, category, stock, price\nFROM products\nORDER BY name;".into());
    ui.set_columns(model(vec![
        "id".into(),
        "name".into(),
        "category".into(),
        "stock".into(),
        "price".into(),
    ]));
    ui.set_rows(model(vec![
        GridRow {
            cells: model(vec![
                "1".into(),
                "Notebook".into(),
                "Office".into(),
                "24".into(),
                "4.90".into(),
            ]),
        },
        GridRow {
            cells: model(vec![
                "2".into(),
                "Desk lamp".into(),
                "Home".into(),
                "10".into(),
                "19.99".into(),
            ]),
        },
        GridRow {
            cells: model(vec![
                "3".into(),
                "Keyboard".into(),
                "Tech".into(),
                "18".into(),
                "36.00".into(),
            ]),
        },
    ]));
    ui.set_result_info("3 rows · 2 ms".into());
    ui.set_page_info("1–3 / 3".into());
    ui.set_status("Ready".into());
    ui.show().unwrap();
    render(&window, "database-light", 1320, 820);
    // The global-in-window shortcut must focus the search field, not just toggle state.
    {
        use slint::platform::{Key, WindowEvent};
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Control.into(),
        });
        ui.window()
            .dispatch_event(WindowEvent::KeyPressed { text: "f".into() });
        ui.window()
            .dispatch_event(WindowEvent::KeyReleased { text: "f".into() });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Control.into(),
        });
        ui.window()
            .dispatch_event(WindowEvent::KeyPressed { text: "z".into() });
        assert_eq!(
            ui.get_search().as_str(),
            "z",
            "search shortcut did not focus the field"
        );
        ui.set_search("".into());
    }

    ui.set_dark(true);
    render(&window, "database-dark", 1320, 820);
    ui.set_suite_welcome(true);
    ui.set_suite_update("No hay paquetes nativos compatibles en el catálogo.".into());
    render(&window, "database-welcome", 1320, 820);
    ui.hide().unwrap();
}
