use crate::{err,Profile,Secrets,ResultSet,tunnel};
use sqlx::{Connection,Row,Column,ValueRef,Either,Executor,postgres::{PgConnectOptions,PgConnection,PgSslMode},mysql::{MySqlConnectOptions,MySqlConnection,MySqlSslMode},sqlite::{SqliteConnectOptions,SqliteConnection}};
use futures_util::TryStreamExt;
use tokio_util::compat::TokioAsyncWriteCompatExt;

fn bytes(b:Vec<u8>)->String { let mut s=String::from("0x");for x in b.iter().take(128){use std::fmt::Write;let _=write!(s,"{x:02x}");}if b.len()>128{s.push_str("…");}s }
macro_rules! value {
    ($row:expr,$i:expr; $($ty:ty),*) => {{
        if $row.try_get_raw($i).map(|v|v.is_null()).unwrap_or(false){None}
        else {
            let mut out:Option<String>=None;
            $(if out.is_none(){if let Ok(v)=$row.try_get::<$ty,_>($i){out=Some(v.to_string());}})*
            if out.is_none(){if let Ok(v)=$row.try_get::<Vec<u8>,_>($i){out=Some(bytes(v));}}
            Some(out.unwrap_or_else(|| format!("[tipo no representado: {}]", sqlx::TypeInfo::name($row.columns()[$i].type_info()))))
        }
    }};
}
macro_rules! collect {
    ($conn:expr,$sql:expr,$max:expr; $($ty:ty),*) => {{
        let mut result=ResultSet::default();
        let mut stream=$conn.fetch_many(sqlx::query($sql));
        while let Some(item)=stream.try_next().await.map_err(err)?{
            match item {
                Either::Left(q)=>result.affected+=q.rows_affected(),
                Either::Right(row)=>{
                    let cols:Vec<String>=row.columns().iter().map(|c|c.name().to_owned()).collect();
                    if result.columns.is_empty(){result.columns=cols.clone();}
                    if cols!=result.columns || result.rows.len()>=$max {result.truncated=true;continue;}
                    result.rows.push((0..cols.len()).map(|i|value!(row,i; $($ty),*)).collect());
                }
            }
        }
        Ok(result)
    }};
}
pub enum Driver {
    Athena(crate::athena::Client),
    Sqlite(SqliteConnection),
    Postgres(PgConnection),
    Mysql(MySqlConnection),
    Mssql(tiberius::Client<tokio_util::compat::Compat<tokio::net::TcpStream>>),
}
pub struct Session {
    driver: Driver,
    // Drop the database driver before its forwarding socket.
    _tunnel: Option<tunnel::Tunnel>,
    read_only: bool,
}
impl Session {
    pub async fn connect(p:&Profile,s:&Secrets)->Result<Self,String>{
        if p.engine=="athena"{
            if p.ssh.is_some(){return Err("Athena uses HTTPS and AWS CLI credentials, not SSH.".into());}
            let client=crate::athena::Client::connect(p).await?;
            return Ok(Self{driver:Driver::Athena(client),_tunnel:None,read_only:p.read_only});
        }
        if p.engine=="sqlite" {
            if p.ssh.is_some(){return Err("Remote SQLite is not supported; select a local file.".into());}
            let opts=SqliteConnectOptions::new().filename(&p.database).read_only(p.read_only).create_if_missing(false);
            let c=SqliteConnection::connect_with(&opts).await.map_err(err)?;
            return Ok(Self{driver:Driver::Sqlite(c),_tunnel:None,read_only:p.read_only});
        }
        let tunnel=match p.ssh.clone(){Some(ssh)=>Some(tunnel::open(ssh,s.ssh_password.clone(),p.host.clone(),p.port).await?),None=>None};
        let (host,port)=match &tunnel{Some(t)=>("127.0.0.1",t.port),None=>(p.host.as_str(),p.port)};
        let driver=match p.engine.as_str(){
            "postgres"=>{
                let opts=PgConnectOptions::new().host(host).port(port).username(&p.user).password(&s.password).database(&p.database).ssl_mode(if p.tls{PgSslMode::VerifyFull}else{PgSslMode::Disable});
                Driver::Postgres(PgConnection::connect_with(&opts).await.map_err(err)?)
            },
            "mysql"|"mariadb"=>{
                let mut opts=MySqlConnectOptions::new().host(host).port(port).username(&p.user).password(&s.password).ssl_mode(if p.tls{MySqlSslMode::VerifyIdentity}else{MySqlSslMode::Disabled});
                if !p.database.trim().is_empty(){opts=opts.database(&p.database);}
                Driver::Mysql(MySqlConnection::connect_with(&opts).await.map_err(err)?)
            },
            "mssql"=>{
                let mut cfg=tiberius::Config::new();cfg.host(&p.host);cfg.port(p.port);cfg.database(&p.database);
                cfg.authentication(tiberius::AuthMethod::sql_server(&p.user,&s.password));
                cfg.encryption(if p.tls{tiberius::EncryptionLevel::Required}else{tiberius::EncryptionLevel::Off});
                let tcp=tokio::net::TcpStream::connect((host,port)).await.map_err(err)?;tcp.set_nodelay(true).map_err(err)?;
                Driver::Mssql(tiberius::Client::connect(cfg,tcp.compat_write()).await.map_err(err)?)
            },
            _=>return Err("Unknown database engine".into())
        };
        Ok(Self{driver,_tunnel:tunnel,read_only:p.read_only})
    }
    #[allow(dead_code)]
    pub async fn execute_grid_mutation(&mut self, sql: &str) -> Result<u64, String> {
        if self.read_only { return Err("Read-only connection".into()); }
        match &mut self.driver {
            Driver::Sqlite(c) => sqlx::query(sql).execute(&mut *c).await.map(|r|r.rows_affected()).map_err(err),
            Driver::Postgres(c) => sqlx::query(sql).execute(&mut *c).await.map(|r|r.rows_affected()).map_err(err),
            Driver::Mysql(c) => sqlx::query(sql).execute(&mut *c).await.map(|r|r.rows_affected()).map_err(err),
            Driver::Mssql(c) => c.execute(sql, &[]).await.map(|r|r.total()).map_err(err),
            Driver::Athena(_) => Err("Athena grid is read-only".into()),
        }
    }
    pub async fn query(&mut self,sql:&str,max:usize)->Result<ResultSet,String>{
        match &mut self.driver{
            Driver::Athena(c)=>c.query(sql,max).await,
            Driver::Sqlite(c)=>collect!((&mut *c),sql,max; i64,f64,String,bool,chrono::NaiveDate,chrono::NaiveDateTime),
            Driver::Postgres(c)=>{
                if self.read_only{sqlx::query("BEGIN READ ONLY").execute(&mut *c).await.map_err(err)?;}
                let result:Result<ResultSet,String>=async {collect!((&mut *c),sql,max; bool,i16,i32,i64,f32,f64,bigdecimal::BigDecimal,String,uuid::Uuid,chrono::NaiveDate,chrono::NaiveTime,chrono::NaiveDateTime,chrono::DateTime<chrono::Utc>,serde_json::Value)}.await;
                if self.read_only{sqlx::query("ROLLBACK").execute(&mut *c).await.map_err(err)?;}
                result
            },
            Driver::Mysql(c)=>{
                if self.read_only{sqlx::query("START TRANSACTION READ ONLY").execute(&mut *c).await.map_err(err)?;}
                let result:Result<ResultSet,String>=async {collect!((&mut *c),sql,max; i8,i16,i32,i64,u8,u16,u32,u64,f32,f64,bigdecimal::BigDecimal,String,chrono::NaiveDate,chrono::NaiveTime,chrono::NaiveDateTime,chrono::DateTime<chrono::Utc>,serde_json::Value)}.await;
                if self.read_only{sqlx::query("ROLLBACK").execute(&mut *c).await.map_err(err)?;}
                result
            },
            Driver::Mssql(c)=>{
            let mut stream=c.simple_query(sql).await.map_err(err)?;
            let mut result=ResultSet::default();
            while let Some(item)=stream.try_next().await.map_err(err)?{
                match item{
                    tiberius::QueryItem::Metadata(m)=>{let cols:Vec<String>=m.columns().iter().map(|c|c.name().to_string()).collect();if result.columns.is_empty(){result.columns=cols;}else{result.truncated=true;}},
                    tiberius::QueryItem::Row(row)=>{
                        if result.rows.len()>=max || result.truncated{result.truncated=true;continue;}
                        let values=row.into_iter().map(|v| match v {
                            tiberius::ColumnData::String(x)=>x.map(|s|s.into_owned()),
                            tiberius::ColumnData::Binary(x)=>x.map(|s|bytes(s.into_owned())),
                            tiberius::ColumnData::I32(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::I64(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::I16(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::U8(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::F32(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::F64(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::Bit(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::Guid(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::Numeric(x)=>x.map(|v|bigdecimal::BigDecimal::new(v.value().into(),i64::from(v.scale())).to_string()),
                            tiberius::ColumnData::Xml(x)=>x.map(|v|v.to_string()),
                            tiberius::ColumnData::DateTime(None)|tiberius::ColumnData::SmallDateTime(None)|tiberius::ColumnData::DateTime2(None)|tiberius::ColumnData::DateTimeOffset(None)|tiberius::ColumnData::Time(None)|tiberius::ColumnData::Date(None)=>None,
                            other=>Some(format!("{other:?}"))
                        }).collect();
                        result.rows.push(values);
                    }
                }
            }
            Ok(result)
            }
        }
    }
}
#[cfg(test)]
pub async fn run(p:Profile,s:Secrets,sql:String)->Result<ResultSet,String>{
    Session::connect(&p,&s).await?.query(&sql,1000).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn sqlite_query_and_readonly() {
        let path=std::env::temp_dir().join(format!("dabase-test-{}-{}.sqlite",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let mut c=SqliteConnection::connect_with(&SqliteConnectOptions::new().filename(&path).create_if_missing(true)).await.unwrap();
        sqlx::query("CREATE TABLE example(id INTEGER, name TEXT)").execute(&mut c).await.unwrap();
        sqlx::query("INSERT INTO example VALUES (42,'hello'),(43,NULL)").execute(&mut c).await.unwrap();
        c.close().await.unwrap();
        let p=Profile{id:"test".into(),name:"test".into(),engine:"sqlite".into(),host:String::new(),port:0,database:path.to_string_lossy().into_owned(),user:String::new(),tls:false,read_only:true,ssh:None,allow_schema_changes:false,production:false,aws:None};
        let r=run(p.clone(),Secrets::default(),"SELECT * FROM example ORDER BY id".into()).await.unwrap();
        assert_eq!(r.columns,vec!["id","name"]);
        assert_eq!(r.rows,vec![vec![Some("42".into()),Some("hello".into())],vec![Some("43".into()),None]]);
        assert!(run(p,Secrets::default(),"DELETE FROM example".into()).await.is_err());
        let _=std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn mariadb_catalog_integration() {
        if std::env::var("DADO_MARIADB_TEST").ok().as_deref()!=Some("1"){return;}
        let p=Profile{id:"maria".into(),name:"maria".into(),engine:"mariadb".into(),host:"127.0.0.1".into(),port:3307,database:String::new(),user:"dado".into(),tls:false,read_only:false,ssh:None,allow_schema_changes:false,production:false,aws:None};
        let secrets=Secrets{password:"dado-ci-fixture".into(),ssh_password:String::new()};
        let mut conn=Session::connect(&p,&secrets).await.unwrap();
        let dbs=conn.query("SELECT CAST(SCHEMA_NAME AS CHAR CHARACTER SET utf8mb4) FROM information_schema.SCHEMATA WHERE SCHEMA_NAME='sample'",100).await.unwrap();
        assert_eq!(dbs.rows[0][0].as_deref(),Some("sample"));
        let tables=conn.query("SELECT CAST(TABLE_SCHEMA AS CHAR CHARACTER SET utf8mb4), CAST(TABLE_NAME AS CHAR CHARACTER SET utf8mb4) FROM information_schema.TABLES WHERE TABLE_SCHEMA='sample' ORDER BY TABLE_NAME",100).await.unwrap();
        assert!(tables.rows.iter().any(|r|r[0].as_deref()==Some("sample")&&r[1].as_deref()==Some("customers")));
        let source=include_str!("../../src/schema.ts");
        let line=source.lines().find(|l|l.contains("SELECT CAST(c.TABLE_SCHEMA AS CHAR CHARACTER SET utf8mb4)")).unwrap().trim();
        let sql=line.trim_start_matches('"').trim_end_matches(',').trim_end_matches('"');
        let metadata=conn.query(sql,1000).await.unwrap();
        assert!(metadata.rows.iter().any(|r|r[0].as_deref()==Some("sample")&&r[1].as_deref()==Some("customers")&&r[2].as_deref()==Some("id")&&r[6].as_deref()==Some("1")));
        let rows=conn.query("SHOW FULL COLUMNS FROM sample.customers",100).await.unwrap();
        assert!(!rows.rows.is_empty());
    }

    #[tokio::test]
    async fn postgres_catalog_and_schema_integration(){
        if std::env::var("DADO_POSTGRES_TEST").ok().as_deref()!=Some("1"){return;}
        let p=Profile{id:"pg".into(),name:"pg".into(),engine:"postgres".into(),host:"127.0.0.1".into(),port:5433,database:"sample".into(),user:"dado".into(),tls:false,read_only:false,ssh:None,allow_schema_changes:false,production:false,aws:None};
        let s=Secrets{password:"dado-ci-fixture".into(),ssh_password:String::new()};
        let mut c=Session::connect(&p,&s).await.unwrap();
        c.query("CREATE TYPE public.order_state AS ENUM ('new','paid')",100).await.unwrap();
        c.query("CREATE TABLE public.ui_columns (id bigint GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY, label varchar(50) UNIQUE, payload jsonb, status public.order_state, parent_id bigint REFERENCES public.ui_columns(id))",100).await.unwrap();
        let source=include_str!("../../src/schema.ts");
        let line=source.lines().find(|l|l.contains("SELECT n.nspname,c.relname,a.attname,pg_catalog.format_type")).unwrap().trim();
        let query=line.trim_start_matches('"').trim_end_matches(',').trim_end_matches('"');
        let info=c.query(query,2000).await.unwrap();
        let id=info.rows.iter().find(|r|r[1].as_deref()==Some("ui_columns")&&r[2].as_deref()==Some("id")).unwrap();
        assert_eq!(id[3].as_deref(),Some("bigint"));assert_eq!(id[6].as_deref(),Some("1"));assert_eq!(id[9].as_deref(),Some("1"));
        c.query("ALTER TABLE public.ui_columns ALTER COLUMN label TYPE varchar(120)",100).await.unwrap();
        c.query("INSERT INTO public.ui_columns(label,payload,status) VALUES ('first','{}','new')",100).await.unwrap();
        let r=c.query("SELECT label,status::text FROM public.ui_columns",100).await.unwrap();
        assert_eq!(r.rows[0][0].as_deref(),Some("first"));
        assert_eq!(r.rows[0][1].as_deref(),Some("new"));
    }
}
