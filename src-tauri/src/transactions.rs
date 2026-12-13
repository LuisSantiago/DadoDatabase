use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
pub struct Pending { pub operation:String, pub sql:String, pub at:String, pub affected:u64 }
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
pub struct Event { pub action:String, pub at:String, pub statements:u64, pub sql:Vec<String> }
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all="camelCase")]
pub struct Info {
 pub state:String, pub started_at:Option<String>, pub count:u64, pub pending:Vec<Pending>, pub events:Vec<Event>
}
fn now()->String{chrono::Utc::now().to_rfc3339()}
impl Default for Info{fn default()->Self{Self{state:"none".into(),started_at:None,count:0,pending:Vec::new(),events:Vec::new()}}}
impl Info{
 pub fn active(&self)->bool{self.state=="active"}
 pub fn uncertain(&self)->bool{self.state=="uncertain"}
 pub fn event(&mut self,action:&str){self.events.insert(0,Event{action:action.into(),at:now(),statements:self.count,sql:self.pending.iter().take(20).map(|p|p.sql.clone()).collect()});self.events.truncate(50);}
 pub fn begin(&mut self){self.state="active".into();self.started_at=Some(now());self.count=0;self.pending.clear();self.event("begin");}
 pub fn record(&mut self,operation:&str,sql:&str,affected:u64){self.count+=1;self.pending.push(Pending{operation:operation.into(),sql:sql.chars().take(500).collect(),at:now(),affected});if self.pending.len()>100{self.pending.remove(0);}}
 pub fn finish(&mut self,action:&str){self.event(action);self.state="none".into();self.started_at=None;self.count=0;self.pending.clear();}
 pub fn lost(&mut self){self.state="uncertain".into();self.event("uncertain");}
}
#[derive(Debug,PartialEq,Eq)]
pub enum Kind { Read, Write(String), Other }
// A deliberately restrictive single-statement guard, NOT a SQL security sandbox.
// Reject ambiguous quotes, comments, batches, dialect-specific escape syntax and
// transaction/administrative statements instead of guessing. Use server grants.
pub fn classify(sql:&str,engine:&str)->Kind{
 let bytes=sql.as_bytes();let mut i=0;let mut words:Vec<String>=Vec::new();let mut ended=false;
 while i<bytes.len(){
  let c=bytes[i];if c.is_ascii_whitespace(){i+=1;continue}
  if ended{return Kind::Other}
  if c==b';'{ended=true;i+=1;continue}
  if c==b'\''||c==b'"'||c==96||(c==b'['&&engine=="mssql"){
   let end=if c==b'['{b']'}else{c};i+=1;let mut closed=false;
   while i<bytes.len(){if bytes[i]==b'\\'{return Kind::Other}if bytes[i]==end{if bytes.get(i+1)==Some(&end){i+=2;continue}i+=1;closed=true;break}i+=1;}
   if !closed{return Kind::Other}continue
  }
  if c==b'$'||c==b'\\'||c==b'#'||(c==b'-'&&bytes.get(i+1)==Some(&b'-'))||(c==b'/'&&bytes.get(i+1)==Some(&b'*')){return Kind::Other}
  if c.is_ascii_alphabetic()||c==b'_'{
   let start=i;i+=1;while i<bytes.len()&&(bytes[i].is_ascii_alphanumeric()||bytes[i]==b'_'){i+=1}
   words.push(sql[start..i].to_ascii_uppercase());continue
  }
  i+=1;
 }
 // T-SQL accepts adjacent statements without semicolon separators.
 if engine=="mssql" {
  use sqlparser::{dialect::MsSqlDialect,parser::Parser};
  if !matches!(Parser::parse_sql(&MsSqlDialect{},sql),Ok(stmts) if stmts.len()==1){return Kind::Other}
 }
 let first=words.first().map(String::as_str).unwrap_or("");
 // Some T-SQL commands can be interpreted as implicit aliases by a generic
 // parser. Do not rely on its statement count alone. In protected T-SQL,
 // reject additional unquoted DML/statement tokens, including ambiguous
 // identifiers (quote those identifiers if they are legitimate).
 if engine=="mssql"&&words.iter().skip(1).any(|w|matches!(w.as_str(),
    "INSERT"|"UPDATE"|"DELETE"|"MERGE"|"CREATE"|"TRUNCATE"|"PRINT"|"DBCC"|
    "DECLARE"|"EXEC"|"EXECUTE"|"IF"|"WHILE"|"THROW"|"RAISERROR"|"GOTO"|
    "RETURN"|"SETUSER"|"SHUTDOWN"|"BACKUP"|"RESTORE"|"RECONFIGURE"|"KILL"
 )){return Kind::Other}
 if engine=="mssql" && first=="SELECT" && words.iter().skip(1).any(|w|w=="SET"){return Kind::Other}
 if words.iter().any(|w|matches!(w.as_str(),"COMMIT"|"ROLLBACK"|"SAVEPOINT"|"BEGIN"|"EXEC"|"EXECUTE"|"CALL"|"OUTFILE"|"DUMPFILE"|"OPENROWSET"|"OPENQUERY"|"ALTER"|"DROP"|"TRUNCATE"|"GRANT"|"REVOKE"|"USE"|"ATTACH"|"DETACH"|"VACUUM"|"WAITFOR")){return Kind::Other}
 match first{
  "SELECT" if !words.iter().any(|w|w=="INTO"||w=="UPDATE"||w=="LOCK")=>Kind::Read,
  "SHOW" if matches!(engine,"mysql"|"mariadb"|"athena")&&words.get(1).map(String::as_str)==Some("CREATE")&&words.get(2).map(String::as_str)==Some("TABLE")=>Kind::Read,
  "INSERT"|"UPDATE"|"DELETE" if !words.iter().any(|w|w=="RETURNING"&&engine=="mysql")=>Kind::Write(first.into()),
  _=>Kind::Other
 }
}
pub fn raw_control(sql:&str)->bool{
 // Normal (unmanaged) SQL remains a power-user feature. Route common explicit
 // transaction controls to the managed UI; this is not a full SQL parser.
 let s=sql.trim_start().to_ascii_uppercase();let first=s.split(|c:char|!c.is_ascii_alphanumeric()&&c!='_').next().unwrap_or("");
 matches!(first,"BEGIN"|"COMMIT"|"ROLLBACK"|"SAVEPOINT"|"RELEASE"|"START"|"END")||s.starts_with("SET AUTOCOMMIT")||s.starts_with("SET IMPLICIT_TRANSACTIONS")
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn conservative_guard(){
  assert_eq!(classify("SELECT * FROM orders;","postgres"),Kind::Read);
  assert_eq!(classify("UPDATE orders SET status='a;''b' WHERE id=1;","postgres"),Kind::Write("UPDATE".into()));
  for sql in ["SELECT 1; COMMIT","SELECT 1 INTO new_table","SELECT * FROM t FOR UPDATE","DELETE FROM t; DROP TABLE t","/* comment */ UPDATE t SET x=1","START TRANSACTION","CREATE TABLE t(x int)","SELECT 1 /*!50000 INTO OUTFILE 'x' */","WITH x AS (SELECT 1) SELECT * FROM x"]{assert_eq!(classify(sql,"mysql"),Kind::Other,"{sql}")}
  assert_eq!(classify("SELECT [weird]]name] FROM [table]","mssql"),Kind::Read);
  assert!(raw_control(" COMMIT;"));
  assert_eq!(classify("SELECT 1 DROP TABLE sample","mssql"),Kind::Other);
  assert_eq!(classify("SELECT 1 DELETE FROM sample","mssql"),Kind::Other);
  assert_eq!(classify("UPDATE sample SET id=2 UPDATE sample SET id=3","mssql"),Kind::Other);
  assert_eq!(classify("SELECT 1 INSERT INTO sample VALUES (2)","mssql"),Kind::Other);
  assert_eq!(classify("SELECT 1 PRINT 'hello'","mssql"),Kind::Other);
  assert_eq!(classify("SELECT 1 SET IMPLICIT_TRANSACTIONS ON","mssql"),Kind::Other);
  assert_eq!(classify("SELECT [DELETE] FROM [sample]","mssql"),Kind::Read);
  assert_eq!(classify("UPDATE [sample] SET [id]=2 WHERE [id]=1","mssql"),Kind::Write("UPDATE".into()));
  assert_eq!(classify("INSERT INTO [sample] ([id]) VALUES (2)","mssql"),Kind::Write("INSERT".into()));
  assert_eq!(classify("DELETE FROM [sample] WHERE [id]=2","mssql"),Kind::Write("DELETE".into()));
 }
}
