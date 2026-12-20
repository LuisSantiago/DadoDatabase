//! Table-bound, staged editing. Identifiers come from catalog metadata, never display labels.
use crate::{db, fill, navigator::Key, Profile, ResultSet, Secrets};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

pub const PAGE: usize = 100;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub profile: String,
    pub database: String,
    pub schema: String,
    pub name: String,
}
impl Target {
    pub fn from_key(key: &Key) -> Option<Self> {
        if let Key::Object {
            profile,
            database,
            schema,
            name,
        } = key
        {
            Some(Self {
                profile: profile.clone(),
                database: database.clone(),
                schema: schema.clone(),
                name: name.clone(),
            })
        } else {
            None
        }
    }
    fn qualified(&self, engine: &str) -> String {
        let parts: Vec<&str> = match engine {
            "sqlite" => vec!["main", &self.name],
            "postgres" => vec![&self.schema, &self.name],
            "mssql" => vec![&self.database, &self.schema, &self.name],
            _ => vec![&self.database, &self.name],
        };
        parts
            .into_iter()
            .filter(|v| !v.is_empty())
            .map(|v| quote(engine, v))
            .collect::<Vec<_>>()
            .join(".")
    }
}
fn quote(e: &str, s: &str) -> String {
    match e {
        "mysql" | "mariadb" => format!("`{}`", s.replace('`', "``")),
        "mssql" => format!("[{}]", s.replace(']', "]]")),
        _ => format!("\"{}\"", s.replace('"', "\"\"")),
    }
}
fn hex(bytes: impl IntoIterator<Item = u8>) -> String {
    use std::fmt::Write;
    let mut result = String::new();
    for b in bytes {
        let _ = write!(result, "{b:02x}");
    }
    result
}
// Hex encoding avoids dependence on server string escaping modes.
fn string(e: &str, value: &str) -> String {
    let h = hex(value.bytes());
    match e {
        "sqlite" => format!("CAST(X'{h}' AS TEXT)"),
        "postgres" => format!("convert_from(decode('{h}','hex'),'UTF8')"),
        "mysql" | "mariadb" => format!("CONVERT(X'{h}' USING utf8mb4)"),
        "mssql" => format!(
            "CONVERT(nvarchar(max),0x{})",
            hex(value.encode_utf16().flat_map(u16::to_le_bytes))
        ),
        _ => format!("'{}'", value.replace('\'', "''")),
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub typ: String,
    pub nullable: bool,
    pub pk: usize,
    pub generated: bool,
    pub identity: bool,
    pub defaulted: bool,
    pub definition: String,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    Integer,
    Number,
    Boolean,
    Date,
    Time,
    Timestamp,
    TimestampTz,
    Uuid,
    Unsupported,
}
fn kind(e: &str, typ: &str) -> Kind {
    use Kind::*;
    let typ = typ.to_lowercase();
    let t = typ.split('(').next().unwrap_or("").trim();
    let t = t.strip_suffix(" unsigned").unwrap_or(t);
    match t {
        "text" | "varchar" | "nvarchar" | "character varying" | "char" | "nchar" | "character"
        | "tinytext" | "mediumtext" | "longtext" | "clob" => Text,
        "integer" | "int" | "int2" | "int4" | "int8" | "tinyint" | "smallint" | "mediumint"
        | "bigint" => Integer,
        "numeric" | "decimal" | "real" | "float" | "double" | "double precision" | "float4"
        | "float8" => Number,
        "money" | "smallmoney" if e == "mssql" => Number,
        "boolean" | "bool" | "bit" => Boolean,
        "date" if e != "mssql" => Date,
        "time" | "time without time zone" if e != "mssql" => Time,
        "timestamp with time zone" | "timestamptz" => TimestampTz,
        "timestamp" | "timestamp without time zone" | "datetime" if e != "mssql" => Timestamp,
        "uuid" if e == "postgres" => Uuid,
        "uniqueidentifier" if e == "mssql" => Uuid,
        _ => Unsupported,
    }
}
fn literal(e: &str, c: &Column, v: &Value) -> Result<String, String> {
    let Value::Text(s) = v else {
        return if *v == Value::Null && c.nullable && c.pk == 0 {
            Ok("NULL".into())
        } else {
            Err(format!("{}: NULL/default is not allowed here", c.name))
        };
    };
    if s.contains('\0') || s.starts_with("[tipo no representado:") || s.len() > 1_000_000 {
        return Err(format!("{}: unsupported or oversized value", c.name));
    }
    let invalid = || format!("{}: invalid {} value", c.name, c.typ);
    let k = kind(e, &c.typ);
    match k {
        Kind::Text => Ok(string(e, s)),
        Kind::Integer => {
            if s.len() > 40 || (s.parse::<i128>().is_err() && s.parse::<u64>().is_err()) {
                return Err(invalid());
            }
            Ok(s.trim_start_matches('+').into())
        }
        Kind::Number => {
            if s.len() > 128
                || !s
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'+' | b'e' | b'E'))
                || s.parse::<f64>().map(|n| !n.is_finite()).unwrap_or(true)
                || s.parse::<bigdecimal::BigDecimal>().is_err()
            {
                return Err(invalid());
            }
            Ok(s.trim_start_matches('+').into())
        }
        Kind::Boolean => match s.to_lowercase().as_str() {
            "true" | "1" => Ok(if e == "postgres" { "TRUE" } else { "1" }.into()),
            "false" | "0" => Ok(if e == "postgres" { "FALSE" } else { "0" }.into()),
            _ => Err(invalid()),
        },
        Kind::Date | Kind::Time | Kind::Timestamp | Kind::TimestampTz | Kind::Uuid => {
            let cast = match k {
                Kind::Date if chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok() => "date",
                Kind::Time if s.parse::<chrono::NaiveTime>().is_ok() => "time",
                Kind::Timestamp if s.replace(' ', "T").parse::<chrono::NaiveDateTime>().is_ok() => {
                    "timestamp"
                }
                Kind::TimestampTz if s.parse::<chrono::DateTime<chrono::Utc>>().is_ok() => {
                    "timestamptz"
                }
                Kind::Uuid if uuid::Uuid::parse_str(s).is_ok() => "uuid",
                _ => return Err(invalid()),
            };
            let x = string(e, s);
            Ok(if e == "postgres" {
                format!("CAST({x} AS {cast})")
            } else {
                x
            })
        }
        Kind::Unsupported => Err(format!("{}: unsupported type {}", c.name, c.typ)),
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Null,
    Default,
}
impl From<&Option<String>> for Value {
    fn from(v: &Option<String>) -> Self {
        v.clone().map(Self::Text).unwrap_or(Self::Null)
    }
}
impl Value {
    pub fn display(&self) -> &str {
        match self {
            Self::Text(s) => s,
            Self::Null => "NULL",
            Self::Default => "DEFAULT",
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metadata {
    pub columns: Vec<Column>,
    pub reason: String,
}
impl Metadata {
    fn writable(&self) -> bool {
        self.reason.is_empty() && self.columns.iter().any(|c| c.pk > 0)
    }
    fn keys(&self) -> Vec<&Column> {
        let mut keys = self.columns.iter().filter(|c| c.pk > 0).collect::<Vec<_>>();
        keys.sort_by_key(|c| c.pk);
        keys
    }
}
async fn metadata(c: &mut db::Session, p: &Profile, t: &Target) -> Result<Metadata, String> {
    let e = p.engine.as_str();
    if e == "athena" {
        return Ok(Metadata {
            reason: "Athena: read-only table browser".into(),
            ..Default::default()
        });
    }
    let name = string(e, &t.name);
    let schema = string(e, &t.schema);
    let database = string(e, &t.database);
    let sql=match e {
        "sqlite"=>format!("SELECT name,type,CASE WHEN [notnull]=1 OR pk>0 THEN 'NO' ELSE 'YES' END,CAST(pk AS TEXT),CASE WHEN hidden>0 THEN '1' ELSE '0' END,'0',CASE WHEN dflt_value IS NOT NULL THEN '1' ELSE '0' END,'1',COALESCE(dflt_value,'') FROM pragma_table_xinfo({name},'main') ORDER BY cid"),
        "postgres"=>format!("SELECT a.attname::text,pg_catalog.format_type(a.atttypid,a.atttypmod)::text,CASE WHEN a.attnotnull THEN 'NO' ELSE 'YES' END,COALESCE((SELECT k.ord FROM unnest(i.indkey::smallint[]) WITH ORDINALITY AS k(num,ord) WHERE k.num=a.attnum AND k.ord<=i.indnkeyatts),0)::text,CASE WHEN a.attgenerated<>'' THEN '1' ELSE '0' END,CASE WHEN a.attidentity<>'' THEN '1' ELSE '0' END,CASE WHEN a.atthasdef OR a.attidentity<>'' THEN '1' ELSE '0' END,CASE WHEN t.relkind IN ('r','p') THEN '1' ELSE '0' END,COALESCE(pg_catalog.pg_get_expr(ad.adbin,ad.adrelid),'') FROM pg_catalog.pg_class t JOIN pg_catalog.pg_namespace n ON n.oid=t.relnamespace JOIN pg_catalog.pg_attribute a ON a.attrelid=t.oid LEFT JOIN pg_catalog.pg_index i ON i.indrelid=t.oid AND i.indisprimary LEFT JOIN pg_catalog.pg_attrdef ad ON ad.adrelid=t.oid AND ad.adnum=a.attnum WHERE n.nspname={schema} AND t.relname={name} AND t.relkind IN ('r','p','v','m','f') AND a.attnum>0 AND NOT a.attisdropped ORDER BY a.attnum"),
        "mysql"|"mariadb"=>format!("SELECT CAST(c.COLUMN_NAME AS CHAR CHARACTER SET utf8mb4),CAST(c.COLUMN_TYPE AS CHAR CHARACTER SET utf8mb4),CAST(c.IS_NULLABLE AS CHAR CHARACTER SET utf8mb4),CAST(COALESCE(k.ORDINAL_POSITION,0) AS CHAR CHARACTER SET utf8mb4),CASE WHEN c.EXTRA LIKE '%GENERATED%' AND c.EXTRA NOT LIKE '%DEFAULT_GENERATED%' THEN '1' ELSE '0' END,CASE WHEN c.EXTRA LIKE '%auto_increment%' THEN '1' ELSE '0' END,CASE WHEN c.COLUMN_DEFAULT IS NOT NULL OR c.EXTRA LIKE '%auto_increment%' THEN '1' ELSE '0' END,CASE WHEN t.TABLE_TYPE='BASE TABLE' AND t.ENGINE='InnoDB' THEN '1' ELSE '0' END,CAST(CONCAT(COALESCE(c.COLUMN_DEFAULT,''),'|',COALESCE(c.GENERATION_EXPRESSION,''),'|',COALESCE(c.COLLATION_NAME,'')) AS CHAR CHARACTER SET utf8mb4) FROM information_schema.COLUMNS c JOIN information_schema.TABLES t ON t.TABLE_SCHEMA=c.TABLE_SCHEMA AND t.TABLE_NAME=c.TABLE_NAME LEFT JOIN information_schema.KEY_COLUMN_USAGE k ON k.TABLE_SCHEMA=c.TABLE_SCHEMA AND k.TABLE_NAME=c.TABLE_NAME AND k.COLUMN_NAME=c.COLUMN_NAME AND k.CONSTRAINT_NAME='PRIMARY' WHERE c.TABLE_SCHEMA={database} AND c.TABLE_NAME={name} ORDER BY c.ORDINAL_POSITION"),
        "mssql"=>{
            let d=quote(e,&t.database);
            format!("SELECT c.name,ty.name,CASE WHEN c.is_nullable=1 THEN 'YES' ELSE 'NO' END,CAST(COALESCE(ic.key_ordinal,0) AS nvarchar(10)),CASE WHEN c.is_computed=1 OR c.generated_always_type<>0 OR ty.name IN ('timestamp','rowversion') THEN '1' ELSE '0' END,CASE WHEN c.is_identity=1 THEN '1' ELSE '0' END,CASE WHEN c.default_object_id<>0 OR c.is_identity=1 THEN '1' ELSE '0' END,CASE WHEN o.type='U' THEN '1' ELSE '0' END,CONCAT(c.max_length,':',c.precision,':',c.scale,':',COALESCE(c.collation_name,''),':',COALESCE(dc.definition,'')) FROM {d}.sys.objects o JOIN {d}.sys.schemas s ON o.schema_id=s.schema_id JOIN {d}.sys.columns c ON c.object_id=o.object_id JOIN {d}.sys.types ty ON c.user_type_id=ty.user_type_id LEFT JOIN {d}.sys.default_constraints dc ON dc.object_id=c.default_object_id LEFT JOIN {d}.sys.indexes i ON i.object_id=o.object_id AND i.is_primary_key=1 LEFT JOIN {d}.sys.index_columns ic ON ic.object_id=o.object_id AND ic.index_id=i.index_id AND ic.column_id=c.column_id WHERE o.type IN ('U','V') AND s.name={schema} AND o.name={name} ORDER BY c.column_id")
        }
        _=>return Err("Unsupported engine".into()),
    };
    let r = c.query(&sql, 4096).await?;
    let mut m = Metadata::default();
    for row in &r.rows {
        let v = |i: usize| row.get(i).and_then(|v| v.as_deref()).unwrap_or("");
        let pk = v(3).parse().unwrap_or(0);
        if e != "sqlite" && v(7) != "1" {
            m.reason = "View or nontransactional table".into();
        }
        m.columns.push(Column {
            name: v(0).into(),
            typ: v(1).into(),
            nullable: v(2) == "YES",
            pk,
            generated: v(4) == "1",
            identity: v(5) == "1",
            defaulted: v(6) == "1",
            definition: v(8).into(),
        });
    }
    if e == "sqlite" {
        let r = c
            .query(
                &format!("SELECT type,sql FROM main.sqlite_master WHERE name={name}"),
                2,
            )
            .await?;
        let ordinary = r.rows.first().is_some_and(|row| {
            row[0].as_deref() == Some("table")
                && row[1]
                    .as_deref()
                    .is_some_and(|x| !x.to_uppercase().starts_with("CREATE VIRTUAL"))
        });
        if !ordinary {
            m.reason = "Views/virtual tables are read-only".into();
        }
        let kinds = c
            .query(
                &format!("SELECT type FROM pragma_table_list WHERE schema='main' AND name={name}"),
                2,
            )
            .await?;
        if kinds.rows.first().and_then(|row| row[0].as_deref()) != Some("table") {
            m.reason = "Views/virtual tables are read-only".into();
        }
        let single = m.keys().len() == 1;
        if single {
            for col in &mut m.columns {
                if col.pk > 0 && col.typ.eq_ignore_ascii_case("INTEGER") {
                    col.defaulted = true;
                }
            }
        }
    }
    if m.reason.is_empty() {
        m.reason = if r.truncated || m.columns.is_empty() {
            "No writable table metadata".into()
        } else if p.read_only {
            "Read-only connection".into()
        } else if m.keys().is_empty() {
            "Primary key required".into()
        } else if m
            .keys()
            .iter()
            .any(|c| !matches!(kind(e, &c.typ), Kind::Integer | Kind::Text | Kind::Uuid))
        {
            "Unsupported primary key type".into()
        } else {
            String::new()
        };
    }
    Ok(m)
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub sort: Option<(String, bool)>,
    pub filter: Option<(String, Value)>,
}
#[derive(Clone)]
pub struct Grid {
    pub target: Target,
    pub view: View,
    pub meta: Metadata,
    pub offset: usize,
    pub has_next: bool,
    pub uncertain: bool,
    pub changes: BTreeMap<(usize, usize), Value>,
    pub deleted: BTreeSet<usize>,
    pub inserted: Vec<Vec<Value>>,
}
impl Grid {
    fn new(target: Target, meta: Metadata, offset: usize, has_next: bool) -> Self {
        Self {
            target,
            view: View::default(),
            meta,
            offset,
            has_next,
            uncertain: false,
            changes: Default::default(),
            deleted: Default::default(),
            inserted: vec![],
        }
    }
    pub fn writable(&self) -> bool {
        self.meta.writable() && !self.uncertain
    }
    pub fn count(&self) -> usize {
        self.changes
            .keys()
            .map(|(r, _)| *r)
            .chain(self.deleted.iter().copied())
            .collect::<BTreeSet<_>>()
            .len()
            + self.inserted.len()
    }
    pub fn total(&self, r: &ResultSet) -> usize {
        r.rows.len() + self.inserted.len()
    }
    pub fn value(&self, r: &ResultSet, row: usize, col: usize) -> Option<Value> {
        if row >= r.rows.len() {
            self.inserted.get(row - r.rows.len())?.get(col).cloned()
        } else {
            self.changes
                .get(&(row, col))
                .cloned()
                .or_else(|| r.rows.get(row)?.get(col).map(Value::from))
        }
    }
    fn row_key_valid(&self, r: &ResultSet, row: usize, e: &str) -> bool {
        self.meta
            .columns
            .iter()
            .enumerate()
            .filter(|(_, c)| c.pk > 0)
            .all(|(i, c)| {
                r.rows
                    .get(row)
                    .and_then(|r| r.get(i))
                    .is_some_and(|v| v.is_some() && literal(e, c, &Value::from(v)).is_ok())
            })
    }
    pub fn editable(&self, r: &ResultSet, row: usize, col: usize, e: &str) -> bool {
        self.writable()
            && row < self.total(r)
            && !self.deleted.contains(&row)
            && self.meta.columns.get(col).is_some_and(|c| {
                !c.generated
                    && !c.identity
                    && kind(e, &c.typ) != Kind::Unsupported
                    && (row >= r.rows.len()
                        || (c.pk == 0
                            && self.row_key_valid(r, row, e)
                            && r.rows[row].get(col).is_some_and(|v| {
                                v.is_none() || literal(e, c, &Value::from(v)).is_ok()
                            })))
            })
    }
    pub fn set(
        &mut self,
        r: &ResultSet,
        row: usize,
        col: usize,
        e: &str,
        v: Value,
    ) -> Result<(), String> {
        if !self.editable(r, row, col, e) {
            return Err("This cell cannot be edited".into());
        }
        let c = &self.meta.columns[col];
        if v == Value::Default {
            if row < r.rows.len() {
                return Err("DEFAULT is only available for new rows".into());
            }
        } else {
            literal(e, c, &v)?;
        }
        if row >= r.rows.len() {
            self.inserted[row - r.rows.len()][col] = v;
        } else if v == Value::from(&r.rows[row][col]) {
            self.changes.remove(&(row, col));
        } else {
            self.changes.insert((row, col), v);
        }
        Ok(())
    }
    pub fn add(&mut self) -> Result<usize, String> {
        if !self.writable() {
            return Err("Table is read-only".into());
        }
        if self.inserted.len() >= PAGE {
            return Err("Save the current batch before adding more rows".into());
        }
        self.inserted
            .push(vec![Value::Default; self.meta.columns.len()]);
        Ok(self.inserted.len() - 1)
    }
    pub fn duplicate(&mut self, r: &ResultSet, row: usize, e: &str) -> Result<usize, String> {
        if !self.writable() || row >= self.total(r) || self.deleted.contains(&row) {
            return Err("Select a writable row".into());
        }
        let mut values = vec![Value::Default; self.meta.columns.len()];
        for (i, c) in self.meta.columns.iter().enumerate() {
            if c.pk > 0 || c.generated || c.identity {
                continue;
            }
            let v = self.value(r, row, i).ok_or("Cell not found")?;
            if v != Value::Default {
                literal(e, c, &v)?;
            }
            values[i] = v;
        }
        let i = self.add()?;
        self.inserted[i] = values;
        Ok(i)
    }
    pub fn delete(&mut self, r: &ResultSet, row: usize, e: &str) -> Result<(), String> {
        if !self.writable() || row >= self.total(r) {
            return Err("Select a writable row".into());
        }
        if row >= r.rows.len() {
            self.inserted.remove(row - r.rows.len());
            return Ok(());
        }
        if self.deleted.remove(&row) {
            return Ok(());
        }
        self.predicate(r, row, &(0..self.meta.columns.len()).collect::<Vec<_>>(), e)?;
        self.deleted.insert(row);
        Ok(())
    }
    pub fn clear(&mut self) {
        self.changes.clear();
        self.deleted.clear();
        self.inserted.clear();
    }
    fn predicate(
        &self,
        r: &ResultSet,
        row: usize,
        cols: &[usize],
        e: &str,
    ) -> Result<String, String> {
        if !self.row_key_valid(r, row, e) {
            return Err("Invalid or missing original primary key".into());
        }
        let mut indices: BTreeSet<usize> = cols.iter().copied().collect();
        indices.extend(
            self.meta
                .columns
                .iter()
                .enumerate()
                .filter(|(_, c)| c.pk > 0)
                .map(|(i, _)| i),
        );
        let mut parts = vec![];
        for i in indices {
            let c = &self.meta.columns[i];
            let q = quote(e, &c.name);
            let v = Value::from(r.rows[row].get(i).ok_or("Missing original cell")?);
            if v == Value::Null {
                parts.push(format!("{q} IS NULL"));
                continue;
            }
            let l = literal(e, c, &v)?;
            let comparison = if kind(e, &c.typ) == Kind::Text {
                match e{
                "sqlite"=>format!("CAST({q} AS BLOB)=CAST({l} AS BLOB)"),
                "mysql"|"mariadb"=>format!("BINARY {q}=BINARY {l}"),
                "mssql"=>format!("CONVERT(varbinary(max),CONVERT(nvarchar(max),{q}))=CONVERT(varbinary(max),{l})"),
                "postgres"=>format!("CAST({q} AS text) COLLATE \"C\"=({l}) COLLATE \"C\""),
                _=>format!("{q}={l}"),
            }
            } else {
                format!("{q}={l}")
            };
            parts.push(comparison);
        }
        Ok(parts.join(" AND "))
    }
    pub fn statements(&self, r: &ResultSet, e: &str) -> Result<Vec<String>, String> {
        if !self.writable() {
            return Err("Table is read-only or save outcome uncertain".into());
        }
        let q = self.target.qualified(e);
        let mut sql = vec![];
        for &row in &self.deleted {
            sql.push(format!(
                "DELETE FROM {q} WHERE {}",
                self.predicate(r, row, &(0..self.meta.columns.len()).collect::<Vec<_>>(), e)?
            ));
        }
        let rows = self
            .changes
            .keys()
            .map(|(r, _)| *r)
            .collect::<BTreeSet<_>>();
        for row in rows {
            if self.deleted.contains(&row) {
                continue;
            }
            let changes = self
                .changes
                .range((row, 0)..=(row, usize::MAX))
                .collect::<Vec<_>>();
            let mut fields = vec![];
            let mut cols = vec![];
            for ((_, col), v) in changes {
                if !self.editable(r, row, *col, e) {
                    return Err("Invalid cell edit".into());
                }
                let c = &self.meta.columns[*col];
                fields.push(format!("{}={}", quote(e, &c.name), literal(e, c, v)?));
                cols.push(*col);
            }
            sql.push(format!(
                "UPDATE {q} SET {} WHERE {}",
                fields.join(", "),
                self.predicate(r, row, &cols, e)?
            ));
        }
        for row in &self.inserted {
            let mut cols = vec![];
            let mut vals = vec![];
            for (c, v) in self.meta.columns.iter().zip(row) {
                if *v == Value::Default {
                    if !c.nullable && !c.defaulted && !c.generated && !c.identity {
                        return Err(format!("{}: enter a required value", c.name));
                    }
                    continue;
                }
                if c.generated || c.identity {
                    return Err("Cannot write generated columns".into());
                }
                cols.push(quote(e, &c.name));
                vals.push(literal(e, c, v)?);
            }
            sql.push(if cols.is_empty() {
                if matches!(e, "mysql" | "mariadb") {
                    format!("INSERT INTO {q} () VALUES ()")
                } else {
                    format!("INSERT INTO {q} DEFAULT VALUES")
                }
            } else {
                format!(
                    "INSERT INTO {q} ({}) VALUES ({})",
                    cols.join(", "),
                    vals.join(", ")
                )
            });
        }
        Ok(sql)
    }
}
pub struct Loaded {
    pub grid: Grid,
    pub result: ResultSet,
}
async fn bounded<T>(f: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    tokio::time::timeout(Duration::from_secs(30), f)
        .await
        .map_err(|_| "Database operation timed out".to_string())?
}
async fn connect(p: &Profile, s: Secrets, saved: bool) -> Result<db::Session, String> {
    let s = bounded(fill(p.id.clone(), s, saved)).await?;
    bounded(db::Session::connect(p, &s)).await
}
#[cfg(test)]
pub async fn load(
    p: &Profile,
    s: Secrets,
    saved: bool,
    target: Target,
    offset: usize,
) -> Result<Loaded, String> {
    load_view(p, s, saved, target, offset, View::default()).await
}
pub async fn load_view(
    p: &Profile,
    s: Secrets,
    saved: bool,
    target: Target,
    offset: usize,
    view: View,
) -> Result<Loaded, String> {
    if target.profile != p.id {
        return Err("Table belongs to another connection".into());
    }
    let start = Instant::now();
    let mut c = connect(p, s, saved).await?;
    let mut m = bounded(metadata(&mut c, p, &target)).await?;
    let e = p.engine.as_str();
    let q = target.qualified(e);
    let mut keys = m
        .keys()
        .into_iter()
        .filter(|c| view.sort.as_ref().is_none_or(|(n, _)| n != &c.name))
        .map(|c| quote(e, &c.name))
        .collect::<Vec<_>>();
    if let Some((name, desc)) = &view.sort {
        let c = m
            .columns
            .iter()
            .find(|c| &c.name == name)
            .ok_or("Sort column no longer exists")?;
        if kind(e, &c.typ) == Kind::Unsupported {
            return Err("This data type cannot be sorted here".into());
        }
        keys.insert(
            0,
            format!("{} {}", quote(e, name), if *desc { "DESC" } else { "ASC" }),
        );
    }
    let filter = if let Some((name, v)) = &view.filter {
        let c = m
            .columns
            .iter()
            .find(|c| &c.name == name)
            .ok_or("Filter column no longer exists")?;
        let q = quote(e, name);
        match v {
            Value::Null => format!(" WHERE {q} IS NULL"),
            Value::Text(value) if kind(e, &c.typ) == Kind::Text => {
                if value.len() > 4096 || value.contains('\0') {
                    return Err("Invalid filter text".into());
                }
                let value = value
                    .replace('!', "!!")
                    .replace('%', "!%")
                    .replace('_', "!_")
                    .replace('[', "![");
                format!(
                    " WHERE {q} LIKE {} ESCAPE '!'",
                    string(e, &format!("%{value}%"))
                )
            }
            _ => format!(" WHERE {q}={}", literal(e, c, v)?),
        }
    } else {
        String::new()
    };
    let order = if keys.is_empty() {
        if e == "mssql" {
            " ORDER BY (SELECT NULL)".into()
        } else {
            String::new()
        }
    } else {
        format!(" ORDER BY {}", keys.join(", "))
    };
    let limit = PAGE + 1;
    let sql = match e {
        "mssql" => format!(
            "SELECT * FROM {q}{filter}{order} OFFSET {offset} ROWS FETCH NEXT {limit} ROWS ONLY"
        ),
        "athena" => format!("SELECT * FROM {q}{filter}{order} OFFSET {offset} ROWS LIMIT {limit}"),
        _ => format!("SELECT * FROM {q}{filter}{order} LIMIT {limit} OFFSET {offset}"),
    };
    let mut result = bounded(c.query(&sql, limit)).await?;
    if result.columns.is_empty() {
        result.columns = m.columns.iter().map(|c| c.name.clone()).collect();
    }
    if result.columns != m.columns.iter().map(|c| c.name.clone()).collect::<Vec<_>>() {
        m.reason = "Column metadata does not match the result".into();
    }
    let has_next = result.rows.len() > PAGE;
    result.rows.truncate(PAGE);
    result.truncated = false;
    result.elapsed_ms = start.elapsed().as_millis();
    let mut grid = Grid::new(target, m, offset, has_next);
    grid.view = view;
    Ok(Loaded { grid, result })
}
pub enum Outcome {
    Committed,
    RolledBack(String),
    Uncertain(String),
}
pub async fn save(
    p: &Profile,
    s: Secrets,
    saved: bool,
    g: &Grid,
    statements: Vec<String>,
) -> Outcome {
    if p.read_only || p.id != g.target.profile || !g.writable() || statements.is_empty() {
        return Outcome::RolledBack("Invalid or non-writable batch".into());
    }
    let e = p.engine.as_str();
    let mut c = match connect(p, s, saved).await {
        Ok(c) => c,
        Err(e) => return Outcome::RolledBack(e),
    };
    let (begin, commit, rollback) = match e {
        "sqlite" => ("BEGIN IMMEDIATE", "COMMIT", "ROLLBACK"),
        "mysql" | "mariadb" => ("START TRANSACTION", "COMMIT", "ROLLBACK"),
        "mssql" => (
            "BEGIN TRANSACTION",
            "COMMIT TRANSACTION",
            "ROLLBACK TRANSACTION",
        ),
        "postgres" => ("BEGIN", "COMMIT", "ROLLBACK"),
        _ => return Outcome::RolledBack("Transactions unavailable".into()),
    };
    if let Err(e) = bounded(c.query(begin, 1)).await {
        return Outcome::RolledBack(e);
    }
    let result:Result<(),String>=async{
        // Acquire a table metadata lock before revalidating its structure in this transaction.
        if e=="postgres" {bounded(c.query(&format!("LOCK TABLE {} IN ROW EXCLUSIVE MODE",g.target.qualified(e)),1)).await?;}
        else if e=="mssql" {bounded(c.query(&format!("SELECT TOP (1) 1 FROM {} WITH (TABLOCK,HOLDLOCK)",g.target.qualified(e)),1)).await?;}
        else {bounded(c.query(&format!("SELECT * FROM {} WHERE 1=0",g.target.qualified(e)),1)).await?;}
        let actual=bounded(metadata(&mut c,p,&g.target)).await?;
        if actual!=g.meta {return Err("Table structure changed. Discard and reload before editing.".into())}
        for sql in statements {
            let n=bounded(c.execute_grid_mutation(&sql)).await?;
            if n!=1{return Err(format!("Expected exactly one affected row, got {n}. A record may have changed since loading."))}
        }
        Ok(())
    }.await;
    if let Err(e) = result {
        return match bounded(c.query(rollback, 1)).await {
            Ok(_) => Outcome::RolledBack(e),
            Err(r) => Outcome::Uncertain(format!("{e}; rollback could not be verified: {r}")),
        };
    }
    match bounded(c.query(commit, 1)).await {
        Ok(_) => Outcome::Committed,
        Err(e) => Outcome::Uncertain(format!("Commit not verified: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sqlx::{
        sqlite::{SqliteConnectOptions, SqliteConnection},
        Connection,
    };

    fn profile(engine: &str, db: &str, port: u16) -> Profile {
        serde_json::from_value(json!({"id":"fixture","name":"Fixture","engine":engine,"host":"127.0.0.1","port":port,"database":db,"user":"dado","tls":false,"readOnly":false,"ssh":null})).unwrap()
    }
    fn target(p: &Profile, database: &str, schema: &str, name: &str) -> Target {
        Target {
            profile: p.id.clone(),
            database: database.into(),
            schema: schema.into(),
            name: name.into(),
        }
    }
    fn secret() -> Secrets {
        Secrets {
            password: "dado-ci-fixture".into(),
            ssh_password: String::new(),
        }
    }
    async fn sqlite() -> (tempfile::TempDir, Profile, db::Session) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("grid.sqlite");
        let p = profile("sqlite", path.to_str().unwrap(), 0);
        let mut c = SqliteConnection::connect_with(
            &SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true),
        )
        .await
        .unwrap();
        sqlx::query("CREATE TABLE \"inventory.v2\"(id INTEGER PRIMARY KEY, title TEXT NOT NULL, quantity INTEGER NOT NULL DEFAULT 0, notes TEXT)").execute(&mut c).await.unwrap();
        sqlx::query("INSERT INTO \"inventory.v2\" VALUES (1,'one',5,NULL),(2,'two',3,'old'),(3,'three',2,'')").execute(&mut c).await.unwrap();
        c.close().await.unwrap();
        let session = db::Session::connect(&p, &Secrets::default()).await.unwrap();
        (dir, p, session)
    }
    #[tokio::test]
    async fn sqlite_staged_edit_insert_duplicate_delete_and_unicode() {
        let (_dir, p, mut c) = sqlite().await;
        let t = target(&p, "fixture", "", "inventory.v2");
        let Loaded { mut grid, result } = load(&p, Secrets::default(), false, t.clone(), 0)
            .await
            .unwrap();
        assert!(grid.writable(), "{:?}", grid.meta);
        assert!(!grid.editable(&result, 0, 0, "sqlite"));
        let payload = "O'Reilly\\ 🎲'); DROP TABLE x; --";
        grid.set(&result, 0, 1, "sqlite", Value::Text(payload.into()))
            .unwrap();
        grid.set(&result, 0, 3, "sqlite", Value::Text("".into()))
            .unwrap();
        grid.set(&result, 1, 3, "sqlite", Value::Null).unwrap();
        grid.delete(&result, 2, "sqlite").unwrap();
        let i = result.rows.len() + grid.duplicate(&result, 0, "sqlite").unwrap();
        grid.set(&result, i, 1, "sqlite", Value::Text("copy".into()))
            .unwrap();
        let j = result.rows.len() + grid.add().unwrap();
        grid.set(&result, j, 1, "sqlite", Value::Text("new".into()))
            .unwrap();
        assert_eq!(grid.count(), 5);
        let sql = grid.statements(&result, "sqlite").unwrap();
        assert!(matches!(
            save(&p, Secrets::default(), false, &grid, sql).await,
            Outcome::Committed
        ));
        let r = load(&p, Secrets::default(), false, t, 0)
            .await
            .unwrap()
            .result;
        assert_eq!(r.rows.len(), 4);
        assert_eq!(r.rows[0][1].as_deref(), Some(payload));
        assert_eq!(r.rows[0][3].as_deref(), Some(""));
        assert_eq!(r.rows[1][3], None);
        assert_eq!(r.rows[2][1].as_deref(), Some("copy"));
        assert_eq!(r.rows[3][2].as_deref(), Some("0"));
        let r = c
            .query("SELECT COUNT(*) FROM main.\"inventory.v2\"", 1)
            .await
            .unwrap();
        assert_eq!(r.rows[0][0].as_deref(), Some("4"));
    }
    #[tokio::test]
    async fn conflicts_roll_back_entire_batch() {
        let (_dir, p, mut c) = sqlite().await;
        let t = target(&p, "fixture", "", "inventory.v2");
        let Loaded { mut grid, result } = load(&p, Secrets::default(), false, t.clone(), 0)
            .await
            .unwrap();
        grid.set(&result, 0, 1, "sqlite", Value::Text("first".into()))
            .unwrap();
        grid.set(&result, 1, 1, "sqlite", Value::Text("second".into()))
            .unwrap();
        c.query(
            "UPDATE main.\"inventory.v2\" SET title='other' WHERE id=2",
            1,
        )
        .await
        .unwrap();
        let sql = grid.statements(&result, "sqlite").unwrap();
        assert!(matches!(
            save(&p, Secrets::default(), false, &grid, sql).await,
            Outcome::RolledBack(_)
        ));
        let r = load(&p, Secrets::default(), false, t, 0)
            .await
            .unwrap()
            .result;
        assert_eq!(r.rows[0][1].as_deref(), Some("one"));
        assert_eq!(r.rows[1][1].as_deref(), Some("other"));
    }
    #[tokio::test]
    async fn composite_keys_empty_tables_and_readonly() {
        let (_dir, mut p, mut c) = sqlite().await;
        c.query(
            "CREATE TABLE composite(a TEXT,b INTEGER,value TEXT,PRIMARY KEY(a,b)) WITHOUT ROWID",
            1,
        )
        .await
        .unwrap();
        c.query("CREATE TABLE no_key(a TEXT)", 1).await.unwrap();
        c.query(
            "CREATE VIEW inventory_view AS SELECT * FROM \"inventory.v2\"",
            1,
        )
        .await
        .unwrap();
        let t = target(&p, "fixture", "", "composite");
        let Loaded { mut grid, result } = load(&p, Secrets::default(), false, t.clone(), 0)
            .await
            .unwrap();
        assert!(grid.writable());
        assert_eq!(result.columns, ["a", "b", "value"]);
        let row = grid.add().unwrap();
        assert!(grid.statements(&result, "sqlite").is_err());
        grid.set(&result, row, 0, "sqlite", Value::Text("key'".into()))
            .unwrap();
        grid.set(&result, row, 1, "sqlite", Value::Text("2".into()))
            .unwrap();
        let sql = grid.statements(&result, "sqlite").unwrap();
        assert!(matches!(
            save(&p, Secrets::default(), false, &grid, sql).await,
            Outcome::Committed
        ));
        for n in ["no_key", "inventory_view"] {
            assert!(!load(
                &p,
                Secrets::default(),
                false,
                target(&p, "fixture", "", n),
                0
            )
            .await
            .unwrap()
            .grid
            .writable());
        }
        p.read_only = true;
        assert!(!load(&p, Secrets::default(), false, t, 0)
            .await
            .unwrap()
            .grid
            .writable());
    }
    #[tokio::test]
    async fn pages_and_schema_changes() {
        let (_dir, p, mut c) = sqlite().await;
        c.query("WITH RECURSIVE seq(x) AS (SELECT 10 UNION ALL SELECT x+1 FROM seq WHERE x<120) INSERT INTO \"inventory.v2\"(id,title) SELECT x,'item' FROM seq",1).await.unwrap();
        let t = target(&p, "fixture", "", "inventory.v2");
        let a = load(&p, Secrets::default(), false, t.clone(), 0)
            .await
            .unwrap();
        assert_eq!(a.result.rows.len(), PAGE);
        assert!(a.grid.has_next);
        let Loaded { mut grid, result } =
            load(&p, Secrets::default(), false, t, 100).await.unwrap();
        assert_eq!(result.rows.len(), 14);
        assert!(!grid.has_next);
        grid.set(&result, 0, 1, "sqlite", Value::Text("changed".into()))
            .unwrap();
        c.query("ALTER TABLE \"inventory.v2\" ADD COLUMN new_column TEXT", 1)
            .await
            .unwrap();
        let sql = grid.statements(&result, "sqlite").unwrap();
        assert!(matches!(
            save(&p, Secrets::default(), false, &grid, sql).await,
            Outcome::RolledBack(_)
        ));
    }
    #[tokio::test]
    async fn typed_filters_and_sorting() {
        let (_dir, p, _c) = sqlite().await;
        let t = target(&p, "fixture", "", "inventory.v2");
        let view = View {
            sort: Some(("quantity".into(), false)),
            filter: Some(("title".into(), Value::Text("t".into()))),
        };
        let r = load_view(&p, Secrets::default(), false, t.clone(), 0, view)
            .await
            .unwrap()
            .result;
        assert_eq!(r.rows.len(), 2);
        assert_eq!(r.rows[0][1].as_deref(), Some("three"));
        let view = View {
            sort: None,
            filter: Some(("title".into(), Value::Text("%".into()))),
        };
        assert!(load_view(&p, Secrets::default(), false, t.clone(), 0, view)
            .await
            .unwrap()
            .result
            .rows
            .is_empty());
        let view = View {
            sort: None,
            filter: Some(("notes".into(), Value::Null)),
        };
        assert_eq!(
            load_view(&p, Secrets::default(), false, t, 0, view)
                .await
                .unwrap()
                .result
                .rows
                .len(),
            1
        );
    }
    async fn server_edit(engine: &str, port: u16, env: &str) {
        if std::env::var(env).ok().as_deref() != Some("1") {
            return;
        }
        let p = profile(engine, "sample", port);
        let mut c = db::Session::connect(&p, &secret()).await.unwrap();
        let schema = if engine == "postgres" { "public" } else { "" };
        let t = target(&p, "sample", schema, "grid_fixture");
        let q = t.qualified(engine);
        c.query(
            &format!(
                "CREATE TABLE {q}(id INT PRIMARY KEY, name VARCHAR(100) NOT NULL, n INT DEFAULT 0)"
            ),
            1,
        )
        .await
        .unwrap();
        c.query(
            &format!("INSERT INTO {q}(id,name) VALUES (1,'one'),(2,'two')"),
            1,
        )
        .await
        .unwrap();
        let Loaded { mut grid, result } = load(&p, secret(), false, t.clone(), 0).await.unwrap();
        assert!(grid.writable(), "{:?}", grid.meta);
        grid.set(&result, 0, 1, engine, Value::Text("quote ' 🎲".into()))
            .unwrap();
        grid.delete(&result, 1, engine).unwrap();
        let row = result.rows.len() + grid.add().unwrap();
        grid.set(&result, row, 0, engine, Value::Text("3".into()))
            .unwrap();
        grid.set(&result, row, 1, engine, Value::Text("new".into()))
            .unwrap();
        let sql = grid.statements(&result, engine).unwrap();
        match save(&p, secret(), false, &grid, sql).await {
            Outcome::Committed => {}
            Outcome::RolledBack(e) | Outcome::Uncertain(e) => panic!("{e}"),
        };
        let r = load(&p, secret(), false, t, 0).await.unwrap().result;
        assert_eq!(r.rows.len(), 2);
        assert_eq!(r.rows[0][1].as_deref(), Some("quote ' 🎲"));
        assert_eq!(r.rows[1][0].as_deref(), Some("3"));
    }
    #[tokio::test]
    async fn mariadb_staged_edit() {
        server_edit("mariadb", 3307, "DADO_MARIADB_TEST").await
    }
    #[tokio::test]
    async fn postgres_staged_edit() {
        server_edit("postgres", 5433, "DADO_POSTGRES_TEST").await
    }
}
