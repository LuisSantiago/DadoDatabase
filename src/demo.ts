// Browser-only demo. This module is dynamically imported only in Vite demo mode.
import initSqlJs from 'sql.js';
import wasmUrl from 'sql.js/dist/sql-wasm.wasm?url';
import {type SqlValue} from 'sql.js';
import {version} from '../package.json';
export async function installDemoBridge(){
 const SQL=await initSqlJs({locateFile:()=>wasmUrl});
 const db=new SQL.Database();
 db.run(`PRAGMA foreign_keys=ON;
 CREATE TABLE customers(id INTEGER PRIMARY KEY,name TEXT NOT NULL,email TEXT);
 CREATE TABLE products(id INTEGER PRIMARY KEY,name TEXT NOT NULL,price REAL NOT NULL);
 CREATE TABLE orders(id INTEGER PRIMARY KEY,customer_id INTEGER NOT NULL REFERENCES customers(id),total REAL,status TEXT DEFAULT 'pending',created_at TEXT DEFAULT CURRENT_TIMESTAMP);
 CREATE TABLE order_items(id INTEGER PRIMARY KEY,order_id INTEGER REFERENCES orders(id),product_id INTEGER REFERENCES products(id),quantity INTEGER NOT NULL);
 CREATE INDEX orders_customer ON orders(customer_id);
 INSERT INTO customers VALUES(1,'Alex Rivera','alex@example.invalid'),(2,'Morgan Lee','morgan@example.invalid'),(3,'Sam Patel','sam@example.invalid');
 INSERT INTO products VALUES(1,'Mechanical keyboard',89.95),(2,'USB-C hub',39.50),(3,'Monitor stand',55.00);
 INSERT INTO orders VALUES(1048,1,125.00,'paid','2026-12-10 12:45:00'),(1047,2,89.90,'paid','2026-12-10 11:10:00'),(1046,3,210.00,'pending','2026-12-09 16:30:00'),(1045,1,49.50,'paid','2026-12-09 10:30:00');
 INSERT INTO order_items VALUES(1,1048,1,1),(2,1048,2,1),(3,1047,3,1),(4,1046,1,2);`);
 const profile={id:'demo',name:'Sample shop',engine:'sqlite',host:'',port:0,database:'sample.db',user:'',tls:false,readOnly:false,allowSchemaChanges:true,ssh:null,remember:false};
 let workspace=JSON.stringify({profiles:[profile],favorites:[{id:'sample-query',profileId:'demo',name:'Orders and customers',sql:'SELECT o.id,c.name,o.total,o.status FROM orders o JOIN customers c ON c.id=o.customer_id ORDER BY o.id DESC;'}],history:[],theme:'dark',language:'en',checkUpdates:false,recoveredTabs:[{id:'sample-tab',profileId:'demo',title:'Sample query',sql:'SELECT * FROM orders ORDER BY id DESC;'}]});
 let status='disconnected',last=0,idle=120,cb=0,hasConnected=false;
 const callbacks=new Map<number,Function>();
 const expiry=()=>{if(status==='connected'&&idle>0&&Date.now()-last>=idle*1000)status='idle'};
 const value=(v:SqlValue):string|null=>v===null?null:v instanceof Uint8Array?'0x'+Array.from(v.slice(0,128),n=>n.toString(16).padStart(2,'0')).join('')+(v.length>128?'…':''):String(v);
 const bridge={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},
 transformCallback:(fn:Function,once=false)=>{const id=++cb;callbacks.set(id,(...args:unknown[])=>{if(once)callbacks.delete(id);fn(...args)});return id;},
 unregisterCallback:(id:number)=>callbacks.delete(id),
 invoke:async(cmd:string,args:Record<string,any>={})=>{
  switch(cmd){
   case 'load_workspace':return workspace;
   case 'save_workspace':{const w=JSON.parse(String(args.data));workspace=JSON.stringify({...w,profiles:[profile],checkUpdates:false});return null;}
   case 'frontend_ready':return null;
   case 'set_idle_timeout':idle=Math.max(0,Math.min(86400,Number(args.seconds)||0));return null;
   case 'connection_status':expiry();return {demo:status};
   case 'disconnect':status='disconnected';return null;
   case 'reconnect':if(args.profile?.id!=='demo')throw Error('Only the sample database is available.');status='connected';hasConnected=true;last=Date.now();return null;
   case 'plugin:app|version':return version;
   case 'plugin:opener|open_url':{const url=String(args.url||'');if(/^https:\/\/github\.com\/(sponsors\/LuisSantiago|LuisSantiago\/DadoDatabase\/issues\/new)(?:\?|$)/i.test(url)){window.open(url,'_blank','noopener,noreferrer');return null;}throw Error('External action unavailable in demo.');}
   case 'run_query':{
    if(args.profile?.id!=='demo')throw Error('Only the sample SQLite database is available.');
    if(args.schemaChange&&(!args.confirmed||args.profile.readOnly||!args.profile.allowSchemaChanges))throw Error('Schema designer changes are not allowed.');
    expiry();
    if(hasConnected&&status!=='connected'&&args.autoReconnect===false)throw Error('Connection closed. Use Reconnect.');
    const start=performance.now(),max=args.catalog?20000:Math.max(100,Math.min(20000,Number(args.rowLimit)||1000));
    // SQLite runs entirely in this browser tab; nothing is sent to a database server.
    const sql=String(args.sql||'').trim();
    if(!sql)throw Error('Enter a query.');
    // Limit expensive operations in this public demo; native SQL client is unrestricted.
    if(/\b(?:ATTACH|DETACH|VACUUM|load_extension|WITH\s+RECURSIVE)\b/i.test(sql))throw Error('This operation is disabled in the demo.');
    try{
      const sets=db.exec(sql),first=sets[0];
      status='connected';hasConnected=true;last=Date.now();
      return {columns:first?.columns??[],rows:(first?.values??[]).slice(0,max).map(row=>row.map(value)),affected:db.getRowsModified(),truncated:sets.length>1||(first?.values.length??0)>max,elapsedMs:Math.round(performance.now()-start)};
    }catch(e){status='lost';throw Error(e instanceof Error?e.message:String(e));}
   }
   default:throw Error('This desktop feature is unavailable in the browser demo.');
  }
 }};
 (window as unknown as {__TAURI_INTERNALS__:unknown}).__TAURI_INTERNALS__=bridge;
}
