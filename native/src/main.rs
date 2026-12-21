#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[path = "../../src-tauri/src/athena.rs"]
mod athena;
#[path = "../../src-tauri/src/db.rs"]
mod db;
#[path = "../../src-tauri/src/feedback.rs"]
mod feedback;
mod grid;
mod navigator;
#[path = "../../src-tauri/src/sessions.rs"]
mod sessions;
mod suite_native;
#[path = "../../src-tauri/src/transactions.rs"]
mod transactions;
#[path = "../../src-tauri/src/tunnel.rs"]
mod tunnel;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteConnection},
    Connection,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    io::Write,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};
include!("backend_types.rs");
slint::include_modules!();
const EMPTY: &str = r#"{"profiles":[],"favorites":[],"history":[],"theme":"dark","language":"en"}"#;
const ROWS: usize = 100;
const COLS: usize = 5;
fn ss(s: &str) -> SharedString {
    s.into()
}
fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn flag(v: &Value, k: &str) -> bool {
    v[k].as_bool().unwrap_or(false)
}
fn atomic(path: &Path, data: &str) -> Result<(), String> {
    let mut f =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid path")?).map_err(err)?;
    f.write_all(data.as_bytes()).map_err(err)?;
    f.as_file().sync_all().map_err(err)?;
    f.persist(path).map_err(err)?;
    Ok(())
}
async fn load(root: &Path) -> Result<Value, String> {
    let path = root.join("workspace-native.json");
    let legacy = root.join("dabase.sqlite");
    let raw = if path.exists() {
        std::fs::read_to_string(&path).map_err(err)?
    } else if legacy.is_file() {
        let opt = SqliteConnectOptions::new()
            .filename(legacy)
            .read_only(true)
            .create_if_missing(false);
        let mut c = SqliteConnection::connect_with(&opt).await.map_err(err)?;
        sqlx::query_scalar::<_, String>("SELECT data FROM workspace WHERE id=1")
            .fetch_optional(&mut c)
            .await
            .map_err(err)?
            .unwrap_or(EMPTY.into())
    } else {
        EMPTY.into()
    };
    let v: Value = serde_json::from_str(&raw).map_err(err)?;
    if !v["profiles"].is_array() {
        return Err("Invalid workspace".into());
    }
    if !path.exists() {
        atomic(&path, &raw)?;
    }
    Ok(v)
}
struct State {
    root: PathBuf,
    w: Value,
    secrets: HashMap<String, Secrets>,
    result: ResultSet,
    page: usize,
    col: usize,
    pending: Option<(String, String)>,
    nav: navigator::Navigator,
    grid: Option<grid::Grid>,
    selection: Option<(usize, usize)>,
    clipboard: Option<arboard::Clipboard>,
}
impl State {
    fn write(&mut self, w: Value) -> Result<(), String> {
        atomic(&self.root.join("workspace-native.json"), &w.to_string())?;
        self.w = w;
        Ok(())
    }
    fn profile(&self, id: &str) -> Option<&Value> {
        self.w["profiles"]
            .as_array()?
            .iter()
            .find(|p| text(p, "id") == id)
    }
}
fn refresh(ui: &AppWindow, s: &State) {
    navigator::update_ui(ui, &s.nav, &s.w);
    for (key, history) in [("history", true), ("favorites", false)] {
        let rows = s.w[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|v| {
                text(v, "profileId") == ui.get_selected().as_str() && !ui.get_selected().is_empty()
            })
            .map(|v| {
                ss(if history {
                    text(v, "sql")
                } else {
                    text(v, "name")
                })
            })
            .collect::<Vec<_>>();
        if history {
            ui.set_history(model(rows))
        } else {
            ui.set_favorites(model(rows))
        }
    }
}
fn reset_grid(ui: &AppWindow, s: &mut State) {
    s.grid = None;
    s.selection = None;
    ui.set_editing_cell(false);
    ui.set_structure_open(false);
    ui.set_editor_collapsed(false);
}
fn show_result(ui: &AppWindow, s: &mut State) {
    let r = &s.result;
    let g = s.grid.as_ref();
    let n = g.map(|g| g.total(r)).unwrap_or(r.rows.len());
    let c = r.columns.len();
    let engine = s
        .profile(ui.get_selected().as_str())
        .map(|p| text(p, "engine").to_string())
        .unwrap_or_default();
    s.page = s.page.min(n.saturating_sub(1) / ROWS);
    s.col = s.col.min(c.saturating_sub(1) / COLS);
    let offset = s.page * ROWS;
    let column = s.col * COLS;
    if s.selection.is_some_and(|(row, col)| row >= n || col >= c) {
        s.selection = None;
    }
    ui.set_column_offset(column as i32);
    ui.set_columns(model(
        r.columns
            .iter()
            .skip(column)
            .take(COLS)
            .enumerate()
            .map(|(i, v)| {
                let key = if g
                    .and_then(|g| g.meta.columns.get(column + i))
                    .is_some_and(|c| c.pk > 0)
                {
                    "⚿ "
                } else {
                    ""
                };
                let suffix = g
                    .and_then(|g| g.view.sort.as_ref())
                    .filter(|(name, _)| name == v)
                    .map(|(_, desc)| if *desc { " ▼" } else { " ▲" })
                    .unwrap_or("");
                format!("{key}{v}{suffix}").into()
            })
            .collect(),
    ));
    ui.set_rows(model(
        (offset..(offset + ROWS).min(n))
            .map(|row| GridRow {
                row_id: row as i32,
                number: (g.map(|g| g.offset).unwrap_or(0) + row + 1) as i32,
                deleted: g.is_some_and(|g| g.deleted.contains(&row)),
                added: row >= r.rows.len(),
                cells: model(
                    (column..(column + COLS).min(c))
                        .map(|col| {
                            let value = g
                                .and_then(|g| g.value(r, row, col))
                                .or_else(|| {
                                    r.rows
                                        .get(row)
                                        .and_then(|r| r.get(col))
                                        .map(grid::Value::from)
                                })
                                .unwrap_or(grid::Value::Null);
                            GridCell {
                                text: ss(value.display()),
                                null_value: value == grid::Value::Null,
                                default_value: value == grid::Value::Default,
                                dirty: g.is_some_and(|g| g.changes.contains_key(&(row, col)))
                                    || row >= r.rows.len(),
                                editable: g.is_some_and(|g| g.editable(r, row, col, &engine)),
                                column_id: col as i32,
                            }
                        })
                        .collect(),
                ),
            })
            .collect(),
    ));
    ui.set_result_info(
        format!(
            "{n} {} · {} ms{}",
            if ui.get_es() { "filas" } else { "rows" },
            r.elapsed_ms,
            if r.truncated {
                if ui.get_es() {
                    " · resultado parcial"
                } else {
                    " · partial result"
                }
            } else {
                ""
            }
        )
        .into(),
    );
    ui.set_page_info(
        format!(
            "{}-{} / {n}",
            if n == 0 { 0 } else { offset + 1 },
            (offset + ROWS).min(n)
        )
        .into(),
    );
    ui.set_previous(s.page > 0);
    ui.set_next(offset + ROWS < n);
    ui.set_previous_col(s.col > 0);
    ui.set_next_col(column + COLS < c);
    ui.set_grid_mode(g.is_some());
    ui.set_structure_rows(model(
        g.into_iter()
            .flat_map(|g| g.meta.columns.iter())
            .map(|c| ColumnInfo {
                name: ss(&c.name),
                datatype: ss(&c.typ),
                primary_key: c.pk > 0,
                nullable: c.nullable,
                generated: c.generated || c.identity,
                defaulted: c.defaulted,
            })
            .collect(),
    ));
    ui.set_grid_writable(g.is_some_and(|g| g.writable()));
    ui.set_grid_pending(g.map(|g| g.count()).unwrap_or(0) as i32);
    ui.set_grid_uncertain(g.is_some_and(|g| g.uncertain));
    let reason = g.map(|g| g.meta.reason.as_str()).unwrap_or("");
    ui.set_grid_reason(
        if ui.get_es() {
            match reason {
                "Read-only connection" => {
                    "Conexión de solo lectura (activa escritura en sus ajustes)"
                }
                "Primary key required" => "Solo lectura: se necesita una clave primaria",
                "Unsupported primary key type" => {
                    "Solo lectura: tipo de clave primaria no admitido"
                }
                "Views/virtual tables are read-only" | "View or nontransactional table" => {
                    "Solo lectura: vista o tabla no transaccional"
                }
                "Column metadata does not match the result" => {
                    "Solo lectura: las columnas no coinciden con la estructura"
                }
                "No writable table metadata" => "Solo lectura: no hay metadatos de edición",
                "Athena: read-only table browser" => "Athena: explorador de solo lectura",
                _ => reason,
            }
        } else {
            reason
        }
        .into(),
    );
    ui.set_grid_previous(g.is_some_and(|g| g.offset > 0));
    ui.set_grid_next(g.is_some_and(|g| g.has_next));
    ui.set_filter_active(g.is_some_and(|g| g.view.filter.is_some()));
    ui.set_filter_label(
        g.and_then(|g| g.view.filter.as_ref())
            .map(|(name, v)| format!("{name}: {}", v.display()))
            .unwrap_or_default()
            .into(),
    );
    ui.set_selected_column_name(
        s.selection
            .and_then(|(_, col)| r.columns.get(col))
            .map(|c| ss(c))
            .unwrap_or_default(),
    );
    ui.set_grid_page(
        g.map(|g| {
            format!(
                "{} {}",
                if ui.get_es() { "Página" } else { "Page" },
                g.offset / grid::PAGE + 1
            )
        })
        .unwrap_or_default()
        .into(),
    );
    ui.set_selected_row(s.selection.map(|(r, _)| r as i32).unwrap_or(-1));
    ui.set_selected_col(s.selection.map(|(_, c)| c as i32).unwrap_or(-1));
    let selected_column = s.selection.and_then(|(_, c)| g?.meta.columns.get(c));
    ui.set_can_null(selected_column.is_some_and(|c| c.nullable && c.pk == 0));
    ui.set_can_default(s.selection.is_some_and(|(row, _)| row >= r.rows.len()));
}
fn edit(ui: &AppWindow, p: Option<&Value>) {
    let v = p
        .cloned()
        .unwrap_or(json!({"engine":"sqlite","port":0,"tls":true,"readOnly":true}));
    ui.set_profile_id(ss(text(&v, "id")));
    ui.set_p_name(ss(text(&v, "name")));
    ui.set_p_engine(ss(text(&v, "engine")));
    ui.set_p_host(ss(text(&v, "host")));
    ui.set_p_port(v["port"].as_u64().unwrap_or(0).to_string().into());
    ui.set_p_db(ss(text(&v, "database")));
    ui.set_p_user(ss(text(&v, "user")));
    ui.set_p_password("".into());
    ui.set_p_readonly(flag(&v, "readOnly"));
    ui.set_p_tls(flag(&v, "tls"));
    ui.set_p_production(flag(&v, "production"));
    ui.set_p_remember(flag(&v, "remember"));
    ui.set_p_ssh(v["ssh"].is_object());
    let sh = &v["ssh"];
    ui.set_ssh_host(ss(text(sh, "host")));
    ui.set_ssh_port(sh["port"].as_u64().unwrap_or(22).to_string().into());
    ui.set_ssh_user(ss(text(sh, "user")));
    ui.set_ssh_auth(ss(if text(sh, "auth").is_empty() {
        "password"
    } else {
        text(sh, "auth")
    }));
    ui.set_ssh_key(ss(text(sh, "keyPath")));
    ui.set_ssh_known(ss(text(sh, "knownHosts")));
    ui.set_ssh_password("".into());
    let aws = &v["aws"];
    let setting = |k: &str, fallback: &str| ss(aws[k].as_str().unwrap_or(fallback));
    ui.set_aws_region(setting("region", "eu-west-1"));
    ui.set_aws_profile(setting("profile", "default"));
    ui.set_aws_catalog(setting("catalog", "AwsDataCatalog"));
    ui.set_aws_workgroup(setting("workgroup", "primary"));
    ui.set_aws_output(setting("output", ""));
    ui.set_status("".into());
    ui.set_panel("profile".into());
}
fn valid_port(value: &str) -> Option<u16> {
    value.trim().parse::<u16>().ok().filter(|n| *n > 0)
}
fn same_target(a: &Value, b: &Value) -> bool {
    ["engine", "host", "port", "user", "ssh"].iter().all(|k| a[*k] == b[*k])
        && !(flag(a, "tls") && !flag(b, "tls"))
}
#[test]
fn profile_validation() {
    assert_eq!(valid_port(" 5432 "), Some(5432));
    for v in ["0","65536","", "-1"] { assert_eq!(valid_port(v), None); }
    let a = json!({"host":"localhost","name":"Dev","tls":true});
    let mut b = a.clone();
    b["name"] = json!("Renamed");
    assert!(same_target(&a, &b));
    b["host"] = json!("other");
    assert!(!same_target(&a, &b));
}
fn draft(ui: &AppWindow, s: &State) -> Result<(Value, Secrets), String> {
    let id = if ui.get_profile_id().is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        ui.get_profile_id().to_string()
    };
    let mut p = s.profile(&id).cloned().unwrap_or(json!({"id":id}));
    if ui.get_p_name().trim().is_empty()
        || ui.get_p_db().trim().is_empty()
            && !matches!(ui.get_p_engine().as_str(), "mysql" | "mariadb")
    {
        return Err("Name and database/file are required".into());
    }
    let remote = !matches!(ui.get_p_engine().as_str(), "athena" | "sqlite");
    let port = if remote {
        if ui.get_p_host().trim().is_empty() { return Err("Host required / Indica el servidor".into()); }
        valid_port(&ui.get_p_port()).ok_or("Puerto / Port: 1-65535")?
    } else { 0 };
    if remote && ui.get_p_ssh() && (ui.get_ssh_host().trim().is_empty()
        || ui.get_ssh_user().trim().is_empty() || valid_port(&ui.get_ssh_port()).is_none()
        || (ui.get_ssh_auth()=="key" && ui.get_ssh_key().trim().is_empty())) {
        return Err("SSH: revisa servidor, puerto, usuario y clave / Check host, port, user and key".into());
    }
    p["name"] = json!(ui.get_p_name().trim());
    p["engine"] = json!(ui.get_p_engine().as_str());
    p["host"] = json!(ui.get_p_host().trim());
    p["port"] = json!(port);
    p["database"] = json!(ui.get_p_db().as_str());
    p["user"] = json!(ui.get_p_user().as_str());
    p["tls"] = json!(ui.get_p_tls());
    p["readOnly"] = json!(ui.get_p_readonly());
    p["production"] = json!(ui.get_p_production());
    p["remember"] = json!(remote && ui.get_p_remember());
    p["ssh"] = if ui.get_p_ssh() && !matches!(ui.get_p_engine().as_str(), "sqlite" | "athena") {
        json!({"host":ui.get_ssh_host().as_str(),"port":ui.get_ssh_port().trim().parse::<u16>().map_err(|_|"Invalid SSH port")?,"user":ui.get_ssh_user().as_str(),"auth":ui.get_ssh_auth().as_str(),"keyPath":ui.get_ssh_key().as_str(),"knownHosts":ui.get_ssh_known().as_str()})
    } else {
        Value::Null
    };
    if ui.get_p_engine() == "athena" {
        p["aws"] = json!({"region":ui.get_aws_region().as_str(),"profile":ui.get_aws_profile().as_str(),"catalog":ui.get_aws_catalog().as_str(),"workgroup":ui.get_aws_workgroup().as_str(),"output":ui.get_aws_output().as_str()})
    }
    if ui.get_p_engine() != "athena" { p["aws"] = Value::Null; }
    let _: Profile = serde_json::from_value(p.clone()).map_err(err)?;
    let mut secrets = Secrets::default();
    if remote {
        secrets.password = ui.get_p_password().to_string();
        if ui.get_p_ssh() { secrets.ssh_password = ui.get_ssh_password().to_string(); }
        if s.profile(&id).is_some_and(|old| same_target(old, &p)) {
            if let Some(previous) = s.secrets.get(&id) {
                if secrets.password.is_empty() { secrets.password.clone_from(&previous.password); }
                if secrets.ssh_password.is_empty() { secrets.ssh_password.clone_from(&previous.ssh_password); }
            }
        }
    }
    Ok((p, secrets))
}
fn select(ui: &AppWindow, s: &mut State, id: &str) {
    if ui.get_selected().as_str() == id {
        return;
    }
    ui.set_selected(ss(id));
    ui.set_connection_name(
        s.profile(id)
            .map(|p| ss(text(p, "name")))
            .unwrap_or_default(),
    );
    ui.set_connection_state(ss(s.nav.status(id)));
    ui.set_tx_state("none".into());
    ui.set_object_path("".into());
    s.nav.selected = if id.is_empty() {
        None
    } else {
        Some(navigator::Key::connection(id))
    };
    reset_grid(ui, s);
    s.result = ResultSet::default();
    s.page = 0;
    s.col = 0;
    show_result(ui, s);
    ui.set_panel("query".into());
    refresh(ui, s);
}
enum Event {
    Result(Result<ResultSet, String>, String),
    Table(Result<grid::Loaded, String>),
    GridSaved(grid::Outcome, Option<Result<grid::Loaded, String>>),
    Catalog(Result<navigator::Catalog, String>),
    Tables(Result<navigator::Tables, String>, String),
    Disconnected(Result<(), String>),
    Tx(Result<transactions::Info, String>),
    Tested(Result<(), String>),
    Saved(Result<(), String>, Value, Secrets),
    Deleted(Result<(), String>, String),
}
type Inbox = Arc<Mutex<Option<(Event, Option<(String, String)>)>>>;
fn send(
    weak: slint::Weak<AppWindow>,
    inbox: Inbox,
    event: Event,
    snapshot: Option<(String, String)>,
) {
    if let Ok(mut lock) = inbox.lock() {
        *lock = Some((event, snapshot));
    }
    let _ = weak.upgrade_in_event_loop(|ui| ui.invoke_command("result".into(), "".into()));
}
fn event(ui: &AppWindow, s: &mut State, inbox: &Inbox) -> Result<(), String> {
    let Some((e, snapshot)) = inbox.lock().map_err(err)?.take() else {
        return Ok(());
    };
    ui.set_busy(false);
    if let Some((connection, tx)) = snapshot {
        s.nav
            .states
            .insert(ui.get_selected().to_string(), connection.clone());
        ui.set_connection_state(connection.into());
        ui.set_tx_state(tx.into());
        navigator::update_ui(ui, &s.nav, &s.w);
    }
    match e {
        Event::Table(loaded) => {
            let loaded = loaded?;
            let new_table = s
                .grid
                .as_ref()
                .is_none_or(|g| g.target != loaded.grid.target);
            s.result = loaded.result;
            s.grid = Some(loaded.grid);
            s.selection = None;
            s.page = 0;
            s.col = 0;
            show_result(ui, s);
            if new_table {
                ui.set_editor_collapsed(true);
                ui.set_structure_open(false);
            }
        }
        Event::GridSaved(outcome, loaded) => match outcome {
            grid::Outcome::Committed => {
                let collapsed = ui.get_editor_collapsed();
                reset_grid(ui, s);
                s.result = ResultSet::default();
                s.page = 0;
                s.col = 0;
                if let Some(Ok(loaded)) = loaded {
                    s.result = loaded.result;
                    s.grid = Some(loaded.grid);
                    show_result(ui, s);
                    ui.set_editor_collapsed(collapsed);
                } else {
                    show_result(ui, s);
                    return Err(
                        "Changes committed. Reload the table to see the updated data.".into(),
                    );
                }
                ui.set_status(if ui.get_es() {
                    "Cambios guardados".into()
                } else {
                    "Changes saved".into()
                });
                return Ok(());
            }
            grid::Outcome::RolledBack(e) => return Err(format!("No changes committed: {e}")),
            grid::Outcome::Uncertain(e) => {
                if let Some(g) = s.grid.as_mut() {
                    g.uncertain = true;
                }
                show_result(ui, s);
                return Err(format!(
                    "Save outcome uncertain. Verify the database; do not retry. {e}"
                ));
            }
        },
        Event::Result(r, sql) => {
            let r = r?;
            reset_grid(ui, s);
            s.result = r;
            s.page = 0;
            s.col = 0;
            show_result(ui, s);
            let mut w = s.w.clone();
            if !w["history"].is_array() {
                w["history"] = json!([])
            }
            let a = w["history"].as_array_mut().unwrap();
            a.insert(0,json!({"id":uuid::Uuid::new_v4().to_string(),"profileId":ui.get_selected().as_str(),"sql":sql,"date":chrono::Utc::now().to_rfc3339(),"ok":true}));
            a.truncate(500);
            s.write(w)?;
            refresh(ui, s);
        }
        Event::Catalog(r) => {
            let id = ui.get_selected().to_string();
            match r {
                Ok(catalog) => s.nav.set_catalog(&id, catalog),
                Err(e) => {
                    // A failed discovery must not leave the root visually open
                    // with no content. The user can retry by clicking it.
                    s.nav.open.remove(&navigator::Key::connection(&id));
                    navigator::update_ui(ui, &s.nav, &s.w);
                    return Err(e);
                }
            }
        }
        Event::Tables(r, database) => {
            let id = ui.get_selected().to_string();
            match r {
                Ok(tables) => s.nav.store_tables(&id, &database, tables),
                Err(e) => {
                    s.nav.open.remove(&navigator::Key::Database {
                        profile: id.clone(),
                        database,
                    });
                    navigator::update_ui(ui, &s.nav, &s.w);
                    return Err(e);
                }
            }
        }
        Event::Disconnected(r) => {
            r?;
            let id = ui.get_selected().to_string();
            s.nav.clear(&id);
            s.nav.selected = Some(navigator::Key::connection(&id));
            ui.set_connection_state("disconnected".into());
            ui.set_object_path("".into());
            reset_grid(ui, s);
            s.result = ResultSet::default();
            show_result(ui, s);
        }
        Event::Tx(r) => {
            let info = r?;
            ui.set_tx_state(info.state.into());
        }
        Event::Tested(r) => {
            r?;
            ui.set_status(ss(if ui.get_es() { "Conexión correcta. Cambios sin guardar." } else { "Connected successfully. Changes not saved." }));
            return Ok(());
        }
        Event::Saved(r, p, secret) => {
            r?;
            let id = text(&p, "id").to_owned();
            let mut w = s.w.clone();
            if let Some(row) = w["profiles"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|v| text(v, "id") == id)
            {
                *row = p;
            } else {
                w["profiles"].as_array_mut().unwrap().push(p);
            }
            s.write(w)?;
            s.secrets.insert(id.clone(), secret);
            s.nav.clear(&id);
            if ui.get_selected().as_str() == id {
                ui.set_selected("".into());
            }
            ui.set_p_password("".into());
            ui.set_ssh_password("".into());
            refresh(ui, s);
            select(ui, s, &id);
        }
        Event::Deleted(r, id) => {
            r?;
            let mut w = s.w.clone();
            w["profiles"]
                .as_array_mut()
                .unwrap()
                .retain(|v| text(v, "id") != id);
            s.write(w)?;
            s.secrets.remove(&id);
            ui.set_panel("query".into());
            ui.set_p_password("".into());
            ui.set_ssh_password("".into());
            s.nav.clear(&id);
            if ui.get_selected().as_str() == id {
                select(ui, s, "");
            }
            refresh(ui, s);
        }
    }
    navigator::update_ui(ui, &s.nav, &s.w);
    ui.set_status(if ui.get_es() {
        "Listo".into()
    } else {
        "Ready".into()
    });
    Ok(())
}
fn dispatch(
    ui: &AppWindow,
    s: &mut State,
    rt: &Arc<tokio::runtime::Runtime>,
    sessions: &Arc<sessions::Sessions>,
    inbox: &Inbox,
    cmd: &str,
    arg: &str,
    confirmed: bool,
) -> Result<(), String> {
    if cmd == "result" {
        return event(ui, s, inbox);
    }
    if cmd == "session-states" {
        if !ui.get_busy() && ui.get_ready() {
            if let Ok(states) = serde_json::from_str::<HashMap<String, String>>(arg) {
                if s.nav.states != states {
                    s.nav.states = states;
                    ui.set_connection_state(ss(s.nav.status(ui.get_selected().as_str())));
                    navigator::update_ui(ui, &s.nav, &s.w);
                }
            }
        }
        return Ok(());
    }
    if ui.get_busy() || !ui.get_ready() {
        return Ok(());
    }
    if cmd == "cancel" {
        s.pending = None;
        ui.set_confirming(false);
        return Ok(());
    }
    if cmd == "confirm" {
        ui.set_confirming(false);
        if let Some((c, a)) = s.pending.take() {
            return dispatch(ui, s, rt, sessions, inbox, &c, &a, true);
        }
        return Ok(());
    }
    let id = ui.get_selected().to_string();
    if ui.get_panel()=="profile" && !matches!(cmd, "profile-save"|"profile-test"|"profile-cancel"|"profile-delete"|"engine"|"sqlite-file"|"filter"|"theme") {
        return Err("Guarda o cancela primero / Save or cancel first".into());
    }
    let navigation = matches!(
        cmd,
        "tree"
            | "tree-open"
            | "open-table"
            | "grid-refresh"
            | "grid-page"
            | "grid-sort"
            | "grid-filter"
            | "grid-clear-filter"
            | "run"
            | "connect"
            | "disconnect"
            | "objects"
            | "load-database"
            | "new"
            | "edit"
            | "profile-save"
            | "profile-delete"
            | "transaction"
            | "open-sql"
            | "load-history"
            | "load-favorite"
    );
    if navigation
        && (ui.get_editing_cell()
            || s.grid
                .as_ref()
                .is_some_and(|g| g.count() > 0 || g.uncertain))
    {
        return Err(if ui.get_es() {
            "Guarda o descarta los cambios antes de continuar."
        } else {
            "Save or discard your grid changes first."
        }
        .into());
    }
    if ui.get_editing_cell()
        && matches!(
            cmd,
            "page" | "col" | "grid-add" | "grid-duplicate" | "grid-delete" | "grid-save" | "export"
        )
    {
        return Err("Apply or cancel the current cell edit first".into());
    }
    let needs_confirmation = matches!(
        cmd,
        "profile-delete" | "transaction" | "grid-save" | "grid-discard"
    ) || cmd == "run"
        && s.profile(&id).is_some_and(|p| {
            transactions::classify(ui.get_sql().as_str(), text(p, "engine"))
                != transactions::Kind::Read
        });
    if needs_confirmation && !confirmed {
        s.pending = Some((cmd.into(), arg.into()));
        ui.set_confirm_text(ss(if cmd=="profile-delete" {
            if ui.get_es() {"¿Eliminar este perfil y sus credenciales guardadas?"} else {"Delete this profile and its saved credentials?"}
        }else if cmd=="grid-save" {
            if ui.get_es() {"Guardar los cambios pendientes en una única transacción. ¿Continuar?"}else{"Save staged changes in one transaction. Continue?"}
        }else if cmd=="grid-discard"{
            if ui.get_es(){"Descartar los cambios locales. Si el guardado fue incierto, comprueba los datos antes de volver a editar."}else{"Discard local edits. If the save outcome was uncertain, verify the database before editing again."}
        }else if cmd == "run" {
            "This SQL may modify data or schema. Review the statement before continuing."
        } else {
            "This action changes the connection or transaction state. Continue?"
        }));
        ui.set_confirming(true);
        return Ok(());
    }
    match cmd {
        "filter" => navigator::update_ui(ui, &s.nav, &s.w),
        "tree" | "tree-open" => {
            let key = navigator::Key::decode(arg)?;
            let target = key.profile().to_owned();
            if s.profile(&target).is_none() || !s.nav.valid(&key) {
                return Ok(());
            }
            if target != id && ui.get_tx_state() != "none" {
                return Err("Resolve transaction before switching connections".into());
            }
            if target != id {
                select(ui, s, &target);
            }
            s.nav.selected = Some(key.clone());
            match &key {
                navigator::Key::Connection { .. } => {
                    // A click opens a disconnected connection and retrieves metadata.
                    // Double-click events are ignored for branches to avoid toggling twice.
                    if cmd == "tree-open" {
                        return Ok(());
                    }
                    if s.nav.toggle(&key) && !s.nav.catalogs.contains_key(&target) {
                        navigator::update_ui(ui, &s.nav, &s.w);
                        return dispatch(ui, s, rt, sessions, inbox, "connect", "", false);
                    }
                }
                navigator::Key::Database { database, .. } => {
                    if cmd == "tree-open" {
                        return Ok(());
                    }
                    if s.nav.toggle(&key) && !s.nav.database_loaded(&target, database) {
                        navigator::update_ui(ui, &s.nav, &s.w);
                        return dispatch(
                            ui,
                            s,
                            rt,
                            sessions,
                            inbox,
                            "load-database",
                            database,
                            false,
                        );
                    }
                }
                navigator::Key::Schema { .. } => {
                    if cmd == "tree" {
                        s.nav.toggle(&key);
                    }
                }
                navigator::Key::Object {
                    database,
                    schema,
                    name,
                    ..
                } => {
                    if s.grid
                        .as_ref()
                        .is_some_and(|g| grid::Target::from_key(&key).as_ref() != Some(&g.target))
                    {
                        reset_grid(ui, s);
                        s.result = ResultSet::default();
                        show_result(ui, s);
                    }
                    let p = s.profile(&target).ok_or("Select a connection")?;
                    let engine = text(p, "engine");
                    ui.set_object_path(
                        [database.as_str(), schema.as_str(), name.as_str()]
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join("  ›  ")
                            .into(),
                    );
                    ui.set_sql(navigator::preview_sql(engine, database, schema, name).into());
                    ui.set_panel("query".into());
                    navigator::update_ui(ui, &s.nav, &s.w);
                    if cmd == "tree-open" {
                        return dispatch(
                            ui,
                            s,
                            rt,
                            sessions,
                            inbox,
                            "open-table",
                            &key.encode(),
                            false,
                        );
                    }
                }
                navigator::Key::Notice { .. } => {}
            }
            navigator::update_ui(ui, &s.nav, &s.w);
        }
        "open-table" | "grid-refresh" | "grid-page" | "grid-sort" | "grid-filter"
        | "grid-clear-filter" | "grid-save" => {
            if ui.get_tx_state() != "none" {
                return Err("Resolve the manual transaction before using the table editor".into());
            }
            let v = s.profile(&id).ok_or("Select a connection")?;
            let p: Profile = serde_json::from_value(v.clone()).map_err(err)?;
            let use_saved = flag(v, "remember");
            let secret_for = || Secrets {
                password: s
                    .secrets
                    .get(&id)
                    .map(|s| s.password.clone())
                    .unwrap_or_default(),
                ssh_password: s
                    .secrets
                    .get(&id)
                    .map(|s| s.ssh_password.clone())
                    .unwrap_or_default(),
            };
            let secret = secret_for();
            let reload_secret = secret_for();
            if cmd == "open-table" {
                ui.set_filter_text("".into());
            }
            let target = if cmd == "open-table" {
                let key = navigator::Key::decode(arg)?;
                if !s.nav.valid(&key) || key.profile() != id {
                    return Err("Invalid table selection".into());
                }
                grid::Target::from_key(&key).ok_or("Select a table")?
            } else {
                s.grid.as_ref().ok_or("Open a table first")?.target.clone()
            };
            let mut view = if cmd == "open-table" {
                grid::View::default()
            } else {
                s.grid.as_ref().ok_or("Open a table first")?.view.clone()
            };
            if cmd == "grid-sort" {
                let col = arg.parse::<usize>().map_err(err)?;
                let name = s
                    .result
                    .columns
                    .get(col)
                    .ok_or("Invalid sort column")?
                    .clone();
                view.sort = match view.sort {
                    Some((old, false)) if old == name => Some((name, true)),
                    Some((old, true)) if old == name => None,
                    _ => Some((name, false)),
                };
            } else if cmd == "grid-filter" {
                let col = s.selection.ok_or("Select a column by clicking a cell")?.1;
                let name = s
                    .result
                    .columns
                    .get(col)
                    .ok_or("Invalid filter column")?
                    .clone();
                view.filter = Some((
                    name,
                    if arg == "null" {
                        grid::Value::Null
                    } else {
                        grid::Value::Text(ui.get_filter_text().to_string())
                    },
                ));
            } else if cmd == "grid-clear-filter" {
                view.filter = None;
                ui.set_filter_text("".into());
            }
            let offset = if matches!(
                cmd,
                "open-table" | "grid-sort" | "grid-filter" | "grid-clear-filter"
            ) {
                0
            } else {
                let g = s.grid.as_ref().unwrap();
                if cmd == "grid-page" {
                    if arg == "prev" {
                        g.offset.saturating_sub(grid::PAGE)
                    } else if g.has_next {
                        g.offset + grid::PAGE
                    } else {
                        g.offset
                    }
                } else {
                    g.offset
                }
            };
            let weak = ui.as_weak();
            let inbox = inbox.clone();
            let batch = if cmd == "grid-save" {
                let g = s.grid.as_ref().unwrap();
                if g.count() == 0 {
                    return Ok(());
                }
                Some((g.clone(), g.statements(&s.result, &p.engine)?))
            } else {
                None
            };
            ui.set_busy(true);
            rt.spawn(async move {
                let e = if let Some((g, sql)) = batch {
                    let outcome = grid::save(&p, secret, use_saved, &g, sql).await;
                    let loaded = if matches!(outcome, grid::Outcome::Committed) {
                        Some(
                            grid::load_view(&p, reload_secret, use_saved, target, offset, view)
                                .await,
                        )
                    } else {
                        None
                    };
                    Event::GridSaved(outcome, loaded)
                } else {
                    Event::Table(grid::load_view(&p, secret, use_saved, target, offset, view).await)
                };
                send(weak, inbox, e, None);
            });
        }
        "cell-select" | "cell-edit" => {
            let (row, col) = arg.split_once(':').ok_or("Invalid cell")?;
            let row = row.parse::<usize>().map_err(err)?;
            let col = col.parse::<usize>().map_err(err)?;
            if ui.get_editing_cell() {
                return Ok(());
            }
            if row
                >= s.grid
                    .as_ref()
                    .map(|g| g.total(&s.result))
                    .unwrap_or(s.result.rows.len())
                || col >= s.result.columns.len()
            {
                return Ok(());
            }
            s.selection = Some((row, col));
            if cmd == "cell-edit" {
                let engine = s.profile(&id).map(|p| text(p, "engine")).unwrap_or("");
                if let Some(g) = s
                    .grid
                    .as_ref()
                    .filter(|g| g.editable(&s.result, row, col, engine))
                {
                    let v = g.value(&s.result, row, col).unwrap();
                    ui.set_edit_text(if let grid::Value::Text(v) = v {
                        v.into()
                    } else {
                        "".into()
                    });
                    ui.set_editing_cell(true);
                }
            }
            ui.set_selected_row(row as i32);
            ui.set_selected_col(col as i32);
            ui.set_selected_column_name(ss(&s.result.columns[col]));
            ui.set_can_null(
                s.grid
                    .as_ref()
                    .and_then(|g| g.meta.columns.get(col))
                    .is_some_and(|c| c.nullable && c.pk == 0),
            );
            ui.set_can_default(row >= s.result.rows.len());
        }
        "cell-accept" | "cell-null" | "cell-default" | "cell-cancel" => {
            if cmd == "cell-cancel" {
                ui.set_editing_cell(false);
                return Ok(());
            }
            if !ui.get_editing_cell() {
                return Ok(());
            }
            let (row, col) = s.selection.ok_or("Select a cell")?;
            let engine = s
                .profile(&id)
                .map(|p| text(p, "engine").to_string())
                .unwrap_or_default();
            let g = s.grid.as_mut().ok_or("Open a table")?;
            let v = match cmd {
                "cell-null" => grid::Value::Null,
                "cell-default" => grid::Value::Default,
                _ => grid::Value::Text(ui.get_edit_text().to_string()),
            };
            g.set(&s.result, row, col, &engine, v)?;
            ui.set_editing_cell(false);
            show_result(ui, s);
        }
        "grid-add" | "grid-duplicate" | "grid-delete" => {
            let engine = s
                .profile(&id)
                .map(|p| text(p, "engine").to_string())
                .unwrap_or_default();
            let g = s.grid.as_mut().ok_or("Open a table first")?;
            let row = match cmd {
                "grid-add" => s.result.rows.len() + g.add()?,
                "grid-duplicate" => {
                    s.result.rows.len()
                        + g.duplicate(&s.result, s.selection.ok_or("Select a row")?.0, &engine)?
                }
                _ => {
                    let row = s.selection.ok_or("Select a row")?.0;
                    g.delete(&s.result, row, &engine)?;
                    row.min(g.total(&s.result).saturating_sub(1))
                }
            };
            s.selection = Some((row, 0));
            s.page = row / ROWS;
            s.col = 0;
            show_result(ui, s);
        }
        "grid-discard" => {
            ui.set_editing_cell(false);
            if s.grid.as_ref().is_some_and(|g| g.uncertain) {
                reset_grid(ui, s);
                s.result = ResultSet::default();
            } else if let Some(g) = s.grid.as_mut() {
                g.clear();
            }
            s.selection = None;
            show_result(ui, s);
        }
        "copy-cell" => {
            let (row, col) = s.selection.ok_or("Select a cell")?;
            let value = s
                .grid
                .as_ref()
                .and_then(|g| g.value(&s.result, row, col))
                .or_else(|| s.result.rows.get(row)?.get(col).map(grid::Value::from))
                .ok_or("Cell not found")?;
            if s.clipboard.is_none() {
                s.clipboard = Some(arboard::Clipboard::new().map_err(err)?);
            }
            s.clipboard
                .as_mut()
                .unwrap()
                .set_text(value.display())
                .map_err(err)?;
            ui.set_status(if ui.get_es() {
                "Celda copiada".into()
            } else {
                "Cell copied".into()
            });
        }
        "new" => {
            if ui.get_tx_state() != "none" {
                return Err("Resolve transaction first".into());
            }
            edit(ui, None)
        }
        "edit" => {
            if ui.get_tx_state() != "none" {
                return Err("Resolve transaction first".into());
            }
            let target = if arg.is_empty() { id } else { navigator::Key::decode(arg)?.profile().to_owned() };
            let profile = s.profile(&target).ok_or("Select a connection")?;
            edit(ui, Some(profile))
        }
        "profile-cancel" => {
            ui.set_p_password("".into());
            ui.set_ssh_password("".into());
            ui.set_panel("query".into());
        }
        "engine" => {
            ui.set_p_port(
                match ui.get_p_engine().as_str() {
                    "postgres" => "5432",
                    "mysql" | "mariadb" => "3306",
                    "mssql" => "1433",
                    _ => "0",
                }
                .into(),
            );
        }
        "sqlite-file" => {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("SQLite", &["db", "sqlite", "sqlite3"])
                .pick_file()
            {
                ui.set_p_db(p.to_string_lossy().as_ref().into());
            }
        }
        "theme" | "language" => {
            let mut w = s.w.clone();
            if cmd == "theme" {
                ui.set_dark(!ui.get_dark());
                w["theme"] = json!(if ui.get_dark() { "dark" } else { "light" });
            } else {
                ui.set_es(!ui.get_es());
                w["language"] = json!(if ui.get_es() { "es" } else { "en" });
            }
            s.write(w)?;
            navigator::update_ui(ui, &s.nav, &s.w);
            show_result(ui, s);
        }
        "profile-save" | "profile-test" => {
            let (p, secret) = draft(ui, s)?;
            let id = text(&p, "id").to_owned();
            let remember = flag(&p, "remember");
            let old_remember = s.profile(&id).is_some_and(|v| flag(v, "remember"));
            let reuse = old_remember && s.profile(&id).is_some_and(|old| same_target(old, &p));
            let testing = cmd == "profile-test";
            let profile: Profile = serde_json::from_value(p.clone()).map_err(err)?;
            if testing && profile.engine == "sqlite" && !Path::new(&profile.database).is_file() {
                return Err("Elige un archivo existente / Choose an existing file".into());
            }
            let sessions = sessions.clone();
            let weak = ui.as_weak();
            let inbox = inbox.clone();
            ui.set_busy(true);
            ui.set_status("".into());
            rt.spawn(async move {
                let secret = match fill(id.clone(), secret, reuse).await {
                    Ok(v) => v,
                    Err(e) => return send(weak, inbox, Event::Tested(Err(e)), None),
                };
                if testing {
                    let result = sessions::Sessions::new().reconnect(profile, secret, false, 15).await;
                    send(weak, inbox, Event::Tested(result), None);
                    return;
                }
                let result = async {
                    sessions.disconnect(&id).await?;
                    if old_remember && (!remember || !reuse) { forget_secrets(id.clone()).await?; }
                    if remember {
                        remember_secrets(id, Secrets {
                            password: secret.password.clone(),
                            ssh_password: secret.ssh_password.clone(),
                        }).await?;
                    }
                    Ok(())
                }.await;
                send(weak, inbox, Event::Saved(result, p, secret), None);
            });
        }
        "profile-delete" => {
            let id = ui.get_profile_id().to_string();
            let remember = s.profile(&id).is_some_and(|v| flag(v, "remember"));
            let sessions = sessions.clone();
            let weak = ui.as_weak();
            let inbox = inbox.clone();
            ui.set_busy(true);
            rt.spawn(async move {
                let result = async {
                    sessions.disconnect(&id).await?;
                    if remember {
                        forget_secrets(id.clone()).await?
                    }
                    Ok(())
                }
                .await;
                send(weak, inbox, Event::Deleted(result, id), None);
            });
        }
        "page" => {
            s.page = if arg == "prev" {
                s.page.saturating_sub(1)
            } else {
                s.page + 1
            };
            show_result(ui, s);
        }
        "col" => {
            s.col = if arg == "prev" {
                s.col.saturating_sub(1)
            } else {
                s.col + 1
            };
            show_result(ui, s);
        }
        "open-sql" => {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("SQL", &["sql"])
                .pick_file()
            {
                if std::fs::metadata(&path).map_err(err)?.len() > 4 * 1024 * 1024 {
                    return Err("SQL file is larger than 4 MB".into());
                }
                let sql = std::fs::read_to_string(path).map_err(err)?;
                ui.set_sql(sql.trim_start_matches('\u{feff}').into());
            }
        }
        "save-sql" => {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("query.sql")
                .add_filter("SQL", &["sql"])
                .save_file()
            {
                atomic(&path, ui.get_sql().as_str())?;
            }
        }
        "copy-row" => {
            let (row, _) = s.selection.ok_or("Select a row")?;
            let values = (0..s.result.columns.len())
                .map(|col| {
                    s.grid
                        .as_ref()
                        .and_then(|g| g.value(&s.result, row, col))
                        .or_else(|| s.result.rows.get(row)?.get(col).map(grid::Value::from))
                        .map(|v| v.display().to_owned())
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>();
            let mut writer = csv::WriterBuilder::new()
                .delimiter(b'\t')
                .from_writer(Vec::new());
            writer.write_record(values).map_err(err)?;
            let tsv = String::from_utf8(writer.into_inner().map_err(err)?).map_err(err)?;
            if s.clipboard.is_none() {
                s.clipboard = Some(arboard::Clipboard::new().map_err(err)?);
            }
            s.clipboard.as_mut().unwrap().set_text(tsv).map_err(err)?;
            ui.set_status(if ui.get_es() {
                "Fila copiada".into()
            } else {
                "Row copied".into()
            });
        }
        "favorite" => {
            let mut w = s.w.clone();
            if !w["favorites"].is_array() {
                w["favorites"] = json!([])
            }
            w["favorites"].as_array_mut().unwrap().push(json!({"id":uuid::Uuid::new_v4().to_string(),"profileId":id,"name":ui.get_favorite_name().as_str(),"sql":ui.get_sql().as_str()}));
            s.write(w)?;
            ui.set_favorite_name("".into());
            refresh(ui, s);
        }
        "load-favorite" | "load-history" => {
            let i = arg.parse::<usize>().map_err(err)?;
            let key = if cmd == "load-favorite" {
                "favorites"
            } else {
                "history"
            };
            if let Some(v) = s.w[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|v| text(v, "profileId") == id)
                .nth(i)
            {
                ui.set_sql(ss(text(v, "sql")));
                ui.set_panel("query".into());
            }
        }
        "export" => {
            if s.grid
                .as_ref()
                .is_some_and(|g| g.count() > 0 || g.uncertain)
            {
                return Err("Save or discard changes before exporting".into());
            }
            if let Some(p) = rfd::FileDialog::new()
                .set_file_name(if arg == "csv" {
                    "results.csv"
                } else {
                    "results.json"
                })
                .save_file()
            {
                let out = if arg == "csv" {
                    let mut w = csv::Writer::from_writer(vec![]);
                    w.write_record(&s.result.columns).map_err(err)?;
                    for row in &s.result.rows {
                        w.write_record(row.iter().map(|c| c.as_deref().unwrap_or("")))
                            .map_err(err)?;
                    }
                    String::from_utf8(w.into_inner().map_err(err)?).map_err(err)?
                } else {
                    serde_json::to_string_pretty(&s.result).map_err(err)?
                };
                atomic(&p, &out)?;
            }
        }
        "run" | "objects" | "load-database" | "connect" | "disconnect" | "transaction" => {
            if cmd == "objects" {
                // Refresh the currently selected database without discarding other branches.
                if let Some(db) = s
                    .nav
                    .selected
                    .as_ref()
                    .filter(|k| k.profile() == id)
                    .and_then(|k| k.database())
                    .map(str::to_owned)
                {
                    return dispatch(ui, s, rt, sessions, inbox, "load-database", &db, false);
                }
            }
            if matches!(cmd, "run" | "connect" | "disconnect" | "transaction") {
                reset_grid(ui, s);
                show_result(ui, s);
            }
            let v = s.profile(&id).ok_or("Select a connection")?;
            let p: Profile = serde_json::from_value(v.clone()).map_err(err)?;
            let use_saved = flag(v, "remember");
            let secret = s.secrets.get(&id);
            let secret = Secrets {
                password: secret.map(|x| x.password.clone()).unwrap_or_default(),
                ssh_password: secret.map(|x| x.ssh_password.clone()).unwrap_or_default(),
            };
            let sql = ui.get_sql().to_string();
            if matches!(cmd, "connect" | "objects") && ui.get_tx_state() != "none" {
                return Err(
                    "Resolve transaction before reconnecting or refreshing the explorer".into(),
                );
            }
            if cmd == "load-database"
                && !s
                    .nav
                    .catalogs
                    .get(&id)
                    .is_some_and(|c| c.databases.contains_key(arg))
            {
                return Err("Database not found in the explorer".into());
            }
            if matches!(cmd, "connect" | "objects") {
                s.nav.clear(&id);
                s.nav.selected = Some(navigator::Key::connection(&id));
                s.nav.open.insert(navigator::Key::connection(&id));
                s.nav.states.insert(id.clone(), "busy".into());
                ui.set_connection_state("busy".into());
                ui.set_object_path("".into());
                navigator::update_ui(ui, &s.nav, &s.w);
            }
            if cmd == "run"
                && p.read_only
                && transactions::classify(&sql, &p.engine) != transactions::Kind::Read
            {
                return Err(
                    "This connection is read-only. Only recognized read statements are accepted."
                        .into(),
                );
            }
            if cmd == "run" && transactions::raw_control(&sql) {
                return Err("Use the transaction buttons for BEGIN, COMMIT and ROLLBACK".into());
            }
            let sessions = sessions.clone();
            let weak = ui.as_weak();
            let inbox = inbox.clone();
            let cmd = cmd.to_owned();
            let arg = arg.to_owned();
            ui.set_busy(true);
            rt.spawn(async move {
                let e = match cmd.as_str() {
                    "connect" | "objects" => Event::Catalog(
                        navigator::connect_catalog(
                            &sessions,
                            p,
                            secret,
                            use_saved,
                            cmd == "connect",
                        )
                        .await,
                    ),
                    "load-database" => Event::Tables(
                        navigator::load_tables(&sessions, p, secret, use_saved, &arg).await,
                        arg.clone(),
                    ),
                    "disconnect" => Event::Disconnected(sessions.disconnect(&id).await),
                    "transaction" => Event::Tx(
                        sessions
                            .transaction(p, secret, use_saved, &arg, 20, 60)
                            .await,
                    ),
                    _ => {
                        let start = std::time::Instant::now();
                        let result = sessions
                            .query(p, secret, use_saved, &sql, 1000, 20, 60, true)
                            .await
                            .map(|mut r| {
                                r.elapsed_ms = start.elapsed().as_millis();
                                r
                            });
                        Event::Result(result, sql)
                    }
                };
                let status = sessions
                    .status()
                    .await
                    .remove(&id)
                    .unwrap_or_else(|| "disconnected".into());
                let tx = sessions
                    .transaction_status()
                    .await
                    .remove(&id)
                    .map(|t| t.state)
                    .unwrap_or_else(|| "none".into());
                send(weak, inbox, e, Some((status, tx)));
            });
        }
        _ => {}
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .select()?;
    let ui = AppWindow::new()?;
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    let root = dirs::data_dir()
        .ok_or("No data directory")?
        .join("com.dabase.desktop");
    std::fs::create_dir_all(&root)?;
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(root.join("native.lock"))?;
    lock.try_lock_exclusive()
        .map_err(|_| "DadoDatabase already running")?;
    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?,
    );
    let w = rt.block_on(load(&root))?;
    ui.set_es(
        text(&w, "language") == "es" || std::env::var("LANG").unwrap_or_default().starts_with("es"),
    );
    ui.set_dark(text(&w, "theme") != "light");
    let state = Rc::new(RefCell::new(State {
        root: root.clone(),
        w,
        secrets: HashMap::new(),
        result: ResultSet::default(),
        page: 0,
        col: 0,
        pending: None,
        nav: navigator::Navigator::default(),
        grid: None,
        selection: None,
        clipboard: None,
    }));
    refresh(&ui, &state.borrow());
    ui.set_ready(true);
    suite_native::attach(&ui, rt.clone(), root, "DadoDatabase", 2);
    let sessions = Arc::new(sessions::Sessions::new());
    let reap = sessions.clone();
    let status_weak = ui.as_weak();
    rt.spawn(async move {
        let mut timer = tokio::time::interval(Duration::from_secs(10));
        loop {
            timer.tick().await;
            reap.reap().await;
            if let Ok(states) = serde_json::to_string(&reap.status().await) {
                let _ = status_weak.upgrade_in_event_loop(move |ui| {
                    ui.invoke_command("session-states".into(), states.into())
                });
            }
        }
    });
    let inbox = Arc::new(Mutex::new(None));
    let weak = ui.as_weak();
    let s = state.clone();
    let r = rt.clone();
    let registry = sessions.clone();
    ui.on_command(move |cmd, arg| {
        if let Some(ui) = weak.upgrade() {
            if let Err(e) = dispatch(
                &ui,
                &mut s.borrow_mut(),
                &r,
                &registry,
                &inbox,
                cmd.as_str(),
                arg.as_str(),
                false,
            ) {
                ui.set_status(e.into());
            }
        }
    });
    let weak = ui.as_weak();
    ui.window().on_close_requested(move || {
        if let Some(ui) = weak.upgrade() {
            if ui.get_busy()
                || ui.get_tx_state() != "none"
                || ui.get_grid_pending() > 0
                || ui.get_editing_cell()
                || ui.get_grid_uncertain()
            {
                ui.set_status(
                    "Save/discard edits or resolve the transaction before closing.".into(),
                );
                return slint::CloseRequestResponse::KeepWindowShown;
            }
        }
        slint::CloseRequestResponse::HideWindow
    });
    ui.run()?;
    drop(lock);
    Ok(())
}

#[cfg(test)]
mod ui_preview;

#[cfg(test)]
mod migration_tests {
    use super::*;
    #[tokio::test]
    async fn legacy_workspace_is_copied_not_changed() {
        let dir = tempfile::tempdir().unwrap();
        let opts = SqliteConnectOptions::new()
            .filename(dir.path().join("dabase.sqlite"))
            .create_if_missing(true);
        let mut c = SqliteConnection::connect_with(&opts).await.unwrap();
        sqlx::query("CREATE TABLE workspace(id INTEGER PRIMARY KEY,data TEXT NOT NULL)")
            .execute(&mut c)
            .await
            .unwrap();
        let initial = json!({"profiles":[],"favorites":[{"name":"Fictional","sql":"SELECT 1"}],"history":[],"theme":"light","extra":"preserved"});
        sqlx::query("INSERT INTO workspace VALUES(1,?)")
            .bind(initial.to_string())
            .execute(&mut c)
            .await
            .unwrap();
        let value = load(dir.path()).await.unwrap();
        assert_eq!(value, initial);
        let mut changed = value.clone();
        changed["theme"] = json!("dark");
        atomic(
            &dir.path().join("workspace-native.json"),
            &changed.to_string(),
        )
        .unwrap();
        let original: String = sqlx::query_scalar("SELECT data FROM workspace WHERE id=1")
            .fetch_one(&mut c)
            .await
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(&original).unwrap(), initial);
    }
}
