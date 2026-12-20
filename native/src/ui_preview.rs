//! Headless native software-rendering smoke test using only fictional data.
//! Set DADO_RENDER_PREVIEW_DIR to export PNGs for visual review.
use crate::*;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PlatformError, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, Rgb8Pixel};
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
    let profiles = json!({"profiles":[
        {"id":"1","name":"Desarrollo local","engine":"mysql","database":"inventario"},
        {"id":"2","name":"Producción","engine":"postgres","database":"warehouse"},
        {"id":"3","name":"Base local","engine":"sqlite","database":"demo.sqlite"}
    ]});
    let mut nav = navigator::Navigator::default();
    let mut catalog = navigator::Catalog::default();
    catalog.default_database = Some("inventario".into());
    let mut tables = navigator::Tables::default();
    tables.schemas.insert(
        "".into(),
        vec![
            navigator::Object {
                name: "categorias".into(),
                view: false,
            },
            navigator::Object {
                name: "clientes".into(),
                view: false,
            },
            navigator::Object {
                name: "pedidos".into(),
                view: false,
            },
            navigator::Object {
                name: "productos".into(),
                view: false,
            },
            navigator::Object {
                name: "stock".into(),
                view: false,
            },
            navigator::Object {
                name: "ventas_mensuales".into(),
                view: true,
            },
        ],
    );
    catalog.databases.insert("inventario".into(), Some(tables));
    catalog.databases.insert("contabilidad".into(), None);
    catalog.databases.insert("usuarios".into(), None);
    nav.set_catalog("1", catalog);
    nav.states.insert("1".into(), "connected".into());
    nav.selected = Some(navigator::Key::Object {
        profile: "1".into(),
        database: "inventario".into(),
        schema: "".into(),
        name: "productos".into(),
    });
    // A second open connection demonstrates a real schema hierarchy.
    let mut pg = navigator::Catalog::default();
    pg.default_database = Some("warehouse".into());
    let mut pg_tables = navigator::Tables::default();
    pg_tables.schemas.insert(
        "public".into(),
        vec![
            navigator::Object {
                name: "eventos".into(),
                view: false,
            },
            navigator::Object {
                name: "productos".into(),
                view: false,
            },
        ],
    );
    pg_tables.schemas.insert(
        "auditoria".into(),
        vec![navigator::Object {
            name: "eventos".into(),
            view: false,
        }],
    );
    pg.databases.insert("warehouse".into(), Some(pg_tables));
    nav.set_catalog("2", pg);
    nav.states.insert("2".into(), "connected".into());
    navigator::update_ui(&ui, &nav, &profiles);
    ui.set_selected("1".into());
    ui.set_connection_name("Desarrollo local".into());
    ui.set_connection_state("connected".into());
    ui.set_object_path("inventario  ›  productos".into());
    ui.set_sql("SELECT * FROM `inventario`.`productos` LIMIT 100;".into());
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
    render(&window, "database-compact", 900, 600);
    ui.set_search("productos".into());
    navigator::update_ui(&ui, &nav, &profiles);
    render(&window, "database-search", 1320, 820);
    ui.set_search("".into());
    navigator::update_ui(&ui, &nav, &profiles);
    ui.set_suite_welcome(true);
    ui.set_suite_update("No hay paquetes nativos compatibles en el catálogo.".into());
    render(&window, "database-welcome", 1320, 820);
    ui.set_suite_welcome(false);
    render(&window, "database-interaction", 1320, 820);
    // Verify that selecting a row does not recreate the list and swallow the
    // double click used to open a table.
    use slint::platform::{PointerEventButton, WindowEvent};
    let calls = Rc::new(RefCell::new(Vec::<(String, String)>::new()));
    let recorded = calls.clone();
    let nav = Rc::new(RefCell::new(nav));
    let nav_copy = nav.clone();
    let weak = ui.as_weak();
    ui.on_command(move |cmd, arg| {
        if cmd == "tree" || cmd == "tree-open" {
            recorded
                .borrow_mut()
                .push((cmd.to_string(), arg.to_string()));
            if let Some(ui) = weak.upgrade() {
                let mut nav = nav_copy.borrow_mut();
                nav.selected = Some(navigator::Key::decode(arg.as_str()).unwrap());
                navigator::update_ui(&ui, &nav, &profiles);
            }
        }
    });
    let position = slint::LogicalPosition::new(122., 346.);
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    for _ in 0..2 {
        ui.window().dispatch_event(WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        ui.window().dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
    }
    let log = calls.borrow();
    assert!(log.iter().any(|(cmd,key)|cmd=="tree-open" && matches!(navigator::Key::decode(key).unwrap(),navigator::Key::Object{name,..} if name=="clientes")), "{log:?}");
    ui.hide().unwrap();
}
