use crate::{db,fill,Profile,Secrets,ResultSet,transactions::{self,Info,Kind}};
use std::{collections::HashMap,sync::atomic::{AtomicU64,Ordering},time::{Duration,Instant}};
use tokio::sync::Mutex;

struct Live { profile:Profile, session:db::Session, last:Instant }
struct Registry { live:HashMap<String,Live>, states:HashMap<String,String>, tx:HashMap<String,Info> }
pub struct Sessions { inner:Mutex<Registry>, operation:Mutex<()>, idle:AtomicU64 }
impl Sessions {
    pub fn new()->Self{Self{inner:Mutex::new(Registry{live:HashMap::new(),states:HashMap::new(),tx:HashMap::new()}),operation:Mutex::new(()),idle:AtomicU64::new(120)}}
    pub fn set_idle(&self,seconds:u64){self.idle.store(seconds.min(86400),Ordering::Relaxed);}
    fn expire(&self,r:&mut Registry){
        let seconds=self.idle.load(Ordering::Relaxed);
        if seconds==0{return}
        let ids:Vec<String>=r.live.iter().filter(|(id,l)|!r.tx.get(*id).map(Info::active).unwrap_or(false)&&l.last.elapsed()>=Duration::from_secs(seconds)).map(|(id,_)|id.clone()).collect();
        for id in ids{r.live.remove(&id);r.states.insert(id,"idle".into());}
    }
    pub async fn reap(&self){if let Ok(mut r)=self.inner.try_lock(){self.expire(&mut r);}}
    pub async fn status(&self)->HashMap<String,String>{
        let mut r=self.inner.lock().await;self.expire(&mut r);r.states.clone()
    }
    pub async fn transaction_status(&self)->HashMap<String,Info>{self.inner.lock().await.tx.clone()}
    pub async fn disconnect(&self,id:&str)->Result<(),String>{let _operation=self.operation.lock().await;let mut r=self.inner.lock().await;if r.tx.get(id).map(|t|t.active()||t.uncertain()).unwrap_or(false){return Err("Resolve the current transaction before disconnecting.".into())}r.live.remove(id);r.states.insert(id.into(),"disconnected".into());Ok(())}
    async fn connect(profile:&Profile,secrets:Secrets,use_saved:bool,seconds:u64)->Result<db::Session,String>{
        let s=fill(profile.id.clone(),secrets,use_saved).await?;
        tokio::time::timeout(Duration::from_secs(seconds),db::Session::connect(profile,&s)).await.map_err(|_|"Connection timed out".to_string())?
    }
    pub async fn reconnect(&self,profile:Profile,secrets:Secrets,use_saved:bool,seconds:u64)->Result<(),String>{
        let _operation=self.operation.lock().await;let id=profile.id.clone();
        {let mut r=self.inner.lock().await;if r.tx.get(&id).map(|t|t.active()||t.uncertain()).unwrap_or(false){return Err("Resolve the current transaction before reconnecting.".into())}r.live.remove(&id);r.states.insert(id.clone(),"busy".into());}
        let result=Self::connect(&profile,secrets,use_saved,seconds).await;
        let mut r=self.inner.lock().await;
        match result{
            Ok(session)=>{r.live.insert(id.clone(),Live{profile,session,last:Instant::now()});r.states.insert(id,"connected".into());Ok(())},
            Err(e)=>{r.states.insert(id,"lost".into());Err(e)}
        }
    }
    pub async fn query(&self,profile:Profile,secrets:Secrets,use_saved:bool,sql:&str,max:usize,connect:u64,query:u64,auto:bool)->Result<ResultSet,String>{
        let _operation=self.operation.lock().await;let id=profile.id.clone();
        // Keep the registry unlocked during I/O; other idle connections can expire.
        let kind=transactions::classify(sql,&profile.engine);
        let (previous,managed)={
            let mut r=self.inner.lock().await;self.expire(&mut r);
            let tx=r.tx.get(&id).cloned().unwrap_or_default();
            if tx.uncertain(){return Err("Transaction outcome uncertain. Verify the database and acknowledge it first.".into())}
            let managed=tx.active();
            if managed&&transactions::raw_control(sql){return Err("Use the Transactions panel for BEGIN, COMMIT and ROLLBACK.".into())}
            if managed&&kind==Kind::Other{return Err("Protected mode accepts single SELECT/INSERT/UPDATE/DELETE statements and supported metadata only. DDL, batches and advanced SQL require a separate reviewed connection.".into())}

            if r.live.get(&id).map(|x|x.profile!=profile).unwrap_or(false){if managed{return Err("Profile changed during a transaction.".into())}r.live.remove(&id);r.states.remove(&id);}
            if managed&&!r.live.contains_key(&id){r.tx.entry(id.clone()).or_default().lost();return Err("Transaction session lost. Verify server state.".into())}
            if !r.live.contains_key(&id)&&!auto&&r.states.contains_key(&id){return Err("Connection closed. Use Reconnect before running another query.".into());}
            let previous=r.live.remove(&id);r.states.insert(id.clone(),"busy".into());(previous,managed)
        };
        let mut live=match previous{
            Some(l)=>l,
            None=>match Self::connect(&profile,secrets,use_saved,connect).await{
                Ok(session)=>Live{profile,session,last:Instant::now()},
                Err(e)=>{self.inner.lock().await.states.insert(id,"lost".into());return Err(e)}
            }
        };
        let result=tokio::time::timeout(Duration::from_secs(query),live.session.query(sql,max)).await;
        let mut r=self.inner.lock().await;
        match result{
            Ok(Ok(value))=>{if managed{if let Kind::Write(operation)=kind{r.tx.entry(id.clone()).or_default().record(&operation,sql,value.affected);}}live.last=Instant::now();r.live.insert(id.clone(),live);r.states.insert(id,"connected".into());Ok(value)},
            Ok(Err(e))=>{if managed{r.tx.entry(id.clone()).or_default().lost();}r.states.insert(id,"lost".into());Err(e)},
            Err(_)=>{if managed{r.tx.entry(id.clone()).or_default().lost();}r.states.insert(id,"lost".into());Err("Query timed out; check server state before retrying. No query was retried.".into())}
        }
    }
    pub async fn transaction(&self,profile:Profile,secrets:Secrets,use_saved:bool,action:&str,connect:u64,query:u64)->Result<Info,String>{
        let _operation=self.operation.lock().await;let id=profile.id.clone();
        let previous={
            let mut r=self.inner.lock().await;self.expire(&mut r);
            let tx=r.tx.get(&id).cloned().unwrap_or_default();
            if action=="acknowledge"{
                if !tx.uncertain(){return Err("No uncertain transaction.".into())}
                let info=r.tx.entry(id).or_default();info.finish("acknowledged");return Ok(info.clone())
            }
            if profile.engine=="athena"{return Err("Athena does not provide client-managed SQL transactions.".into())}
            if profile.read_only{return Err("Transactions with writes require a writable connection.".into())}
            if tx.uncertain(){return Err("Verify the database and acknowledge the uncertain outcome first.".into())}
            if action=="begin"{if tx.active(){return Err("A transaction is already active.".into())}}
            else if action=="commit"||action=="rollback"{if !tx.active(){return Err("No managed transaction is active.".into())}}
            else{return Err("Unknown transaction action.".into())}
            if r.live.get(&id).map(|l|l.profile!=profile).unwrap_or(false){return Err("Reconnect with the saved profile before managing transactions.".into())}
            if tx.active()&&!r.live.contains_key(&id){r.tx.entry(id.clone()).or_default().lost();return Err("Transaction session lost.".into())}
            let l=r.live.remove(&id);r.states.insert(id.clone(),"busy".into());if action=="begin"{drop(l);None}else{l}
        };
        let mut live=match previous{
            Some(l)=>l,
            None=>match Self::connect(&profile,secrets,use_saved,connect).await{
                Ok(session)=>Live{profile,session,last:Instant::now()},
                Err(e)=>{self.inner.lock().await.states.insert(id,"lost".into());return Err(e)}
            }
        };
        // A managed BEGIN always starts on a fresh native session. An unmanaged
        // session may have altered autocommit or transaction settings; never
        // implicitly commit that session with START TRANSACTION.
        let sql=match (action,live.profile.engine.as_str()){
            ("begin","mysql"|"mariadb")=>"START TRANSACTION",
            ("begin","mssql")=>"BEGIN TRANSACTION",
            ("begin",_)=>"BEGIN",
            ("commit","mssql")=>"COMMIT TRANSACTION",
            ("commit",_)=>"COMMIT",
            ("rollback","mssql")=>"ROLLBACK TRANSACTION",
            _=>"ROLLBACK"
        };
        let result=tokio::time::timeout(Duration::from_secs(query),async{
            let value=live.session.query(sql,100).await?;
            if live.profile.engine=="mssql"{
                let state=live.session.query("SELECT @@TRANCOUNT AS tx_count, XACT_STATE() AS tx_state",10).await?;
                let expected=if action=="begin"{"1"}else{"0"};
                if state.rows.first().and_then(|row|row.first()).and_then(|x|x.as_deref())!=Some(expected) || state.rows.first().and_then(|row|row.get(1)).and_then(|x|x.as_deref())!=Some(expected){
                    return Err("SQL Server transaction state does not match the requested action.".into())
                }
            }
            Ok::<ResultSet,String>(value)
        }).await;
        let mut r=self.inner.lock().await;
        match result{
            Ok(Ok(_))=>{
                let info=r.tx.entry(id.clone()).or_default();
                if action=="begin"{info.begin()}else{info.finish(action)}
                let info=info.clone();
                live.last=Instant::now();r.live.insert(id.clone(),live);r.states.insert(id,"connected".into());Ok(info)
            },
            other=>{
                r.tx.entry(id.clone()).or_default().lost();r.states.insert(id,"lost".into());
                let detail=match other{Ok(Err(e))=>e,_=>"Transaction command timed out.".into()};
                Err(format!("{detail} Verify the database outcome. No transaction command was retried."))
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use sqlx::{Connection,sqlite::{SqliteConnectOptions,SqliteConnection}};
    #[tokio::test]
    async fn idle_reconnect_and_session_reuse(){
        let path=std::env::temp_dir().join(format!("dado-session-{}-{}.sqlite",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let c=SqliteConnection::connect_with(&SqliteConnectOptions::new().filename(&path).create_if_missing(true)).await.unwrap();c.close().await.unwrap();
        let p=Profile{id:"session".into(),name:"test".into(),engine:"sqlite".into(),host:String::new(),port:0,database:path.to_string_lossy().into_owned(),user:String::new(),tls:false,read_only:false,ssh:None,allow_schema_changes:false,production:false,aws:None};
        let r=Sessions::new();r.set_idle(1);
        r.query(p.clone(),Secrets::default(),false,"CREATE TEMP TABLE temp_test (id INTEGER)",100,5,5,true).await.unwrap();
        r.query(p.clone(),Secrets::default(),false,"INSERT INTO temp_test VALUES (42)",100,5,5,true).await.unwrap();
        let v=r.query(p.clone(),Secrets::default(),false,"SELECT id FROM temp_test",100,5,5,true).await.unwrap();assert_eq!(v.rows[0][0].as_deref(),Some("42"));
        {let mut guard=r.inner.lock().await;guard.live.get_mut("session").unwrap().last=Instant::now()-Duration::from_secs(2);}
        r.reap().await;assert_eq!(r.status().await.get("session").map(String::as_str),Some("idle"));
        assert!(r.query(p.clone(),Secrets::default(),false,"SELECT 1",100,5,5,false).await.is_err());
        r.reconnect(p.clone(),Secrets::default(),false,5).await.unwrap();
        assert_eq!(r.status().await.get("session").map(String::as_str),Some("connected"));
        r.disconnect("session").await.unwrap();let _=std::fs::remove_file(path);
    }
    #[tokio::test]
    async fn production_commit_rollback_and_idle_protection(){
        let path=std::env::temp_dir().join(format!("dado-tx-{}-{}.sqlite",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let mut observer=SqliteConnection::connect_with(&SqliteConnectOptions::new().filename(&path).create_if_missing(true)).await.unwrap();
        sqlx::query("CREATE TABLE sample(id INTEGER PRIMARY KEY)").execute(&mut observer).await.unwrap();
        let p=Profile{id:"prod".into(),name:"test".into(),engine:"sqlite".into(),host:String::new(),port:0,database:path.to_string_lossy().into_owned(),user:String::new(),tls:false,read_only:false,ssh:None,allow_schema_changes:false,production:true,aws:None};
        let r=Sessions::new();r.set_idle(1);
        r.query(p.clone(),Secrets::default(),false,"INSERT INTO sample VALUES (99)",100,5,5,true).await.unwrap();
        r.query(p.clone(),Secrets::default(),false,"DELETE FROM sample WHERE id=99",100,5,5,true).await.unwrap();
        r.transaction(p.clone(),Secrets::default(),false,"begin",5,5).await.unwrap();
        r.query(p.clone(),Secrets::default(),false,"INSERT INTO sample VALUES (1)",100,5,5,true).await.unwrap();
        assert_eq!(r.transaction_status().await["prod"].count,1);
        let count:i64=sqlx::query_scalar("SELECT count(*) FROM sample").fetch_one(&mut observer).await.unwrap();assert_eq!(count,0);
        {let mut guard=r.inner.lock().await;guard.live.get_mut("prod").unwrap().last=Instant::now()-Duration::from_secs(2);}
        r.reap().await;assert_eq!(r.status().await["prod"],"connected");assert!(r.disconnect("prod").await.is_err());
        assert!(r.query(p.clone(),Secrets::default(),false,"DROP TABLE sample",100,5,5,true).await.is_err());
        r.transaction(p.clone(),Secrets::default(),false,"rollback",5,5).await.unwrap();
        let count:i64=sqlx::query_scalar("SELECT count(*) FROM sample").fetch_one(&mut observer).await.unwrap();assert_eq!(count,0);
        r.transaction(p.clone(),Secrets::default(),false,"begin",5,5).await.unwrap();
        r.query(p.clone(),Secrets::default(),false,"INSERT INTO sample VALUES (2)",100,5,5,true).await.unwrap();
        r.transaction(p,Secrets::default(),false,"commit",5,5).await.unwrap();
        let count:i64=sqlx::query_scalar("SELECT count(*) FROM sample").fetch_one(&mut observer).await.unwrap();assert_eq!(count,1);
        assert_eq!(r.transaction_status().await["prod"].events[0].action,"commit");
        r.disconnect("prod").await.unwrap();observer.close().await.unwrap();let _=std::fs::remove_file(path);
    }
}
