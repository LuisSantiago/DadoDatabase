// AWS CLI v2 uses the user's credential chain, including SSO and named profiles.
use crate::{Profile,ResultSet};
use serde::Deserialize;
use serde_json::{json,Value};
use std::time::Duration;
use tokio::process::Command;

#[derive(Clone,Debug,Deserialize,PartialEq)]
#[serde(rename_all="camelCase")]
pub struct Config{pub region:String,pub profile:String,pub catalog:String,pub workgroup:String,pub output:String}
pub struct Client{config:Config,database:String}
impl Client{
 pub async fn connect(p:&Profile)->Result<Self,String>{
  let config=p.aws.clone().ok_or("Configure AWS region, profile and workgroup.")?;
  if config.region.trim().is_empty()||config.catalog.trim().is_empty()||config.workgroup.trim().is_empty(){return Err("Region, catalog and workgroup are required.".into())}
  if !config.output.is_empty()&&!config.output.starts_with("s3://"){return Err("Athena results location must begin with s3://.".into())}
  let c=Self{config,database:p.database.clone()};
  c.call("get-work-group",json!({"WorkGroup":c.config.workgroup})).await?;
  Ok(c)
 }
 async fn call(&self,action:&str,input:Value)->Result<Value,String>{
  let mut cmd=Command::new("aws");
  cmd.kill_on_drop(true).args(["--no-cli-pager","--no-cli-auto-prompt","--output","json","--region",&self.config.region]);
  if !self.config.profile.trim().is_empty(){cmd.arg("--profile").arg(&self.config.profile);}
  cmd.args(["athena",action,"--no-paginate","--cli-input-json"]).arg(input.to_string());
  #[cfg(windows)] {cmd.creation_flags(0x08000000);}
  let out=cmd.output().await.map_err(|e|format!("Cannot run AWS CLI v2. Install it and verify aws --version: {e}"))?;
  if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).chars().take(2000).collect())}
  serde_json::from_slice(&out.stdout).map_err(|e|format!("Invalid Athena response: {e}"))
 }
 pub async fn query(&self,sql:&str,max:usize)->Result<ResultSet,String>{
  let mut input=json!({"QueryString":sql,"QueryExecutionContext":{"Catalog":self.config.catalog,"Database":self.database},"WorkGroup":self.config.workgroup});
  if !self.config.output.trim().is_empty(){input["ResultConfiguration"]=json!({"OutputLocation":self.config.output});}
  let start=self.call("start-query-execution",input).await?;
  let id=start["QueryExecutionId"].as_str().ok_or("Missing Athena query execution ID.")?;
  loop{
   let q=self.call("get-query-execution",json!({"QueryExecutionId":id})).await?;
   let status=&q["QueryExecution"]["Status"];
   match status["State"].as_str(){
    Some("SUCCEEDED")=>break,
    Some("FAILED"|"CANCELLED")=>return Err(format!("Athena query {id}: {}",status["StateChangeReason"].as_str().unwrap_or("query did not succeed"))),
    Some("QUEUED"|"RUNNING")=>tokio::time::sleep(Duration::from_millis(650)).await,
    _=>return Err(format!("Unknown Athena query state: {id}"))
   }
  }
  let mut result=ResultSet::default();let mut token=None::<String>;let mut first=true;
  loop{
   let mut input=json!({"QueryExecutionId":id,"MaxResults":1000});
   if let Some(t)=token.take(){input["NextToken"]=json!(t);}
   let page=self.call("get-query-results",input).await?;
   if first{
    result.columns=page["ResultSet"]["ResultSetMetadata"]["ColumnInfo"].as_array().map(|cols|cols.iter().map(|c|c["Name"].as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
    result.affected=page["UpdateCount"].as_u64().unwrap_or(0);
   }
   if let Some(rows)=page["ResultSet"]["Rows"].as_array(){
    for (i,row) in rows.iter().enumerate(){
     // Athena's first result row is the column header, only on the first page.
     if first&&i==0&&!result.columns.is_empty(){continue}
     if result.rows.len()>=max{result.truncated=true;break}
     let data=row["Data"].as_array();
     result.rows.push((0..result.columns.len()).map(|i|data.and_then(|d|d.get(i)).and_then(|v|v["VarCharValue"].as_str()).map(str::to_owned)).collect());
    }
   }
   first=false;
   token=page["NextToken"].as_str().map(str::to_owned);
   if result.rows.len()>=max&&token.is_some(){result.truncated=true;}
   if token.is_none()||result.truncated{break}
  }
  Ok(result)
 }
}
