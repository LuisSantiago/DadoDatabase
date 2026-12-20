#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[path = "../../src-tauri/src/athena.rs"]
mod athena;
#[path = "../../src-tauri/src/db.rs"]
mod db;
#[path = "../../src-tauri/src/feedback.rs"]
mod feedback;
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
const ROWS: usize = 80;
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
fn show_result(ui: &AppWindow, s: &mut State) {
    let r = &s.result;
    let n = r.rows.len();
    let c = r.columns.len();
    s.page = s.page.min(n.saturating_sub(1) / ROWS);
    s.col = s.col.min(c.saturating_sub(1) / COLS);
    let offset = s.page * ROWS;
    let column = s.col * COLS;
    ui.set_columns(model(
        r.columns
            .iter()
            .skip(column)
            .take(COLS)
            .map(|v| ss(v))
            .collect(),
    ));
    ui.set_rows(model(
        r.rows
            .iter()
            .skip(offset)
            .take(ROWS)
            .map(|row| GridRow {
                cells: model(
                    row.iter()
                        .skip(column)
                        .take(COLS)
                        .map(|v| ss(v.as_deref().unwrap_or("NULL")))
                        .collect(),
                ),
            })
            .collect(),
    ));
    ui.set_result_info(
        format!(
            "{n} rows · {} affected · {} ms{}",
            r.affected,
            r.elapsed_ms,
            if r.truncated { " · truncated" } else { "" }
        )
        .into(),
    );
    ui.set_page_info(
        format!(
            "{}–{} / {n}",
            if n == 0 { 0 } else { offset + 1 },
            (offset + ROWS).min(n)
        )
        .into(),
    );
    ui.set_previous(s.page > 0);
    ui.set_next(offset + ROWS < n);
    ui.set_previous_col(s.col > 0);
    ui.set_next_col(column + COLS < c);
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
    if aws.is_object() {
        ui.set_aws_region(ss(text(aws, "region")));
        ui.set_aws_profile(ss(text(aws, "profile")));
        ui.set_aws_catalog(ss(text(aws, "catalog")));
        ui.set_aws_workgroup(ss(text(aws, "workgroup")));
        ui.set_aws_output(ss(text(aws, "output")));
    }
    ui.set_panel("profile".into());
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
    p["name"] = json!(ui.get_p_name().as_str());
    p["engine"] = json!(ui.get_p_engine().as_str());
    p["host"] = json!(ui.get_p_host().as_str());
    p["port"] = json!(ui.get_p_port().parse::<u16>().map_err(|_| "Invalid port")?);
    p["database"] = json!(ui.get_p_db().as_str());
    p["user"] = json!(ui.get_p_user().as_str());
    p["tls"] = json!(ui.get_p_tls());
    p["readOnly"] = json!(ui.get_p_readonly());
    p["production"] = json!(ui.get_p_production());
    p["remember"] = json!(ui.get_p_remember());
    p["ssh"] = if ui.get_p_ssh() && !matches!(ui.get_p_engine().as_str(), "sqlite" | "athena") {
        json!({"host":ui.get_ssh_host().as_str(),"port":ui.get_ssh_port().parse::<u16>().map_err(|_|"Invalid SSH port")?,"user":ui.get_ssh_user().as_str(),"auth":ui.get_ssh_auth().as_str(),"keyPath":ui.get_ssh_key().as_str(),"knownHosts":ui.get_ssh_known().as_str()})
    } else {
        Value::Null
    };
    if ui.get_p_engine() == "athena" {
        p["aws"] = json!({"region":ui.get_aws_region().as_str(),"profile":ui.get_aws_profile().as_str(),"catalog":ui.get_aws_catalog().as_str(),"workgroup":ui.get_aws_workgroup().as_str(),"output":ui.get_aws_output().as_str()})
    }
    let _: Profile = serde_json::from_value(p.clone()).map_err(err)?;
    let secrets = Secrets {
        password: ui.get_p_password().to_string(),
        ssh_password: ui.get_ssh_password().to_string(),
    };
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
    s.result = ResultSet::default();
    s.page = 0;
    s.col = 0;
    show_result(ui, s);
    ui.set_panel("query".into());
    navigator::update_ui(ui, &s.nav, &s.w);
}
enum Event {
    Result(Result<ResultSet, String>, String),
    Catalog(Result<navigator::Catalog, String>),
    Tables(Result<navigator::Tables, String>, String),
    Disconnected(Result<(), String>),
    Tx(Result<transactions::Info, String>),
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
        Event::Result(r, sql) => {
            let r = r?;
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
        }
        Event::Tx(r) => {
            let info = r?;
            ui.set_tx_state(info.state.into());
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
    let needs_confirmation = matches!(cmd, "profile-delete" | "transaction")
        || cmd == "run"
            && s.profile(&id).is_some_and(|p| {
                transactions::classify(ui.get_sql().as_str(), text(p, "engine"))
                    != transactions::Kind::Read
            });
    if needs_confirmation && !confirmed {
        s.pending = Some((cmd.into(), arg.into()));
        ui.set_confirm_text(ss(if cmd == "run" {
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
                        return dispatch(ui, s, rt, sessions, inbox, "run", "", false);
                    }
                }
                navigator::Key::Notice { .. } => {}
            }
            navigator::update_ui(ui, &s.nav, &s.w);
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
            edit(ui, s.profile(&id))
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
        }
        "profile-save" => {
            let (p, secret) = draft(ui, s)?;
            let id = text(&p, "id").to_owned();
            let remember = flag(&p, "remember");
            let old_remember = s.profile(&id).is_some_and(|v| flag(v, "remember"));
            let k = Secrets {
                password: secret.password.clone(),
                ssh_password: secret.ssh_password.clone(),
            };
            let sessions = sessions.clone();
            let weak = ui.as_weak();
            let inbox = inbox.clone();
            ui.set_busy(true);
            rt.spawn(async move {
                let result = async {
                    sessions.disconnect(&id).await?;
                    if remember {
                        remember_secrets(id, k).await?
                    } else if old_remember {
                        forget_secrets(id).await?
                    }
                    Ok(())
                }
                .await;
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
            if let Some(v) = s.w[key].get(i) {
                ui.set_sql(ss(text(v, "sql")));
                ui.set_panel("query".into());
            }
        }
        "export" => {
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
            if ui.get_busy() || ui.get_tx_state() != "none" {
                ui.set_status(
                    "Finish the operation or resolve the transaction before closing.".into(),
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
