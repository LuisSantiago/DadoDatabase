export type ConnectionFolder={id:string;name:string;collapsed?:boolean};
export type TabCloseScope='one'|'left'|'right'|'others'|'all';
export function tabsToClose(tabs:{id:string;pinned?:boolean}[],id:string,scope:TabCloseScope){
 const index=tabs.findIndex(t=>t.id===id);if(index<0)return [];
 return tabs.filter((t,i)=>!t.pinned&&(scope==='one'?i===index:scope==='left'?i<index:scope==='right'?i>index:scope==='others'?i!==index:true)).map(t=>t.id);
}
type Connection={id:string;name:string;engine:string;host:string;port:number;database:string;user:string;tls:boolean;readOnly:boolean;allowSchemaChanges?:boolean;production?:boolean;color?:string;folderId?:string;remember?:boolean;ssh?:{host:string;port:number;user:string;auth:string;keyPath:string;knownHosts:string}|null;aws?:{region:string;profile:string;catalog:string;workgroup:string;output:string}};
type Config={profiles:Connection[];folders?:ConnectionFolder[];theme:string;language?:string;checkUpdates?:boolean;preferences?:object;sidebarWidth?:number};
// Use a positive field allowlist, including nested objects. Never export SQL,
// keyring secrets, connection URL input, query data, private key contents or history.
export function configurationBackup(w:Config){
 return {format:'dadodatabase-config',version:1,theme:w.theme,language:w.language,checkUpdates:w.checkUpdates,preferences:w.preferences,sidebarWidth:w.sidebarWidth,folders:(w.folders||[]).map(({id,name,collapsed})=>({id,name,collapsed:!!collapsed})),profiles:w.profiles.map(p=>({id:p.id,name:p.name,engine:p.engine,host:p.host,port:p.port,database:p.database,user:p.user,tls:p.tls,readOnly:p.readOnly,allowSchemaChanges:p.allowSchemaChanges,production:p.production,color:p.color,folderId:p.folderId,remember:false,ssh:p.ssh?{host:p.ssh.host,port:p.ssh.port,user:p.ssh.user,auth:p.ssh.auth,keyPath:p.ssh.keyPath,knownHosts:p.ssh.knownHosts}:null,aws:p.aws?{region:p.aws.region,profile:p.aws.profile,catalog:p.aws.catalog,workgroup:p.aws.workgroup,output:p.aws.output}:undefined}))};
}
export function csvText(columns:string[],rows:(string|null)[][]){const cell=(v:string|null)=>'"'+(v??'').replaceAll('"','""')+'"';return [columns.map(cell).join(','),...rows.map(r=>r.map(cell).join(','))].join('\r\n')+'\r\n'}

// Preserve quoted strings, tabs and line breaks in pasted rows (Excel-compatible TSV).
export function tsvText(rows:(string|null)[][]){return rows.map(row=>row.map(v=>{const text=v??'NULL';return /[\t\r\n"]/.test(text)?'"'+text.replaceAll('"','""')+'"':text}).join('\t')).join('\n')}
export function parseTsv(input:string):string[][]{
 const rows:string[][]=[];let row:string[]=[],field='',quoted=false;
 for(let i=0;i<input.length;i++){const c=input[i];if(quoted){if(c==='"'&&input[i+1]==='"'){field+='"';i++}else if(c==='"')quoted=false;else field+=c;continue}
 if(c==='"'&&!field){quoted=true;continue}if(c==='\t'){row.push(field);field='';continue}if(c==='\r'||c==='\n'){if(c==='\r'&&input[i+1]==='\n')i++;row.push(field);rows.push(row);row=[];field='';continue}field+=c;
 }if(row.length||field||(!rows.length&&input.length))rows.push([...row,field]);return rows;
}
