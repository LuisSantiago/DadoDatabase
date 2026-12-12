#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod db;
mod tunnel;
use serde::{Deserialize, Serialize};
use sqlx::{Connection, sqlite::{SqliteConnectOptions, SqliteConnection}};
use tauri::Manager;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String, pub name: String, pub engine: String,
    pub host: String, pub port: u16, pub database: String, pub user: String,
    pub tls: bool, pub read_only: bool, pub ssh: Option<Ssh>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ssh {
    pub host: String, pub port: u16, pub user: String,
    pub auth: String, pub key_path: String, pub known_hosts: String,
}
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Secrets { pub password: String, pub ssh_password: String }
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ResultSet { pub columns: Vec<String>, pub rows: Vec<Vec<Option<String>>>, pub affected: u64, pub truncated: bool, pub elapsed_ms: u128 }

fn err(e: impl std::fmt::Display) -> String { e.to_string() }
async fn store(app: &tauri::AppHandle) -> Result<SqliteConnection,String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    std::fs::create_dir_all(&dir).map_err(err)?;
    let opts = SqliteConnectOptions::new().filename(dir.join("dabase.sqlite")).create_if_missing(true);
    let mut conn = SqliteConnection::connect_with(&opts).await.map_err(err)?;
    sqlx::query("CREATE TABLE IF NOT EXISTS workspace (id INTEGER PRIMARY KEY, data TEXT NOT NULL)").execute(&mut conn).await.map_err(err)?;
    Ok(conn)
}
#[tauri::command]
async fn load_workspace(app: tauri::AppHandle) -> Result<Option<String>,String> {
    let mut conn=store(&app).await?;
    sqlx::query_scalar("SELECT data FROM workspace WHERE id=1").fetch_optional(&mut conn).await.map_err(err)
}
#[tauri::command]
async fn save_workspace(app: tauri::AppHandle, data: String) -> Result<(),String> {
    if data.len()>5_000_000 { return Err("Workspace demasiado grande".into()); }
    let mut conn=store(&app).await?;
    sqlx::query("INSERT INTO workspace (id,data) VALUES (1,?) ON CONFLICT(id) DO UPDATE SET data=excluded.data").bind(data).execute(&mut conn).await.map_err(err)?;
    Ok(())
}
fn entry(id:&str, kind:&str) -> Result<keyring::Entry,String> {
    if id.is_empty() || id.len()>100 { return Err("ID inválido".into()); }
    keyring::Entry::new("com.dabase.desktop", &format!("{id}:{kind}")).map_err(err)
}
#[tauri::command]
async fn remember_secrets(id:String, secrets:Secrets) -> Result<(),String> {
    tokio::task::spawn_blocking(move || {
        for (kind,secret) in [("sql",secrets.password),("ssh",secrets.ssh_password)] {
            if secret.is_empty() { continue; }
            entry(&id,kind)?.set_password(&secret).map_err(err)?;
        }
        Ok(())
    }).await.map_err(err)?
}
#[tauri::command]
async fn forget_secrets(id:String) -> Result<(),String> {
    tokio::task::spawn_blocking(move || {
        for kind in ["sql","ssh"] { match entry(&id,kind)?.delete_credential() { Ok(()) | Err(keyring::Error::NoEntry)=>{}, Err(e)=>return Err(err(e)) } }
        Ok(())
    }).await.map_err(err)?
}
async fn fill(id:String, mut s:Secrets, use_saved:bool) -> Result<Secrets,String> {
    if !use_saved { return Ok(s); }
    tokio::task::spawn_blocking(move || {
        for (kind, val) in [("sql",&mut s.password),("ssh",&mut s.ssh_password)] {
            if val.is_empty() { match entry(&id,kind)?.get_password() { Ok(v)=>*val=v,Err(keyring::Error::NoEntry)=>{},Err(e)=>return Err(err(e)) } }
        }
        Ok(s)
    }).await.map_err(err)?
}
#[tauri::command]
async fn run_query(profile:Profile, secrets:Secrets, use_saved:bool, sql:String, confirmed:bool, catalog:Option<bool>) -> Result<ResultSet,String> {
    if sql.trim().is_empty() {return Err("Escribe una consulta".into());}
    if (!profile.read_only || profile.engine == "mssql") && !confirmed {return Err("Confirma la ejecución".into());}
    let s=fill(profile.id.clone(),secrets,use_saved).await?;
    let start=std::time::Instant::now();
    let mut result=tokio::time::timeout(std::time::Duration::from_secs(60),db::run_limit(profile,s,sql,if catalog.unwrap_or(false){20_000}else{1_000})).await.map_err(|_|"Tiempo límite de 60 s; comprueba el estado en el servidor antes de reintentar".to_string())??;
    result.elapsed_ms=start.elapsed().as_millis(); Ok(result)
}
fn main() {
    tauri::Builder::default().plugin(tauri_plugin_updater::Builder::new().build()).plugin(tauri_plugin_process::init()).plugin(tauri_plugin_opener::init()).invoke_handler(tauri::generate_handler![load_workspace,save_workspace,remember_secrets,forget_secrets,run_query]).run(tauri::generate_context!()).expect("Dabase failed");
}
