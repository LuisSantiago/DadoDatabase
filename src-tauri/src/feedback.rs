use serde_json::{json,Value};
fn payload(kind:&str,title:&str,description:&str,email:&str,version:&str,platform:&str,lang:&str,engine:&str)->Result<Value,String>{
 if !matches!(kind,"bugs"|"feature_requests"|"contacts"){return Err("Unsupported feedback category".into())}
 if title.trim().is_empty()||title.chars().count()>180||description.trim().is_empty()||description.chars().count()>6000||email.len()>254{return Err("Invalid feedback fields".into())}
 if kind=="contacts"&&email.trim().is_empty(){return Err("Email required for contact".into())}
 // Only the previously documented common API fields are used; optional
 // metadata is appended to the message rather than inventing API columns.
 let body=format!("{}\n\n{}Language: {}\nEngine: {}\nSent: {}",description.trim(),if email.trim().is_empty(){String::new()}else{format!("Reply email: {}\n",email.trim())},lang.chars().take(16).collect::<String>(),engine.chars().take(24).collect::<String>(),chrono::Utc::now().to_rfc3339());
 Ok(json!({"app_id":2,"title":title.trim(),"description":body,"app_version":version,"platform":platform}))
}
#[tauri::command]
pub async fn submit_feedback(kind:String,title:String,description:String,email:String,language:String,engine:String)->Result<(),String>{
 let os=os_info::get();
 let platform=format!("{} {} ({})",os.os_type(),os.version(),std::env::consts::ARCH);
 let data=payload(&kind,&title,&description,&email,env!("CARGO_PKG_VERSION"),&platform,&language,&engine)?;
 let url=format!("https://dadoapi.in.com.es/api/records/v1/{kind}");
 let client=reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"Cannot initialize feedback transport")?;
 let res=client.post(url).json(&data).send().await.map_err(|_|"Could not reach feedback API. Check the connection before retrying.")?;
 if !res.status().is_success(){return Err(format!("Feedback API returned HTTP {}. No automatic retry.",res.status().as_u16()))}
 Ok(())
}
#[cfg(test)]mod tests{use super::*;#[test]fn feedback_contract(){let p=payload("bugs","title","body","","0.9.0","Windows x64","en","sqlite").unwrap();assert_eq!(p["app_id"],2);assert_eq!(p["app_version"],"0.9.0");assert_eq!(p["platform"],"Windows x64");assert!(payload("invalid","t","d","","v","os","en","").is_err());assert!(payload("contacts","t","d","","v","os","en","").is_err());}}
