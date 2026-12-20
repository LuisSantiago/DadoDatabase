//! A compact, lazy metadata tree. Display labels never double as SQL identifiers.
use crate::sessions::Sessions;
use crate::{model, ss, text, Profile, ResultSet, Secrets, TreeRow};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use slint::Model;
use std::collections::{BTreeMap, HashMap, HashSet};

const MAX_DATABASES: usize = 2_000;
const MAX_OBJECTS: usize = 10_000;

#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Key {
    Connection {
        profile: String,
    },
    Database {
        profile: String,
        database: String,
    },
    Schema {
        profile: String,
        database: String,
        schema: String,
    },
    Object {
        profile: String,
        database: String,
        schema: String,
        name: String,
    },
    Notice {
        profile: String,
        database: String,
        label: String,
    },
}
impl Key {
    pub fn connection(profile: &str) -> Self {
        Self::Connection {
            profile: profile.into(),
        }
    }
    pub fn profile(&self) -> &str {
        match self {
            Self::Connection { profile }
            | Self::Database { profile, .. }
            | Self::Schema { profile, .. }
            | Self::Object { profile, .. }
            | Self::Notice { profile, .. } => profile,
        }
    }
    pub fn database(&self) -> Option<&str> {
        match self {
            Self::Database { database, .. }
            | Self::Schema { database, .. }
            | Self::Object { database, .. } => Some(database),
            _ => None,
        }
    }
    pub fn encode(&self) -> String {
        serde_json::to_string(self).expect("tree key")
    }
    pub fn decode(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(crate::err)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Object {
    pub name: String,
    pub view: bool,
}
#[derive(Default, Debug)]
pub struct Tables {
    // An empty schema key denotes engines where database and schema are synonyms.
    pub schemas: BTreeMap<String, Vec<Object>>,
    pub truncated: bool,
}
#[derive(Default, Debug)]
pub struct Catalog {
    pub databases: BTreeMap<String, Option<Tables>>,
    pub truncated: bool,
    pub default_database: Option<String>,
}

fn sqlite_label(path: &str) -> String {
    path.rsplit(['/', '\\'])
        .find(|s| !s.is_empty())
        .unwrap_or("SQLite")
        .to_owned()
}

fn quote(s: &str, engine: &str) -> String {
    match engine {
        "mysql" | "mariadb" => format!("`{}`", s.replace('`', "``")),
        "mssql" => format!("[{}]", s.replace(']', "]]")),
        _ => format!("\"{}\"", s.replace('"', "\"\"")),
    }
}
/// Use the actual separately decoded metadata parts, not a split on dots.
pub fn preview_sql(engine: &str, database: &str, schema: &str, name: &str) -> String {
    let parts: Vec<&str> = match engine {
        "sqlite" => vec![name],
        "mysql" | "mariadb" | "athena" => vec![database, name],
        "mssql" => vec![database, schema, name],
        _ => vec![schema, name],
    };
    let qualified = parts
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(|s| quote(s, engine))
        .collect::<Vec<_>>()
        .join(".");
    if engine == "mssql" {
        format!("SELECT TOP 100 * FROM {qualified};")
    } else {
        format!("SELECT * FROM {qualified} LIMIT 100;")
    }
}

fn database_sql(engine: &str) -> Option<&'static str> {
    match engine {
        "mysql"|"mariadb" => Some("SELECT CAST(SCHEMA_NAME AS CHAR CHARACTER SET utf8mb4) FROM information_schema.SCHEMATA WHERE SCHEMA_NAME NOT IN ('information_schema','mysql','performance_schema','sys') ORDER BY SCHEMA_NAME"),
        "mssql" => Some("SELECT name FROM sys.databases WHERE state=0 AND HAS_DBACCESS(name)=1 AND (database_id>4 OR name=DB_NAME()) ORDER BY name"),
        "athena" => Some("SELECT schema_name FROM information_schema.schemata WHERE schema_name <> 'information_schema' ORDER BY schema_name"),
        _ => None,
    }
}
fn mysql_literal(s: &str) -> String {
    let hex = s
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    format!("CONVERT(X'{hex}' USING utf8mb4)")
}
fn tables_sql(engine: &str, database: &str) -> String {
    match engine {
        "sqlite" => "SELECT '', name, type FROM main.sqlite_master WHERE type IN ('table','view') AND substr(name,1,7) <> 'sqlite_' ORDER BY name".into(),
        "postgres" => "SELECT CAST(table_schema AS TEXT), CAST(table_name AS TEXT), CAST(table_type AS TEXT) FROM information_schema.tables WHERE table_schema NOT IN ('pg_catalog','information_schema') AND LEFT(table_schema,3) <> 'pg_' ORDER BY table_schema,table_name".into(),
        "mysql"|"mariadb" => format!("SELECT '', CAST(TABLE_NAME AS CHAR CHARACTER SET utf8mb4), CAST(TABLE_TYPE AS CHAR CHARACTER SET utf8mb4) FROM information_schema.TABLES WHERE TABLE_SCHEMA={} ORDER BY TABLE_NAME",mysql_literal(database)),
        "mssql" => format!("SELECT TABLE_SCHEMA, TABLE_NAME, TABLE_TYPE FROM {}.INFORMATION_SCHEMA.TABLES WHERE TABLE_SCHEMA NOT IN ('sys','INFORMATION_SCHEMA') ORDER BY TABLE_SCHEMA,TABLE_NAME",quote(database,engine)),
        "athena" => format!("SELECT '', table_name, table_type FROM information_schema.tables WHERE table_schema='{}' ORDER BY table_name",database.replace("'","''")),
        _ => String::new(),
    }
}
fn value(row: &[Option<String>], index: usize) -> Option<&str> {
    row.get(index)?.as_deref()
}
fn decode_tables(result: ResultSet, engine: &str) -> Tables {
    let mut tables = Tables {
        truncated: result.truncated,
        ..Default::default()
    };
    for row in result.rows {
        let Some(name) = value(&row, 1).filter(|s| !s.is_empty()) else {
            continue;
        };
        let schema = if matches!(engine, "postgres" | "mssql") {
            value(&row, 0).unwrap_or_default()
        } else {
            ""
        };
        let kind = value(&row, 2).unwrap_or_default();
        tables
            .schemas
            .entry(schema.into())
            .or_default()
            .push(Object {
                name: name.into(),
                view: kind.to_ascii_lowercase().contains("view"),
            });
    }
    for items in tables.schemas.values_mut() {
        items.sort_by(|a, b| a.view.cmp(&b.view).then_with(|| a.name.cmp(&b.name)));
        items.dedup_by(|a, b| a.name == b.name && a.view == b.view);
    }
    tables
}
fn copy_secrets(s: &Secrets) -> Secrets {
    Secrets {
        password: s.password.clone(),
        ssh_password: s.ssh_password.clone(),
    }
}
pub async fn load_tables(
    sessions: &Sessions,
    p: Profile,
    secret: Secrets,
    use_saved: bool,
    database: &str,
) -> Result<Tables, String> {
    // PostgreSQL/SQLite are tied to the selected profile DB/file. Other engines
    // use qualified metadata queries without changing the session's default DB.
    let sql = tables_sql(&p.engine, database);
    if sql.is_empty() {
        return Err("Unsupported database engine".into());
    }
    let engine = p.engine.clone();
    sessions
        .query(p, secret, use_saved, &sql, MAX_OBJECTS, 20, 60, true)
        .await
        .map(|r| decode_tables(r, &engine))
}
pub async fn connect_catalog(
    sessions: &Sessions,
    p: Profile,
    secret: Secrets,
    use_saved: bool,
    reconnect: bool,
) -> Result<Catalog, String> {
    if reconnect {
        sessions
            .reconnect(p.clone(), copy_secrets(&secret), use_saved, 20)
            .await?;
    }
    let mut catalog = Catalog::default();
    let default = if p.engine == "sqlite" {
        sqlite_label(&p.database)
    } else {
        p.database.clone()
    };
    if let Some(sql) = database_sql(&p.engine) {
        let result = sessions
            .query(
                p.clone(),
                copy_secrets(&secret),
                use_saved,
                sql,
                MAX_DATABASES,
                20,
                60,
                true,
            )
            .await?;
        catalog.truncated = result.truncated;
        for row in result.rows {
            if let Some(name) = value(&row, 0).filter(|s| !s.is_empty()) {
                catalog.databases.insert(name.into(), None);
            }
        }
    }
    if !default.is_empty()
        && (database_sql(&p.engine).is_none()
            || catalog.databases.contains_key(&default)
            || matches!(p.engine.as_str(), "mysql" | "mariadb"))
    {
        catalog.databases.entry(default.clone()).or_insert(None);
        catalog.default_database = Some(default);
    } else if catalog.databases.len() == 1 {
        catalog.default_database = catalog.databases.keys().next().cloned();
    }
    // Empty server databases are still listed. The default opens immediately;
    // all other databases are loaded only when expanded.
    if let Some(db) = catalog.default_database.clone() {
        let tables = load_tables(sessions, p, secret, use_saved, &db).await?;
        catalog.databases.insert(db, Some(tables));
    }
    Ok(catalog)
}

#[derive(Default)]
pub struct Navigator {
    pub catalogs: HashMap<String, Catalog>,
    pub open: HashSet<Key>,
    pub selected: Option<Key>,
    pub states: HashMap<String, String>,
}
impl Navigator {
    pub fn status(&self, id: &str) -> &str {
        self.states
            .get(id)
            .map(String::as_str)
            .unwrap_or("disconnected")
    }
    pub fn clear(&mut self, id: &str) {
        self.catalogs.remove(id);
        self.open.retain(|key| key.profile() != id);
        self.states.remove(id);
        if self.selected.as_ref().is_some_and(|k| k.profile() == id) {
            self.selected = None;
        }
    }
    pub fn set_catalog(&mut self, id: &str, catalog: Catalog) {
        self.open.insert(Key::connection(id));
        if let Some(db) = &catalog.default_database {
            self.expand_database(id, db, catalog.databases.get(db).and_then(Option::as_ref));
        }
        self.catalogs.insert(id.into(), catalog);
    }
    fn expand_database(&mut self, id: &str, db: &str, tables: Option<&Tables>) {
        self.open.insert(Key::Database {
            profile: id.into(),
            database: db.into(),
        });
        if let Some(tables) = tables {
            // Expand the usual schema automatically, or the only non-empty one.
            for schema in tables.schemas.keys().filter(|s| !s.is_empty()) {
                if tables.schemas.len() == 1 || matches!(schema.as_str(), "public" | "dbo") {
                    self.open.insert(Key::Schema {
                        profile: id.into(),
                        database: db.into(),
                        schema: schema.clone(),
                    });
                }
            }
        }
    }
    pub fn store_tables(&mut self, id: &str, database: &str, tables: Tables) {
        self.expand_database(id, database, Some(&tables));
        if let Some(catalog) = self.catalogs.get_mut(id) {
            if let Some(slot) = catalog.databases.get_mut(database) {
                *slot = Some(tables);
            }
        }
        if self
            .selected
            .as_ref()
            .is_some_and(|k| k.profile() == id && !self.valid(k))
        {
            self.selected = Some(Key::Database {
                profile: id.into(),
                database: database.into(),
            });
        }
    }
    pub fn toggle(&mut self, key: &Key) -> bool {
        if self.open.remove(key) {
            false
        } else {
            self.open.insert(key.clone());
            true
        }
    }
    pub fn valid(&self, key: &Key) -> bool {
        let catalog = self.catalogs.get(key.profile());
        match key {
            Key::Connection { .. } => true,
            Key::Database { database, .. } => {
                catalog.is_some_and(|c| c.databases.contains_key(database))
            }
            Key::Schema {
                database, schema, ..
            } => catalog
                .and_then(|c| c.databases.get(database))
                .and_then(Option::as_ref)
                .is_some_and(|t| t.schemas.contains_key(schema)),
            Key::Object {
                database,
                schema,
                name,
                ..
            } => catalog
                .and_then(|c| c.databases.get(database))
                .and_then(Option::as_ref)
                .and_then(|t| t.schemas.get(schema))
                .is_some_and(|list| list.iter().any(|o| o.name == *name)),
            Key::Notice { .. } => false,
        }
    }
    pub fn database_loaded(&self, id: &str, database: &str) -> bool {
        self.catalogs
            .get(id)
            .and_then(|c| c.databases.get(database))
            .is_some_and(Option::is_some)
    }
    fn row(
        &self,
        key: &Key,
        label: &str,
        kind: &str,
        depth: i32,
        expandable: bool,
        forced: bool,
    ) -> TreeRow {
        TreeRow {
            key: key.encode().into(),
            label: ss(label),
            kind: ss(kind),
            depth,
            expandable,
            expanded: expandable && (forced || self.open.contains(key)),
            selected: self.selected.as_ref() == Some(key),
            online: matches!(key, Key::Connection { .. })
                && self.status(key.profile()) == "connected",
        }
    }
    // Generate a flat virtualized ListView from the visible branches. Search
    // temporarily reveals matching descendants and their ancestors without
    // mutating the remembered expansion state.
    pub fn rows(&self, profiles: &[Value], query: &str, es: bool) -> Vec<TreeRow> {
        let q = query.trim().to_lowercase();
        let searching = !q.is_empty();
        let matches = |s: &str| s.to_lowercase().contains(&q);
        let mut rows = Vec::new();
        for p in profiles {
            let id = text(p, "id");
            let title = text(p, "name");
            let root = Key::connection(id);
            let root_match = matches(title);
            let mut children = Vec::new();
            if self.open.contains(&root) || searching {
                if let Some(catalog) = self.catalogs.get(id) {
                    for (database, tables) in &catalog.databases {
                        let db_key = Key::Database {
                            profile: id.into(),
                            database: database.clone(),
                        };
                        let db_match = root_match || matches(database);
                        let mut db_rows = Vec::new();
                        if self.open.contains(&db_key) || searching {
                            if let Some(tables) = tables {
                                for (schema, objects) in &tables.schemas {
                                    let schema_key = Key::Schema {
                                        profile: id.into(),
                                        database: database.clone(),
                                        schema: schema.clone(),
                                    };
                                    let schema_match = db_match || matches(schema);
                                    let mut leaves = Vec::new();
                                    if schema.is_empty()
                                        || self.open.contains(&schema_key)
                                        || searching
                                    {
                                        for object in objects {
                                            // Empty schemas are a structural sentinel, not a matching label.
                                            if !searching
                                                || db_match
                                                || (!schema.is_empty() && schema_match)
                                                || matches(&object.name)
                                            {
                                                let key = Key::Object {
                                                    profile: id.into(),
                                                    database: database.clone(),
                                                    schema: schema.clone(),
                                                    name: object.name.clone(),
                                                };
                                                leaves.push(self.row(
                                                    &key,
                                                    &object.name,
                                                    if object.view { "view" } else { "table" },
                                                    if schema.is_empty() { 2 } else { 3 },
                                                    false,
                                                    false,
                                                ));
                                            }
                                        }
                                    }
                                    if !schema.is_empty()
                                        && (!searching || schema_match || !leaves.is_empty())
                                    {
                                        db_rows.push(self.row(
                                            &schema_key,
                                            schema,
                                            "schema",
                                            2,
                                            true,
                                            searching && !leaves.is_empty(),
                                        ));
                                    }
                                    db_rows.extend(leaves);
                                }
                                if !searching && (tables.schemas.is_empty() || tables.truncated) {
                                    let label = if tables.truncated {
                                        if es {
                                            "Lista parcial"
                                        } else {
                                            "Partial list"
                                        }
                                    } else {
                                        if es {
                                            "Sin tablas ni vistas"
                                        } else {
                                            "No tables or views"
                                        }
                                    };
                                    let key = Key::Notice {
                                        profile: id.into(),
                                        database: database.clone(),
                                        label: label.into(),
                                    };
                                    db_rows.push(self.row(&key, label, "notice", 2, false, false));
                                }
                            }
                        }
                        if !searching || db_match || !db_rows.is_empty() {
                            children.push(self.row(
                                &db_key,
                                database,
                                "database",
                                1,
                                true,
                                searching && !db_rows.is_empty(),
                            ));
                            children.extend(db_rows);
                        }
                    }
                    if !searching && (catalog.databases.is_empty() || catalog.truncated) {
                        let label = if catalog.truncated {
                            if es {
                                "Lista parcial"
                            } else {
                                "Partial list"
                            }
                        } else {
                            if es {
                                "Sin bases accesibles"
                            } else {
                                "No accessible databases"
                            }
                        };
                        let key = Key::Notice {
                            profile: id.into(),
                            database: String::new(),
                            label: label.into(),
                        };
                        children.push(self.row(&key, label, "notice", 1, false, false));
                    }
                }
            }
            if !searching || root_match || !children.is_empty() {
                rows.push(self.row(
                    &root,
                    title,
                    "connection",
                    0,
                    true,
                    searching && !children.is_empty(),
                ));
                rows.extend(children);
            }
        }
        rows
    }
}
pub fn update_ui(ui: &crate::AppWindow, nav: &Navigator, workspace: &Value) {
    let rows = nav.rows(
        workspace["profiles"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default(),
        ui.get_search().as_str(),
        ui.get_es(),
    );
    // Updating only changed rows preserves focus, scroll and double-click
    // recognition instead of recreating the list upon each selection.
    let current = ui.get_tree_rows();
    if let Some(existing) = current.as_any().downcast_ref::<slint::VecModel<TreeRow>>() {
        if existing.row_count() == rows.len()
            && rows
                .iter()
                .enumerate()
                .all(|(i, row)| existing.row_data(i).is_some_and(|old| old.key == row.key))
        {
            for (i, row) in rows.into_iter().enumerate() {
                if existing.row_data(i).as_ref() != Some(&row) {
                    existing.set_row_data(i, row);
                }
            }
            return;
        }
    }
    ui.set_tree_rows(model(rows));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn exact_identifiers_and_engine_qualification() {
        assert_eq!(
            preview_sql("mysql", "project.db", "", "orders.v2"),
            "SELECT * FROM `project.db`.`orders.v2` LIMIT 100;"
        );
        assert_eq!(
            preview_sql("postgres", "ignored", "my.schema", "a\"b"),
            "SELECT * FROM \"my.schema\".\"a\"\"b\" LIMIT 100;"
        );
        assert_eq!(
            preview_sql("mssql", "main.db", "my]schema", "a.b"),
            "SELECT TOP 100 * FROM [main.db].[my]]schema].[a.b];"
        );
        assert_eq!(
            preview_sql("sqlite", "foo.sqlite", "", "foo.bar"),
            "SELECT * FROM \"foo.bar\" LIMIT 100;"
        );
        assert_eq!(
            preview_sql("athena", "analytics", "", "orders"),
            "SELECT * FROM \"analytics\".\"orders\" LIMIT 100;"
        );
        assert!(tables_sql("mysql", "a'b").contains("CONVERT(X'612762' USING utf8mb4)"));
    }
    #[test]
    fn hierarchical_labels_and_search_preserve_identity() {
        let mut nav = Navigator::default();
        let profiles = vec![
            json!({"id":"p","name":"Server"}),
            json!({"id":"q","name":"Other"}),
        ];
        let mut c = Catalog::default();
        c.default_database = Some("db".into());
        let tables = decode_tables(
            ResultSet {
                rows: vec![
                    vec![
                        Some("public".into()),
                        Some("users".into()),
                        Some("BASE TABLE".into()),
                    ],
                    vec![
                        Some("audit".into()),
                        Some("users".into()),
                        Some("VIEW".into()),
                    ],
                ],
                ..Default::default()
            },
            "postgres",
        );
        c.databases.insert("db".into(), Some(tables));
        c.databases.insert("empty".into(), None);
        nav.set_catalog("p", c);
        let initial = nav.rows(&profiles, "", true);
        assert!(initial
            .iter()
            .any(|r| r.kind == "table" && r.label == "users" && r.depth == 3));
        assert!(!initial.iter().any(|r| r.kind == "view"));
        let filtered = nav.rows(&profiles, "users", true);
        let leaves = filtered
            .iter()
            .filter(|r| r.kind == "table" || r.kind == "view")
            .collect::<Vec<_>>();
        assert_eq!(leaves.len(), 2);
        assert_ne!(leaves[0].key, leaves[1].key);
        assert_eq!(leaves[0].label, "users");
        assert!(!filtered.iter().any(|r| r.label == "Other"));
        assert!(!filtered.iter().any(|r| r.label == "empty"));
        assert!(!nav
            .rows(&profiles, "", true)
            .iter()
            .any(|r| r.kind == "view"));
        nav.toggle(&Key::connection("p"));
        assert_eq!(nav.rows(&profiles, "", true).len(), 2);
    }
    #[tokio::test]
    async fn sqlite_catalog_includes_dotted_names_and_views() {
        use sqlx::{
            sqlite::{SqliteConnectOptions, SqliteConnection},
            Connection,
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("demo.db");
        let mut conn = SqliteConnection::connect_with(
            &SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true),
        )
        .await
        .unwrap();
        sqlx::query("CREATE TABLE \"orders.v2\"(id INTEGER)")
            .execute(&mut conn)
            .await
            .unwrap();
        sqlx::query("CREATE VIEW \"orders.view\" AS SELECT * FROM \"orders.v2\"")
            .execute(&mut conn)
            .await
            .unwrap();
        conn.close().await.unwrap();
        let profile:Profile=serde_json::from_value(json!({"id":"test","name":"test","engine":"sqlite","host":"","port":0,"database":path,"user":"","tls":false,"readOnly":true,"ssh":null})).unwrap();
        let sessions = Sessions::new();
        let c = connect_catalog(&sessions, profile.clone(), Secrets::default(), false, true)
            .await
            .unwrap();
        let db = c.databases["demo.db"].as_ref().unwrap();
        assert_eq!(
            db.schemas[""],
            vec![
                Object {
                    name: "orders.v2".into(),
                    view: false
                },
                Object {
                    name: "orders.view".into(),
                    view: true
                }
            ]
        );
        let sql = preview_sql("sqlite", "demo.db", "", "orders.view");
        sessions
            .query(profile, Secrets::default(), false, &sql, 100, 5, 5, true)
            .await
            .unwrap();
        sessions.disconnect("test").await.unwrap();
    }

    #[tokio::test]
    async fn mariadb_lazy_database_catalog() {
        if std::env::var("DADO_MARIADB_TEST").ok().as_deref() != Some("1") {
            return;
        }
        let p:Profile=serde_json::from_value(json!({"id":"nav-maria","name":"MariaDB","engine":"mariadb","host":"127.0.0.1","port":3307,"database":"","user":"dado","tls":false,"readOnly":true,"ssh":null})).unwrap();
        let secret = Secrets {
            password: "dado-ci-fixture".into(),
            ssh_password: String::new(),
        };
        let sessions = Sessions::new();
        let mut c = connect_catalog(&sessions, p.clone(), copy_secrets(&secret), false, true)
            .await
            .unwrap();
        assert!(c.databases.contains_key("sample"));
        assert!(c.databases.contains_key("second_sample"));
        assert!(c.databases.values().all(Option::is_none));
        let sample = load_tables(&sessions, p.clone(), copy_secrets(&secret), false, "sample")
            .await
            .unwrap();
        assert!(sample.schemas[""]
            .iter()
            .any(|o| o.name == "customers" && !o.view));
        let other = load_tables(
            &sessions,
            p.clone(),
            copy_secrets(&secret),
            false,
            "second_sample",
        )
        .await
        .unwrap();
        assert!(other.schemas[""]
            .iter()
            .any(|o| o.name == "customers" && !o.view));
        assert!(other.schemas[""]
            .iter()
            .any(|o| o.name == "customers.view" && o.view));
        let result = sessions
            .query(
                p.clone(),
                copy_secrets(&secret),
                false,
                &preview_sql("mariadb", "second_sample", "", "customers"),
                100,
                5,
                5,
                true,
            )
            .await
            .unwrap();
        assert_eq!(result.rows[0][0].as_deref(), Some("2"));
        c.databases.insert("sample".into(), Some(sample));
        sessions.disconnect(&p.id).await.unwrap();
    }
    #[tokio::test]
    async fn postgres_distinct_schemas() {
        if std::env::var("DADO_POSTGRES_TEST").ok().as_deref() != Some("1") {
            return;
        }
        let p:Profile=serde_json::from_value(json!({"id":"nav-pg","name":"Postgres","engine":"postgres","host":"127.0.0.1","port":5433,"database":"sample","user":"dado","tls":false,"readOnly":true,"ssh":null})).unwrap();
        let secret = Secrets {
            password: "dado-ci-fixture".into(),
            ssh_password: String::new(),
        };
        let sessions = Sessions::new();
        let c = connect_catalog(&sessions, p.clone(), copy_secrets(&secret), false, true)
            .await
            .unwrap();
        let t = c.databases["sample"].as_ref().unwrap();
        for schema in ["nav_a", "nav_b"] {
            assert!(t.schemas[schema]
                .iter()
                .any(|o| o.name == "same.name" && !o.view));
        }
        let r = sessions
            .query(
                p.clone(),
                secret,
                false,
                &preview_sql("postgres", "sample", "nav_b", "same.name"),
                100,
                5,
                5,
                true,
            )
            .await
            .unwrap();
        assert_eq!(r.rows[0][0].as_deref(), Some("2"));
        sessions.disconnect(&p.id).await.unwrap();
    }
}
