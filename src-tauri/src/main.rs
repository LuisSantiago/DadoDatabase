#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod suite;
mod db;
mod tunnel;
mod sessions;
mod transactions;
mod athena;
mod feedback;
use serde::{Deserialize, Serialize};
use sqlx::{Connection, sqlite::{SqliteConnectOptions, SqliteConnection}};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String, pub name: String, pub engine: String,
    pub host: String, pub port: u16, pub database: String, pub user: String,
    pub tls: bool, pub read_only: bool, pub ssh: Option<Ssh>,
    #[serde(default)] pub allow_schema_changes: bool,
    #[serde(default)] pub production: bool,
    #[serde(default)] pub aws: Option<athena::Config>,
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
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
async fn save_export(app:tauri::AppHandle,name:String,extension:String,data:String)->Result<bool,String>{
    if data.len()>64_000_000{return Err("Export exceeds 64 MB. Use native database backup tools.".into())}
    if name.is_empty()||name.len()>240||name.chars().any(|c|c.is_control()||matches!(c,'/'|'\\'|':'|'*'|'?'|'"'|'<'|'>'|'|')){return Err("Invalid export filename".into())}
    if !matches!(extension.as_str(),"csv"|"json"|"sql"|"txt"){return Err("Unsupported export format".into())}
    tokio::task::spawn_blocking(move||{
        let selected=app.dialog().file().set_file_name(name).add_filter(extension.to_uppercase(),&[extension.as_str()]).blocking_save_file();
        let Some(file)=selected else{return Ok(false)};
        let path=file.into_path().map_err(err)?;
        std::fs::write(path,data.as_bytes()).map_err(err)?;
        Ok(true)
    }).await.map_err(err)?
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
async fn run_query(state:tauri::State<'_,sessions::Sessions>,profile:Profile,secrets:Secrets,use_saved:bool,sql:String,confirmed:bool,catalog:Option<bool>,query_timeout:Option<u64>,connect_timeout:Option<u64>,row_limit:Option<usize>,auto_reconnect:Option<bool>,test_only:Option<bool>,schema_change:Option<bool>)->Result<ResultSet,String>{
    if schema_change.unwrap_or(false) && (profile.read_only || !confirmed || test_only.unwrap_or(false)) { return Err("Schema designer changes are not allowed for this connection".into()); }
    if sql.trim().is_empty(){return Err("Enter a query".into());}
    if profile.production && transactions::classify(&sql,&profile.engine)!=transactions::Kind::Read && !confirmed{return Err("Confirm production write or advanced SQL".into());}
    if profile.read_only && profile.engine=="athena" && transactions::classify(&sql,&profile.engine)!=transactions::Kind::Read{return Err("Athena connection is configured as read-only. Use IAM to enforce permissions.".into());}
    if test_only.unwrap_or(false) && profile.production && transactions::classify(&sql,&profile.engine)!=transactions::Kind::Read {return Err("Production connection tests accept read statements only".into());}
    let start=std::time::Instant::now();
    let max=if catalog.unwrap_or(false){20_000}else{row_limit.unwrap_or(1000).clamp(100,20_000)};
    let connect=connect_timeout.unwrap_or(20).clamp(1,120);
    let query=query_timeout.unwrap_or(60).clamp(1,3600);
    let mut result=if test_only.unwrap_or(false){
        let s=fill(profile.id.clone(),secrets,use_saved).await?;
        let mut session=tokio::time::timeout(std::time::Duration::from_secs(connect),db::Session::connect(&profile,&s)).await.map_err(|_|"Connection timed out".to_string())??;
        tokio::time::timeout(std::time::Duration::from_secs(query),session.query(&sql,max)).await.map_err(|_|"Query timed out; check server state before retrying".to_string())??
    }else{
        state.query(profile,secrets,use_saved,&sql,max,connect,query,auto_reconnect.unwrap_or(true)).await?
    };
    result.elapsed_ms=start.elapsed().as_millis();Ok(result)
}
#[tauri::command]
async fn reconnect(state:tauri::State<'_,sessions::Sessions>,profile:Profile,secrets:Secrets,use_saved:bool,connect_timeout:u64)->Result<(),String>{
    state.reconnect(profile,secrets,use_saved,connect_timeout.clamp(1,120)).await
}
#[tauri::command]
async fn disconnect(state:tauri::State<'_,sessions::Sessions>,id:String)->Result<(),String>{state.disconnect(&id).await}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct ImportOutcome{completed:usize,error:Option<String>}
#[tauri::command]
async fn import_script(state:tauri::State<'_,sessions::Sessions>,mut profile:Profile,secrets:Secrets,use_saved:bool,target_schema:String,steps:Vec<String>,confirmed:bool,connect_timeout:u64,query_timeout:u64)->Result<ImportOutcome,String>{
    if profile.read_only||!confirmed{return Err("Import requires a writable connection and confirmation".into())}
    if steps.is_empty()||steps.len()>5000||steps.iter().map(|s|s.len()).sum::<usize>()>8_000_000{return Err("Import plan is too large or empty".into())}
    if state.transaction_status().await.get(&profile.id).map(|t|t.active()||t.uncertain()).unwrap_or(false){return Err("Resolve the managed transaction before importing into a separate session".into())}
    if !target_schema.is_empty() && matches!(profile.engine.as_str(),"mysql"|"mariadb"|"athena"){profile.database=target_schema.clone();}
    let s=fill(profile.id.clone(),secrets,use_saved).await?;
    let connect=std::time::Duration::from_secs(connect_timeout.clamp(1,120));
    let query=std::time::Duration::from_secs(query_timeout.clamp(1,3600));
    let mut session=tokio::time::timeout(connect,db::Session::connect(&profile,&s)).await.map_err(|_|"Import connection timed out".to_string())??;
    if profile.engine=="postgres"&&!target_schema.is_empty(){
        let scope=format!("SET search_path TO \"{}\"",target_schema.replace('"',"\"\""));
        tokio::time::timeout(query,session.query(&scope,100)).await.map_err(|_|"Import schema selection timed out".to_string())??;
    }
    let mut completed=0;
    for sql in steps{
        if sql.trim().is_empty(){return Ok(ImportOutcome{completed,error:Some("Empty SQL statement".into())})}
        match tokio::time::timeout(query,session.query(&sql,100)).await{
            Ok(Ok(_))=>completed+=1,
            Ok(Err(e))=>return Ok(ImportOutcome{completed,error:Some(e)}),
            Err(_)=>return Ok(ImportOutcome{completed,error:Some("Import statement timed out. Verify the actual database before retrying.".into())})
        }
    }
    Ok(ImportOutcome{completed,error:None})
}
#[tauri::command]
fn query_requires_confirmation(engine:String,sql:String)->bool{transactions::classify(&sql,&engine)!=transactions::Kind::Read}
#[tauri::command]
async fn transaction_status(state:tauri::State<'_,sessions::Sessions>)->Result<std::collections::HashMap<String,transactions::Info>,String>{Ok(state.transaction_status().await)}
#[tauri::command]
async fn transaction_action(state:tauri::State<'_,sessions::Sessions>,profile:Profile,secrets:Secrets,use_saved:bool,action:String,confirmed:bool,connect_timeout:u64,query_timeout:u64)->Result<transactions::Info,String>{
 if !confirmed{return Err("Confirm transaction action".into())}
 state.transaction(profile,secrets,use_saved,&action,connect_timeout.clamp(1,120),query_timeout.clamp(1,3600)).await
}
#[tauri::command]
async fn connection_status(state:tauri::State<'_,sessions::Sessions>)->Result<std::collections::HashMap<String,String>,String>{Ok(state.status().await)}
#[tauri::command]
async fn set_idle_timeout(state:tauri::State<'_,sessions::Sessions>,seconds:u64)->Result<(),String>{state.set_idle(seconds);Ok(())}
fn startup_path()->std::path::PathBuf{
    let base=std::env::var_os("LOCALAPPDATA").or_else(||std::env::var_os("XDG_STATE_HOME")).map(std::path::PathBuf::from).or_else(||std::env::var_os("HOME").map(|h|std::path::PathBuf::from(h).join(".local").join("state"))).unwrap_or_else(||std::path::PathBuf::from("."));
    base.join("DadoDatabase").join("startup.log")
}
fn startup_log(message:&str){
    use std::io::Write;
    let path=startup_path();if let Some(dir)=path.parent(){let _=std::fs::create_dir_all(dir);}
    if let Ok(mut file)=std::fs::OpenOptions::new().create(true).append(true).open(path){let _=writeln!(file,"{} {}",chrono::Utc::now().to_rfc3339(),message);}
}
#[tauri::command]
fn frontend_ready(){startup_log("Frontend ready");}
#[tauri::command]
fn quit_application(app:tauri::AppHandle){app.exit(0);}
fn main(){
    let _=std::fs::remove_file(startup_path());
    startup_log("Starting DadoDatabase");
    std::panic::set_hook(Box::new(|info|{if let Some(loc)=info.location(){startup_log(&format!("Panic at {}:{}",loc.file(),loc.line()));}else{startup_log("Panic");}}));
    let builder=tauri::Builder::default().manage(sessions::Sessions::new()).plugin(tauri_plugin_process::init()).plugin(tauri_plugin_opener::init()).plugin(tauri_plugin_dialog::init());
    // Unsigned development/CI builds must not initialize an unconfigured updater plugin.
    let builder=if option_env!("VITE_UPDATE_CHANNEL")==Some("true"){builder.plugin(tauri_plugin_updater::Builder::new().build())}else{builder};
    let result=builder.setup(|app|{
        let handle=app.handle().clone();
        tauri::async_runtime::spawn(async move{
            let mut interval=tokio::time::interval(std::time::Duration::from_secs(1));
            loop{interval.tick().await;handle.state::<sessions::Sessions>().reap().await;}
        });
        startup_log("Desktop setup completed");Ok(())
    }).invoke_handler(tauri::generate_handler![suite::suite_build_info,suite::suite_releases,quit_application,save_export,load_workspace,save_workspace,remember_secrets,forget_secrets,run_query,reconnect,disconnect,connection_status,transaction_status,transaction_action,query_requires_confirmation,import_script,feedback::feedback_available,feedback::submit_feedback,set_idle_timeout,frontend_ready]).run(tauri::generate_context!());
    if let Err(e)=result{startup_log(&format!("Startup failed: {e}"));eprintln!("DadoDatabase startup failed: {e}");std::process::exit(1);}
}
