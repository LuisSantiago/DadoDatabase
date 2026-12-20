#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub engine: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub tls: bool,
    pub read_only: bool,
    pub ssh: Option<Ssh>,
    #[serde(default)]
    pub allow_schema_changes: bool,
    #[serde(default)]
    pub production: bool,
    #[serde(default)]
    pub aws: Option<athena::Config>,
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Ssh {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub auth: String,
    pub key_path: String,
    pub known_hosts: String,
}
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Secrets {
    pub password: String,
    pub ssh_password: String,
}
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ResultSet {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
    pub affected: u64,
    pub truncated: bool,
    pub elapsed_ms: u128,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn entry(id: &str, kind: &str) -> Result<keyring::Entry, String> {
    if id.is_empty() || id.len() > 100 {
        return Err("ID inválido".into());
    }
    keyring::Entry::new("com.dabase.desktop", &format!("{id}:{kind}")).map_err(err)
}
async fn remember_secrets(id: String, secrets: Secrets) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        for (kind, secret) in [("sql", secrets.password), ("ssh", secrets.ssh_password)] {
            if secret.is_empty() {
                continue;
            }
            entry(&id, kind)?.set_password(&secret).map_err(err)?;
        }
        Ok(())
    })
    .await
    .map_err(err)?
}
async fn forget_secrets(id: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        for kind in ["sql", "ssh"] {
            match entry(&id, kind)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(e) => return Err(err(e)),
            }
        }
        Ok(())
    })
    .await
    .map_err(err)?
}
async fn fill(id: String, mut s: Secrets, use_saved: bool) -> Result<Secrets, String> {
    if !use_saved {
        return Ok(s);
    }
    tokio::task::spawn_blocking(move || {
        for (kind, val) in [("sql", &mut s.password), ("ssh", &mut s.ssh_password)] {
            if val.is_empty() {
                match entry(&id, kind)?.get_password() {
                    Ok(v) => *val = v,
                    Err(keyring::Error::NoEntry) => {}
                    Err(e) => return Err(err(e)),
                }
            }
        }
        Ok(s)
    })
    .await
    .map_err(err)?
}
