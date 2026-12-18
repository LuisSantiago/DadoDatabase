export type Engine='mysql'|'mariadb'|'postgres'|'sqlite'|'mssql'|'athena';
export type TableRef={schema:string;name:string};
export type Cell=string|null;
export type ColumnInfo={table:TableRef;name:string;type:string;nullable:boolean;defaultValue:Cell;pk:number;unique?:boolean;indexed?:boolean;identity?:boolean;generated?:boolean};
export type ForeignKey={id:string;from:TableRef;to:TableRef;parts:{from:string;to:string}[]};
export type Catalog={columns:ColumnInfo[];relations:ForeignKey[];truncated:boolean;tableScopes?:Record<string,boolean>};
export const ports:Record<Engine,number>={postgres:5432,mysql:3306,mariadb:3306,sqlite:0,mssql:1433,athena:443};
export const same=(a:TableRef,b:TableRef)=>a.schema===b.schema&&a.name===b.name;
export const tableKey=(t:TableRef)=>JSON.stringify([t.schema,t.name]);
export const label=(t:TableRef)=>[t.schema,t.name].filter(Boolean).join('.');
export const quote=(v:string,e:Engine)=>e==='mysql'||e==='mariadb'?'\x60'+v.replaceAll('\x60','\x60\x60')+'\x60':e==='mssql'?'['+v.replaceAll(']',']]')+']':'"'+v.replaceAll('"','""')+'"';
export const qualified=(t:TableRef,e:Engine)=>[t.schema,t.name].filter(Boolean).map(x=>quote(x,e)).join('.');
export const refFrom=(r:string[]):TableRef=>r.length===1?{schema:'',name:r[0]}:{schema:r[0],name:r[1]};
// Database connection strings sometimes contain unescaped userinfo.
// Prefer standard URLs; only recover raw credentials when standard parsing fails.
function connectionUrl(input:string):URL{
 const supported=/^(postgres(?:ql)?|mysql|mariadb|mssql|sqlserver):\/\//i;
 if(!supported.test(input))throw Error('Protocolo no compatible: usa postgresql, mysql, mariadb, sqlserver o sqlite.');
 try{
  const u=new URL(input);
  if(u.hostname&&(u.pathname.length>1||u.searchParams.get('database'))&&!u.hash)return u;
 }catch{/* retry common unescaped credentials */}
 // Require a recognizable host/port and database suffix. Do not recover a URL
 // without an authority delimiter or guess which part of the password is a port.
 const m=input.match(/^([a-z][a-z0-9+.-]*:\/\/)([\s\S]+?)@(\[[0-9a-f:.]+\]|[a-z0-9._-]+)(:\d+)?(\/[^?#@]*)?(\?[^#]*)?$/i);
 if(!m||(!m[5]&&!m[6]))throw Error('URL de conexión inválida. Revisa usuario, contraseña, servidor, puerto y base de datos.');
 const separator=m[2].indexOf(':');
 if(separator<0)throw Error('URL de conexión inválida. Codifica los caracteres especiales del usuario.');
 // Preserve already percent-encoded credentials; tolerate a literal percent.
 const encode=(v:string)=>encodeURIComponent(decodeURIComponent(v.replace(/%(?![0-9a-f]{2})/gi,'%25')));
 try{
  const user=encode(m[2].slice(0,separator)),password=encode(m[2].slice(separator+1));
  const u=new URL(m[1]+user+':'+password+'@'+m[3]+(m[4]||'')+(m[5]||'')+(m[6]||''));
  if(!u.hostname||u.hash)throw Error();
  return u;
 }catch{throw Error('URL de conexión inválida. Revisa las credenciales y el puerto.');}
}
export function parseConnection(raw:string){
 const input=raw.trim();
 if(/^sqlite:/i.test(input)){
  let path=decodeURIComponent(input.slice(7).replace(/^\/\/\//,'/'));
  if(/^\/[A-Za-z]:[\\/]/.test(path))path=path.slice(1);
  if(!path||path===':memory:'||path.includes('\0')||!(/^(\/|[A-Za-z]:[\\/])/.test(path)))throw Error('Indica una ruta SQLite absoluta, por ejemplo sqlite:///ruta/base.db');
  return {engine:'sqlite' as Engine,host:'',port:0,database:path,user:'',password:'',tls:false,warning:''};
 }
 const u=connectionUrl(input);
 const aliases:Record<string,Engine>={postgres:'postgres',postgresql:'postgres',mysql:'mysql',mariadb:'mariadb',mssql:'mssql',sqlserver:'mssql'};
 const engine=aliases[u.protocol.slice(0,-1).toLowerCase()];
 if(!engine)throw Error('Protocolo no compatible: usa postgresql, mysql, mariadb, sqlserver o sqlite.');
 const database=decodeURIComponent(u.pathname.replace(/^\//,''))||u.searchParams.get('database')||'';
 if(!u.hostname||!database)throw Error('La URL debe incluir servidor y base de datos.');
 const port=u.port?Number(u.port):ports[engine];if(port<1||port>65535)throw Error('Puerto no válido');
 const mode=(u.searchParams.get('sslmode')||u.searchParams.get('ssl-mode')||u.searchParams.get('ssl')||u.searchParams.get('encrypt')||'').toLowerCase();
 const tls=!['disable','disabled','false','0'].includes(mode);
 const ignored=[...u.searchParams.keys()].filter(k=>!['database','sslmode','ssl-mode','ssl','encrypt'].includes(k));
 return {engine,host:u.hostname.replace(/^\[|\]$/g,''),port,database,user:decodeURIComponent(u.username),password:decodeURIComponent(u.password),tls,warning:ignored.length?'Opciones no importadas: '+ignored.join(', ')+'. Revisa TLS y SSH.':mode&&tls&&!['verify-full','verify_identity','verify-identity'].includes(mode)?'TLS se importó con verificación estricta del certificado.':''};
}
const hex=(s:string)=>Array.from(new TextEncoder().encode(s),x=>x.toString(16).padStart(2,'0')).join('');
export function literal(v:Cell,e:Engine):string{
 if(v===null)return 'NULL';
 if(v.includes('\0'))throw Error('El texto contiene un carácter NUL no admitido.');
 if(e==='mysql'||e==='mariadb')return "CONVERT(X'"+hex(v)+"' USING utf8mb4)";
 if(e==='postgres')return "E'"+v.replaceAll('\\','\\\\').replaceAll("'","''")+"'";
 return (e==='mssql'?'N':'')+"'"+v.replaceAll("'","''")+"'";
}
export const columnsFor=(c:Catalog,t:TableRef)=>c.columns.filter(x=>same(x.table,t));
function keyValue(v:Cell,type:string,e:Engine){
 if(v===null||v.startsWith('[tipo no representado:')||/^0x[0-9a-f]+…?$/i.test(v))throw Error('Clave nula, binaria o no representable: operación bloqueada.');
 const kind=type.trim().toLowerCase();
 if(/^(tinyint|smallint|mediumint|int|integer|bigint|int2|int4|int8|serial|bigserial|smallserial)(\b|$)/.test(kind)){
  if(!/^-?\d+$/.test(v))throw Error('Clave entera no representable');
  return v;
 }
 if(/^(uuid|uniqueidentifier|char|nchar|varchar|nvarchar|character|text|citext|string|clob)(\b|$)/.test(kind))return literal(v,e);
 throw Error('Tipo de clave no admitido para edición segura: '+type);
}
export function predicate(cols:ColumnInfo[],names:string[],row:Cell[],e:Engine){
 const keys=cols.filter(c=>c.pk>0).sort((a,b)=>a.pk-b.pk);
 if(!keys.length)throw Error('Esta tabla no tiene clave primaria. Edición bloqueada.');
 return keys.map(k=>{const i=names.indexOf(k.name);if(i<0)throw Error('Falta una columna de la clave primaria');return quote(k.name,e)+' = '+keyValue(row[i],k.type,e)}).join(' AND ');
}
export type EditValue={kind:'null'|'now'|'date'|'default'|'text';text?:string};
export function expression(v:EditValue,e:Engine){
 switch(v.kind){case 'null':return 'NULL';case 'now':return 'CURRENT_TIMESTAMP';case 'date':return e==='mssql'?'CAST(CURRENT_TIMESTAMP AS date)':'CURRENT_DATE';case 'default':if(e==='sqlite')throw Error('SQLite no admite SET columna = DEFAULT');return 'DEFAULT';case 'text':return literal(v.text??'',e);}
}
export function updateSql(t:TableRef,cols:ColumnInfo[],names:string[],row:Cell[],column:string,value:EditValue,e:Engine){
 const c=cols.find(x=>x.name===column);if(!c)throw Error('Columna no encontrada en el esquema.');
 if(c.pk>0||c.generated||c.identity)throw Error('No se editan claves primarias ni columnas generadas o de identidad desde la cuadrícula.');
 if(value.kind==='null'&&!c.nullable)throw Error('La columna no admite NULL.');
 return 'UPDATE '+qualified(t,e)+' SET '+quote(column,e)+' = '+expression(value,e)+' WHERE '+predicate(cols,names,row,e)+';';
}
export const deleteSql=(t:TableRef,cols:ColumnInfo[],names:string[],row:Cell[],e:Engine)=>'DELETE FROM '+qualified(t,e)+' WHERE '+predicate(cols,names,row,e)+';';
export function selectSql(t:TableRef,e:Engine,where='',order='',offset=0,limit=100){
 const base=' FROM '+qualified(t,e)+(where?' WHERE '+where:'');
 if(e==='athena')return 'SELECT *'+base+(order?' ORDER BY '+order:'')+(offset?' OFFSET '+offset+' ROWS':'')+' LIMIT '+limit+';';
 if(e==='mssql')return 'SELECT *'+base+' ORDER BY '+(order||'(SELECT NULL)')+' OFFSET '+offset+' ROWS FETCH NEXT '+limit+' ROWS ONLY;';
 return 'SELECT *'+base+(order?' ORDER BY '+order:'')+' LIMIT '+limit+' OFFSET '+offset+';';
}
export function relationWhere(f:ForeignKey,reverse:boolean,c:Catalog,names:string[],row:Cell[],e:Engine){
 const source=reverse?f.to:f.from;
 return f.parts.map(p=>{const a=reverse?p.to:p.from,b=reverse?p.from:p.to;const i=names.indexOf(a);if(i<0||row[i]===null)throw Error('La relación no tiene un valor en esta fila.');const col=columnsFor(c,source).find(x=>x.name===a);if(!col)throw Error('Falta metadata de la relación.');return quote(b,e)+' = '+keyValue(row[i],col.type,e)}).join(' AND ');
}
export const mysqlFamily=(e:Engine)=>e==='mysql'||e==='mariadb';
export const mysqlScope="TABLE_SCHEMA NOT IN ('information_schema','mysql','performance_schema','sys')";
export function schemaListSql(e:Engine):string|null{
 if(mysqlFamily(e))return "SELECT CAST(SCHEMA_NAME AS CHAR CHARACTER SET utf8mb4) FROM information_schema.SCHEMATA WHERE SCHEMA_NAME NOT IN ('information_schema','mysql','performance_schema','sys') ORDER BY SCHEMA_NAME";
 if(e==='sqlite')return null;
 if(e==='mssql')return "SELECT name FROM sys.schemas WHERE name NOT IN ('sys','INFORMATION_SCHEMA') ORDER BY name";
 if(e==='athena')return "SELECT schema_name FROM information_schema.schemata WHERE schema_name <> 'information_schema' ORDER BY schema_name";
 return "SELECT schema_name FROM information_schema.schemata WHERE schema_name NOT IN ('information_schema','pg_catalog') AND schema_name NOT LIKE 'pg_%' ORDER BY schema_name";
}
export function catalogQueries(e:Engine):[string,string]{
 if(e==='athena')return ["SELECT table_schema,table_name,column_name,data_type,is_nullable,column_default,0 FROM information_schema.columns WHERE table_schema <> 'information_schema' ORDER BY table_schema,table_name,ordinal_position","SELECT '', '', '', '', '', '', '', 0 WHERE 1=0"];
 if(e==='sqlite')return [
  "SELECT '', m.name, p.name, p.type, CASE WHEN p.[notnull]=1 OR p.pk>0 THEN 'NO' ELSE 'YES' END, p.dflt_value, p.pk FROM sqlite_master m JOIN pragma_table_info(m.name) p WHERE m.type IN ('table','view') AND m.name NOT LIKE 'sqlite_%' ORDER BY m.name,p.cid",
  "SELECT '',m.name,CAST(f.id AS TEXT),'',f.[table],f.[from],COALESCE(f.[to],(SELECT p.name FROM pragma_table_info(f.[table]) p WHERE p.pk=f.seq+1)),f.seq FROM sqlite_master m JOIN pragma_foreign_key_list(m.name) f WHERE m.type='table' ORDER BY m.name,f.id,f.seq"
 ];
 if(e==='postgres')return [
  "SELECT n.nspname,c.relname,a.attname,pg_catalog.format_type(a.atttypid,a.atttypmod),CASE WHEN a.attnotnull THEN 'NO' ELSE 'YES' END,pg_get_expr(d.adbin,d.adrelid),COALESCE(array_position(k.conkey,a.attnum),0),CASE WHEN EXISTS (SELECT 1 FROM pg_index i WHERE i.indrelid=c.oid AND i.indisunique AND i.indnkeyatts=1 AND i.indpred IS NULL AND i.indkey[0]=a.attnum) THEN 1 ELSE 0 END,CASE WHEN EXISTS (SELECT 1 FROM pg_index i WHERE i.indrelid=c.oid AND a.attnum=ANY(i.indkey)) THEN 1 ELSE 0 END,CASE WHEN a.attidentity<>'' THEN 1 ELSE 0 END,CASE WHEN a.attgenerated<>'' THEN 1 ELSE 0 END FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace JOIN pg_attribute a ON a.attrelid=c.oid AND a.attnum>0 AND NOT a.attisdropped LEFT JOIN pg_attrdef d ON d.adrelid=c.oid AND d.adnum=a.attnum LEFT JOIN pg_constraint k ON k.conrelid=c.oid AND k.contype='p' WHERE c.relkind IN ('r','p','v','m','f') AND n.nspname NOT IN ('pg_catalog','information_schema') AND n.nspname NOT LIKE 'pg_toast%' AND has_table_privilege(c.oid,'SELECT') ORDER BY n.nspname,c.relname,a.attnum",
  "SELECT n.nspname,c.relname,k.conname,rn.nspname,rc.relname,a.attname,ra.attname,x.ord::int FROM pg_constraint k JOIN pg_class c ON c.oid=k.conrelid JOIN pg_namespace n ON n.oid=c.relnamespace JOIN pg_class rc ON rc.oid=k.confrelid JOIN pg_namespace rn ON rn.oid=rc.relnamespace CROSS JOIN LATERAL unnest(k.conkey,k.confkey) WITH ORDINALITY AS x(src,dst,ord) JOIN pg_attribute a ON a.attrelid=c.oid AND a.attnum=x.src JOIN pg_attribute ra ON ra.attrelid=rc.oid AND ra.attnum=x.dst WHERE k.contype='f' AND has_table_privilege(c.oid,'SELECT') ORDER BY n.nspname,c.relname,k.conname,x.ord"
 ];
 if(e==='mssql')return [
  "SELECT s.name,t.name,c.name,CASE WHEN ty.name IN ('varchar','char','varbinary','binary') THEN ty.name+'('+CASE WHEN c.max_length=-1 THEN 'MAX' ELSE CAST(c.max_length AS varchar(10)) END+')' WHEN ty.name IN ('nvarchar','nchar') THEN ty.name+'('+CASE WHEN c.max_length=-1 THEN 'MAX' ELSE CAST(c.max_length/2 AS varchar(10)) END+')' WHEN ty.name IN ('decimal','numeric') THEN ty.name+'('+CAST(c.precision AS varchar(10))+','+CAST(c.scale AS varchar(10))+')' ELSE ty.name END,CASE WHEN c.is_nullable=1 THEN 'YES' ELSE 'NO' END,dc.definition,COALESCE(ic.key_ordinal,0) FROM sys.objects t JOIN sys.schemas s ON s.schema_id=t.schema_id JOIN sys.columns c ON c.object_id=t.object_id JOIN sys.types ty ON ty.user_type_id=c.user_type_id LEFT JOIN sys.default_constraints dc ON dc.object_id=c.default_object_id LEFT JOIN sys.indexes i ON i.object_id=t.object_id AND i.is_primary_key=1 LEFT JOIN sys.index_columns ic ON ic.object_id=t.object_id AND ic.index_id=i.index_id AND ic.column_id=c.column_id WHERE t.type IN ('U','V') ORDER BY s.name,t.name,c.column_id",
  "SELECT s.name,t.name,k.name,rs.name,rt.name,c.name,rc.name,f.constraint_column_id FROM sys.foreign_keys k JOIN sys.foreign_key_columns f ON f.constraint_object_id=k.object_id JOIN sys.tables t ON t.object_id=f.parent_object_id JOIN sys.schemas s ON s.schema_id=t.schema_id JOIN sys.tables rt ON rt.object_id=f.referenced_object_id JOIN sys.schemas rs ON rs.schema_id=rt.schema_id JOIN sys.columns c ON c.object_id=t.object_id AND c.column_id=f.parent_column_id JOIN sys.columns rc ON rc.object_id=rt.object_id AND rc.column_id=f.referenced_column_id ORDER BY s.name,t.name,k.name,f.constraint_column_id"
 ];
 return [
  "SELECT CAST(c.TABLE_SCHEMA AS CHAR CHARACTER SET utf8mb4),CAST(c.TABLE_NAME AS CHAR CHARACTER SET utf8mb4),CAST(c.COLUMN_NAME AS CHAR CHARACTER SET utf8mb4),CAST(c.COLUMN_TYPE AS CHAR CHARACTER SET utf8mb4),CAST(c.IS_NULLABLE AS CHAR CHARACTER SET utf8mb4),CAST(c.COLUMN_DEFAULT AS CHAR CHARACTER SET utf8mb4),CAST(COALESCE(k.ORDINAL_POSITION,0) AS CHAR CHARACTER SET utf8mb4),CASE WHEN EXISTS (SELECT 1 FROM information_schema.STATISTICS i WHERE i.TABLE_SCHEMA=c.TABLE_SCHEMA AND i.TABLE_NAME=c.TABLE_NAME AND i.COLUMN_NAME=c.COLUMN_NAME AND i.NON_UNIQUE=0 AND i.SUB_PART IS NULL AND NOT EXISTS (SELECT 1 FROM information_schema.STATISTICS j WHERE j.TABLE_SCHEMA=i.TABLE_SCHEMA AND j.TABLE_NAME=i.TABLE_NAME AND j.INDEX_NAME=i.INDEX_NAME AND j.SEQ_IN_INDEX>1)) THEN 1 ELSE 0 END,CASE WHEN c.COLUMN_KEY<>'' THEN 1 ELSE 0 END,CASE WHEN c.EXTRA LIKE '%auto_increment%' THEN 1 ELSE 0 END,CASE WHEN c.EXTRA LIKE '%GENERATED%' AND c.EXTRA NOT LIKE '%DEFAULT_GENERATED%' THEN 1 ELSE 0 END FROM information_schema.COLUMNS c LEFT JOIN information_schema.KEY_COLUMN_USAGE k ON k.TABLE_SCHEMA=c.TABLE_SCHEMA AND k.TABLE_NAME=c.TABLE_NAME AND k.COLUMN_NAME=c.COLUMN_NAME AND k.CONSTRAINT_NAME='PRIMARY' WHERE c.TABLE_SCHEMA NOT IN ('information_schema','mysql','performance_schema','sys') ORDER BY c.TABLE_SCHEMA,c.TABLE_NAME,c.ORDINAL_POSITION",
  "SELECT CAST(TABLE_SCHEMA AS CHAR CHARACTER SET utf8mb4),CAST(TABLE_NAME AS CHAR CHARACTER SET utf8mb4),CAST(CONSTRAINT_NAME AS CHAR CHARACTER SET utf8mb4),CAST(REFERENCED_TABLE_SCHEMA AS CHAR CHARACTER SET utf8mb4),CAST(REFERENCED_TABLE_NAME AS CHAR CHARACTER SET utf8mb4),CAST(COLUMN_NAME AS CHAR CHARACTER SET utf8mb4),CAST(REFERENCED_COLUMN_NAME AS CHAR CHARACTER SET utf8mb4),CAST(ORDINAL_POSITION AS CHAR CHARACTER SET utf8mb4) FROM information_schema.KEY_COLUMN_USAGE WHERE "+mysqlScope+" AND REFERENCED_TABLE_NAME IS NOT NULL ORDER BY TABLE_SCHEMA,TABLE_NAME,CONSTRAINT_NAME,ORDINAL_POSITION"
 ];
}
export function decodeCatalog(cols:Cell[][],rels:Cell[][],truncated:boolean):Catalog{
 const columns=cols.filter(r=>r[1]&&r[2]).map(r=>({table:{schema:r[0]??'',name:r[1]!},name:r[2]!,type:r[3]??'',nullable:String(r[4]).toUpperCase()==='YES',defaultValue:r[5],pk:Number(r[6]??0),unique:r[7]==='1',indexed:r[8]==='1',identity:r[9]==='1',generated:r[10]==='1'}));
 const groups=new Map<string,ForeignKey>();for(const r of rels){if(!r[1]||!r[4]||!r[5]||!r[6])continue;const from={schema:r[0]??'',name:r[1]},to={schema:r[3]??'',name:r[4]},id=JSON.stringify([from,r[2],to]);let f=groups.get(id);if(!f){f={id,from,to,parts:[]};groups.set(id,f);}f.parts.push({from:r[5],to:r[6]});}
 return {columns,relations:[...groups.values()],truncated};
}

export function indexQuery(t:TableRef,e:Engine){
 const name=literal(t.name,e),schema=literal(t.schema,e);
 if(e==='athena')return "SELECT '' AS index_name WHERE 1=0";
 if(e==='sqlite')return "SELECT i.name AS index_name,CASE WHEN i.[unique]=1 THEN 'YES' ELSE 'NO' END AS is_unique,i.origin,i.partial,x.seqno,x.name AS column_name FROM pragma_index_list("+name+") i LEFT JOIN pragma_index_info(i.name) x ORDER BY i.name,x.seqno";
 if(e==='postgres')return "SELECT indexname AS index_name,indexdef AS definition FROM pg_indexes WHERE schemaname="+schema+" AND tablename="+name+" ORDER BY indexname";
 if(e==='mssql')return "SELECT i.name AS index_name,i.type_desc,CASE WHEN i.is_unique=1 THEN 'YES' ELSE 'NO' END AS is_unique,ic.key_ordinal,c.name AS column_name FROM sys.indexes i JOIN sys.objects t ON t.object_id=i.object_id JOIN sys.schemas s ON s.schema_id=t.schema_id LEFT JOIN sys.index_columns ic ON ic.object_id=i.object_id AND ic.index_id=i.index_id LEFT JOIN sys.columns c ON c.object_id=ic.object_id AND c.column_id=ic.column_id WHERE s.name="+schema+" AND t.name="+name+" AND i.index_id>0 ORDER BY i.name,ic.key_ordinal";
 return "SELECT INDEX_NAME,CASE WHEN NON_UNIQUE=0 THEN 'YES' ELSE 'NO' END AS is_unique,INDEX_TYPE,SEQ_IN_INDEX,COLUMN_NAME FROM information_schema.STATISTICS WHERE TABLE_SCHEMA="+schema+" AND TABLE_NAME="+name+" ORDER BY INDEX_NAME,SEQ_IN_INDEX";
}
export function ddlQuery(t:TableRef,e:Engine):string|null{
 if(e==='sqlite')return "SELECT sql FROM sqlite_master WHERE name="+literal(t.name,e)+" AND type IN ('table','view')";
 if(e==='mysql'||e==='mariadb')return 'SHOW CREATE TABLE '+qualified(t,e);
 if(e==='athena')return 'SHOW CREATE TABLE '+[t.schema,t.name].filter(Boolean).map(s=>'`'+s.replaceAll('`','``')+'`').join('.');
 return null;
}
// Keep ordinary MySQL filters readable without weakening protection for backslashes
// or special bytes under either SQL mode. The same guard is used for LIKE patterns.
function filterLiteral(value:string,e:Engine){
 if(mysqlFamily(e)&&!value.includes('\\')&&!value.includes('\0'))return "'"+value.replaceAll("'","''")+"'";
 return literal(value,e);
}
export type FilterOp='eq'|'ne'|'gt'|'gte'|'lt'|'lte'|'contains'|'notcontains'|'starts'|'ends'|'like'|'null'|'notnull';
export type DataFilter={column:string;operator:FilterOp;value:string;join:'AND'|'OR'};
export function dataPredicate(column:string,operator:FilterOp,value:string,e:Engine,type=''){
 const q=quote(column,e);
 if(operator==='null')return q+' IS NULL';
 if(operator==='notnull')return q+' IS NOT NULL';
 const ops:Partial<Record<FilterOp,string>>={eq:'=',ne:'<>',gt:'>',gte:'>=',lt:'<',lte:'<='};
 if(ops[operator]){
  // Numeric input is validated and emitted as a numeric literal, without lossy JS conversion.
  const numeric=/^(?:tinyint|smallint|mediumint|int(?:eger|2|4|8)?|bigint|serial|bigserial|smallserial|decimal|numeric|real|float|double|money|smallmoney)(?:\b|\()/i.test(type.trim());
  if(numeric&&!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(value.trim()))throw Error('Invalid numeric filter value');
  const bool=/^(?:bool|boolean)(?:\b|$)/i.test(type);
  if(bool&&!/^(true|false|0|1)$/i.test(value.trim()))throw Error('Invalid boolean filter value');
  const v=bool?(e==='postgres'||e==='athena'?(/^(true|1)$/i.test(value.trim())?'TRUE':'FALSE'):(/^(true|1)$/i.test(value.trim())?'1':'0')):numeric?value.trim():filterLiteral(value,e);
  return q+' '+ops[operator]+' '+v;
 }
 const cast=e==='mysql'||e==='mariadb'?'CHAR':e==='mssql'?'NVARCHAR(MAX)':e==='athena'?'VARCHAR':'TEXT';
 const escaped=value.replaceAll('!','!!').replaceAll('%','!%').replaceAll('_','!_').replaceAll('[',e==='mssql'?'![':'[');
 const pattern=operator==='like'?value:operator==='starts'?escaped+'%':operator==='ends'?'%'+escaped:'%'+escaped+'%';
 return 'CAST('+q+' AS '+cast+') '+(operator==='notcontains'?'NOT LIKE':'LIKE')+' '+filterLiteral(pattern,e)+(operator==='like'?'':" ESCAPE '!'");
}
export function combineFilters(filters:DataFilter[],columns:{name:string;type?:string}[],e:Engine){
 let where='';
 for(const f of filters){const col=columns.find(c=>c.name===f.column);if(!col)throw Error('Unknown filter column');const predicate=dataPredicate(f.column,f.operator,f.value,e,col.type||'');where=where?'('+where+' '+(f.join==='OR'?'OR':'AND')+' '+predicate+')':predicate}
 return where;
}
export function describeFilters(filters:DataFilter[]){
 const labels:Record<FilterOp,string>={eq:'=',ne:'≠',gt:'>',gte:'≥',lt:'<',lte:'≤',contains:'contains',notcontains:'not contains',starts:'starts with',ends:'ends with',like:'LIKE',null:'IS NULL',notnull:'IS NOT NULL'};
 return filters.reduce((previous,f)=>{const condition=f.column+' '+labels[f.operator]+(f.operator==='null'||f.operator==='notnull'?'':' '+JSON.stringify(f.value));return previous?'('+previous+' '+f.join+' '+condition+')':condition},'')
}

// Filter the server's metadata query before ORDER BY; never fetch the entire
// catalog merely to open a table. Relations are scoped to either endpoint.
export function tableCatalogQueries(e:Engine,t:TableRef):[string,string]{
 const [columns,relations]=catalogQueries(e),name=literal(t.name,e),schema=literal(t.schema,e);
 const filter=(sql:string,predicate:string)=>sql.replace(/ ORDER BY [\s\S]+$/i,m=>' AND ('+predicate+')'+m);
 if(e==='sqlite')return [
  "SELECT '',"+name+",p.name,p.type,CASE WHEN p.[notnull]=1 OR p.pk>0 THEN 'NO' ELSE 'YES' END,p.dflt_value,p.pk FROM pragma_table_info("+name+") p ORDER BY p.cid",
  "SELECT '',"+name+",CAST(f.id AS TEXT),'',f.[table],f.[from],COALESCE(f.[to],(SELECT p.name FROM pragma_table_info(f.[table]) p WHERE p.pk=f.seq+1)),f.seq FROM pragma_foreign_key_list("+name+") f ORDER BY f.id,f.seq"
 ];
 if(e==='postgres')return [filter(columns,'n.nspname='+schema+' AND c.relname='+name),filter(relations,'(n.nspname='+schema+' AND c.relname='+name+') OR (rn.nspname='+schema+' AND rc.relname='+name+')')];
 if(e==='mssql')return [filter(columns,'s.name='+schema+' AND t.name='+name),relations.replace(/ ORDER BY [\s\S]+$/i,m=>' WHERE (s.name='+schema+' AND t.name='+name+') OR (rs.name='+schema+' AND rt.name='+name+')'+m)];
 if(e==='athena')return [filter(columns,'table_schema='+schema+' AND table_name='+name),relations];
 return [filter(columns,'c.TABLE_SCHEMA='+schema+' AND c.TABLE_NAME='+name),filter(relations,'(TABLE_SCHEMA='+schema+' AND TABLE_NAME='+name+') OR (REFERENCED_TABLE_SCHEMA='+schema+' AND REFERENCED_TABLE_NAME='+name+')')];
}
export function catalogForTable(c:Catalog|undefined,t:TableRef):Catalog|undefined{
 if(!c)return undefined;
 if(!c.tableScopes)return columnsFor(c,t).length?c:undefined;
 const status=c.tableScopes[tableKey(t)];
 return status===undefined?undefined:{...c,truncated:status};
}
export function mergeTableCatalog(previous:Catalog|undefined,t:TableRef,next:Catalog):Catalog{
 // A table-scoped result is not proof of completeness for a whole database.
 // Keep other loaded tables but track completeness individually, including failures.
 const scopes:Record<string,boolean>={...previous?.tableScopes};
 if(previous&&!previous.tableScopes)for(const col of previous.columns)scopes[tableKey(col.table)]=previous.truncated;
 scopes[tableKey(t)]=next.truncated;
 const columns=[...(previous?.columns||[]).filter(c=>!same(c.table,t)),...next.columns.filter(c=>same(c.table,t))];
 const relations=[...(previous?.relations||[]).filter(f=>!same(f.from,t)&&!same(f.to,t)),...next.relations.filter(f=>same(f.from,t)||same(f.to,t))];
 return {columns,relations:[...new Map(relations.map(f=>[f.id,f])).values()],truncated:true,tableScopes:scopes};
}
