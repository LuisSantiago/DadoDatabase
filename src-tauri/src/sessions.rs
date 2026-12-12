use crate::{db,fill,Profile,Secrets,ResultSet};
use std::{collections::HashMap,sync::atomic::{AtomicU64,Ordering},time::{Duration,Instant}};
use tokio::sync::Mutex;

struct Live { profile:Profile, session:db::Session, last:Instant }
struct Registry { live:HashMap<String,Live>, states:HashMap<String,String> }
pub struct Sessions { inner:Mutex<Registry>, operation:Mutex<()>, idle:AtomicU64 }
impl Sessions {
    pub fn new()->Self{Self{inner:Mutex::new(Registry{live:HashMap::new(),states:HashMap::new()}),operation:Mutex::new(()),idle:AtomicU64::new(120)}}
    pub fn set_idle(&self,seconds:u64){self.idle.store(seconds.min(86400),Ordering::Relaxed);}
    fn expire(&self,r:&mut Registry){
        let seconds=self.idle.load(Ordering::Relaxed);
        if seconds==0{return}
        let ids:Vec<String>=r.live.iter().filter(|(_,l)|l.last.elapsed()>=Duration::from_secs(seconds)).map(|(id,_)|id.clone()).collect();
        for id in ids{r.live.remove(&id);r.states.insert(id,"idle".into());}
    }
    pub async fn reap(&self){if let Ok(mut r)=self.inner.try_lock(){self.expire(&mut r);}}
    pub async fn status(&self)->HashMap<String,String>{
        let mut r=self.inner.lock().await;self.expire(&mut r);r.states.clone()
    }
    pub async fn disconnect(&self,id:&str){let _operation=self.operation.lock().await;let mut r=self.inner.lock().await;r.live.remove(id);r.states.insert(id.into(),"disconnected".into());}
    async fn connect(profile:&Profile,secrets:Secrets,use_saved:bool,seconds:u64)->Result<db::Session,String>{
        let s=fill(profile.id.clone(),secrets,use_saved).await?;
        tokio::time::timeout(Duration::from_secs(seconds),db::Session::connect(profile,&s)).await.map_err(|_|"Connection timed out".to_string())?
    }
    pub async fn reconnect(&self,profile:Profile,secrets:Secrets,use_saved:bool,seconds:u64)->Result<(),String>{
        let _operation=self.operation.lock().await;let id=profile.id.clone();
        {let mut r=self.inner.lock().await;r.live.remove(&id);r.states.insert(id.clone(),"busy".into());}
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
        let previous={
            let mut r=self.inner.lock().await;self.expire(&mut r);
            if r.live.get(&id).map(|x|x.profile!=profile).unwrap_or(false){r.live.remove(&id);r.states.remove(&id);}
            if !r.live.contains_key(&id)&&!auto&&r.states.contains_key(&id){return Err("Connection closed. Use Reconnect before running another query.".into());}
            let previous=r.live.remove(&id);r.states.insert(id.clone(),"busy".into());previous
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
            Ok(Ok(value))=>{live.last=Instant::now();r.live.insert(id.clone(),live);r.states.insert(id,"connected".into());Ok(value)},
            Ok(Err(e))=>{r.states.insert(id,"lost".into());Err(e)},
            Err(_)=>{r.states.insert(id,"lost".into());Err("Query timed out; check server state before retrying. No query was retried.".into())}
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
        let p=Profile{id:"session".into(),name:"test".into(),engine:"sqlite".into(),host:String::new(),port:0,database:path.to_string_lossy().into_owned(),user:String::new(),tls:false,read_only:false,ssh:None,allow_schema_changes:false};
        let r=Sessions::new();r.set_idle(1);
        r.query(p.clone(),Secrets::default(),false,"CREATE TEMP TABLE temp_test (id INTEGER)",100,5,5,true).await.unwrap();
        r.query(p.clone(),Secrets::default(),false,"INSERT INTO temp_test VALUES (42)",100,5,5,true).await.unwrap();
        let v=r.query(p.clone(),Secrets::default(),false,"SELECT id FROM temp_test",100,5,5,true).await.unwrap();assert_eq!(v.rows[0][0].as_deref(),Some("42"));
        {let mut guard=r.inner.lock().await;guard.live.get_mut("session").unwrap().last=Instant::now()-Duration::from_secs(2);}
        r.reap().await;assert_eq!(r.status().await.get("session").map(String::as_str),Some("idle"));
        assert!(r.query(p.clone(),Secrets::default(),false,"SELECT 1",100,5,5,false).await.is_err());
        r.reconnect(p.clone(),Secrets::default(),false,5).await.unwrap();
        assert_eq!(r.status().await.get("session").map(String::as_str),Some("connected"));
        r.disconnect("session").await;let _=std::fs::remove_file(path);
    }
}
