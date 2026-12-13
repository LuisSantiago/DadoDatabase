import {type Engine,type TableRef,qualified,quote,literal} from './schema.ts';
export type ColumnDraft={name:string;type:string;nullable:boolean;primary:boolean;unique:boolean;identity:boolean;defaultKind:'none'|'null'|'text'|'number'|'now';defaultValue:string};
export type DdlStep={sql:string;warning?:string};
export type Action='createTable'|'renameTable'|'dropTable'|'truncate'|'copyTable'|'addColumn'|'renameColumn'|'dropColumn'|'alterType'|'alterNull'|'setDefault'|'dropDefault'|'createIndex'|'dropIndex'|'addPrimary'|'dropPrimary'|'addUnique'|'addCheck'|'dropConstraint'|'addForeign'|'dropForeign'|'createSchema'|'dropSchema'|'createDatabase'|'alterDatabase'|'dropDatabase'|'renameSchema'|'createView'|'dropView'|'createSequence'|'dropSequence'|'advanced';
export type InlineForeign={name:string;columns:string[];target:TableRef;targetColumns:string[];onDelete:string;onUpdate:string};
export type Draft={inlineForeign?:InlineForeign[];action:Action;table:TableRef;name:string;column:string;columns:string[];definition:ColumnDraft;newColumns:ColumnDraft[];target:TableRef;targetColumns:string[];unique:boolean;method:string;onDelete:string;onUpdate:string;expression:string;sql:string};
export const newColumn=():ColumnDraft=>({name:'',type:'INTEGER',nullable:true,primary:false,unique:false,identity:false,defaultKind:'none',defaultValue:''});
const mysql=(e:Engine)=>e==='mysql'||e==='mariadb';
const ensure=(condition:boolean,message:string)=>{if(!condition)throw Error(message)};
const id=(s:string,e:Engine)=>{ensure(!!s.trim()&&!s.includes('\0'),'Enter a valid object name.');return quote(s,e)};
const table=(t:TableRef,e:Engine)=>{id(t.name,e);if(t.schema)id(t.schema,e);return qualified(t,e)};
export const types:Record<Engine,string[]>={athena:['VARCHAR','BIGINT','DOUBLE','BOOLEAN','DATE','TIMESTAMP'],postgres:['SMALLINT','INTEGER','BIGINT','NUMERIC(12,2)','REAL','DOUBLE PRECISION','VARCHAR(255)','TEXT','BOOLEAN','DATE','TIMESTAMP','TIMESTAMPTZ','UUID','JSONB','BYTEA'],mysql:['TINYINT','SMALLINT','INT','BIGINT','DECIMAL(12,2)','FLOAT','DOUBLE','VARCHAR(255)','TEXT','LONGTEXT','BOOLEAN','DATE','DATETIME','TIMESTAMP','JSON','BLOB'],mariadb:['TINYINT','SMALLINT','INT','BIGINT','DECIMAL(12,2)','FLOAT','DOUBLE','VARCHAR(255)','TEXT','LONGTEXT','BOOLEAN','DATE','DATETIME','TIMESTAMP','JSON','BLOB'],sqlite:['INTEGER','REAL','TEXT','BLOB','NUMERIC'],mssql:['TINYINT','SMALLINT','INT','BIGINT','DECIMAL(12,2)','FLOAT','REAL','NVARCHAR(255)','NVARCHAR(MAX)','VARCHAR(255)','BIT','DATE','DATETIME2','UNIQUEIDENTIFIER','VARBINARY(MAX)']};
const more:Record<Engine,string[]>={mysql:['SMALLINT','MEDIUMINT','INTEGER','BIT(1)','CHAR(100)','BINARY(16)','VARBINARY(255)','TINYTEXT','MEDIUMTEXT','TINYBLOB','MEDIUMBLOB','LONGBLOB','TIME','YEAR','GEOMETRY','POINT','LINESTRING','POLYGON','MULTIPOINT','MULTILINESTRING','MULTIPOLYGON','GEOMETRYCOLLECTION'],mariadb:['MEDIUMINT','INTEGER','BIT(1)','CHAR(100)','BINARY(16)','VARBINARY(255)','TINYTEXT','MEDIUMTEXT','TINYBLOB','MEDIUMBLOB','LONGBLOB','TIME','YEAR','UUID','INET4','INET6','GEOMETRY','POINT','LINESTRING','POLYGON','MULTIPOINT','MULTILINESTRING','MULTIPOLYGON','GEOMETRYCOLLECTION'],postgres:['CHAR(100)','CHARACTER VARYING(255)','SMALLSERIAL','SERIAL','BIGSERIAL','MONEY','TIME','TIMETZ','INTERVAL','JSON','INET','CIDR','MACADDR','BIT(1)','VARBIT(16)','XML','TSVECTOR','TSQUERY','POINT','LINE','LSEG','BOX','PATH','POLYGON','CIRCLE'],mssql:['CHAR(100)','NCHAR(100)','BINARY(16)','VARBINARY(255)','VARCHAR(MAX)','NUMERIC(12,2)','MONEY','SMALLMONEY','TIME','DATETIME','SMALLDATETIME','DATETIMEOFFSET','XML','SQL_VARIANT','GEOGRAPHY','GEOMETRY','HIERARCHYID','ROWVERSION'],sqlite:['INT','BIGINT','VARCHAR(255)','BOOLEAN','DATE','DATETIME','DECIMAL(12,2)'],athena:['INTEGER','SMALLINT','TINYINT','REAL','DECIMAL(12,2)','VARBINARY','CHAR(100)']};
 for(const e of Object.keys(types) as Engine[])types[e]=[...new Set([...types[e],...more[e]])].sort();
const extra:Record<Engine,string[]>={postgres:['DECIMAL(12,2)','CHARACTER(100)','CHARACTER VARYING(255)','BIT VARYING(16)','TIMESTAMP WITH TIME ZONE','TIMESTAMP WITHOUT TIME ZONE','TIME WITH TIME ZONE','TIME WITHOUT TIME ZONE','MACADDR8','PG_LSN','OID','NAME','INT4RANGE','INT8RANGE','NUMRANGE','TSRANGE','TSTZRANGE','DATERANGE','INT4MULTIRANGE','INT8MULTIRANGE','NUMMULTIRANGE','TSMULTIRANGE','TSTZMULTIRANGE','DATEMULTIRANGE','INTEGER[]','TEXT[]','UUID[]','JSONB[]'],mysql:['DECIMAL','NUMERIC(12,2)','DOUBLE PRECISION','ENUM(\'value\')','SET(\'value\')','LONG BLOB','INT UNSIGNED','BIGINT UNSIGNED'],mariadb:['DECIMAL','NUMERIC(12,2)','DOUBLE PRECISION','ENUM(\'value\')','SET(\'value\')','INT UNSIGNED','BIGINT UNSIGNED','LONGTEXT'],sqlite:['CHAR(100)','DOUBLE','FLOAT','SMALLINT','TINYINT','CLOB','DATETIME','UNSIGNED BIG INT'],mssql:['DECIMAL','NUMERIC','NCHAR(100)','TEXT','NTEXT','IMAGE','TIMESTAMP','FLOAT(53)','TIME(7)','DATETIME2(7)','DATETIMEOFFSET(7)'],athena:['STRING','BINARY','FLOAT','DOUBLE','DECIMAL','ARRAY<VARCHAR>','MAP<VARCHAR,VARCHAR>','STRUCT<id:BIGINT>']};
 for(const e of Object.keys(types) as Engine[])types[e]=[...new Set([...types[e],...extra[e]])].filter(t=>t!=='LONG BLOB').sort();
export function typeSql(input:string,e:Engine):string{
 // PostgreSQL native array types: validate the scalar definition first.
 if(e==='postgres'&&/\[\]$/.test(input.trim())){const base=input.trim().slice(0,-2);const checked=typeSql(base,e);ensure(!/SERIAL|IDENTITY/.test(checked),'Array elements must be ordinary data types.');return checked+'[]';}
 // Enum and SET values are SQL string literals. Accept only a strict list of
 // single-quoted, doubled-quote escaped values, never SQL expressions.
 if(mysql(e)&&/^(ENUM|SET)\s*\(/i.test(input.trim())){
  const match=input.trim().match(/^(ENUM|SET)\s*\(\s*('(?:[^'\\\x00]|'')*'(?:\s*,\s*'(?:[^'\\\x00]|'')*')*)\s*\)$/i);
  ensure(!!match,'Use quoted ENUM/SET values; backslash escapes need Advanced SQL.');return match![1].toUpperCase()+'('+match![2]+')';
 }
 // Qualified custom PostgreSQL types use only quoted identifiers, never SQL.
 if(e==='postgres'&&/^"(?:[^"\x00]|"")+"\."(?:[^"\x00]|"")+"$/.test(input.trim()))return input.trim();

 const s=input.trim().toUpperCase().replace(/\s+/g,' ');
 const normalized=s.replace(/\s*\(\s*/g,'(').replace(/\s*,\s*/g,',').replace(/\s*\)/g,')');
 const unsigned=/ UNSIGNED$/.test(normalized);const base=normalized.replace(/ UNSIGNED$/,'');const family=base.replace(/\((?:\d{1,5}(?:,\d{1,5})?|MAX)\)$/,'');
 ensure(!unsigned||(mysql(e)&&/^(TINYINT|SMALLINT|MEDIUMINT|INT|INTEGER|BIGINT|DECIMAL|FLOAT|DOUBLE)$/.test(family)),'Unsigned is only available for compatible MySQL/MariaDB numeric types.');
 const allowed=types[e].some(t=>t.replace(/\(.+$/,'')===family);
 ensure(allowed&&/^[A-Z][A-Z ]*(?:\((?:\d{1,5}(?:,\d{1,5})?|MAX)\))?$/.test(base),'Choose a supported data type. Use Advanced SQL for custom types.');
 // Only length/precision-bearing types can take arguments.
 if(base.includes('('))ensure(/^(?:VARCHAR|NVARCHAR|CHAR|NCHAR|CHARACTER VARYING|CHARACTER|BIT VARYING|BINARY|VARBINARY|BIT|VARBIT|DECIMAL|NUMERIC|TIME|TIMESTAMP|DATETIME|DATETIME2|DATETIMEOFFSET|INT|INTEGER|TINYINT|SMALLINT|MEDIUMINT|BIGINT|FLOAT|DOUBLE)\(/.test(base),'This type does not accept a length or precision here.');
 if(normalized.endsWith('(MAX)'))ensure(e==='mssql'&&/^(?:VARCHAR|NVARCHAR|VARBINARY)/.test(normalized),'MAX is supported only for SQL Server variable-length types.');
 return normalized;
}
function defaultSql(c:ColumnDraft,e:Engine){
 switch(c.defaultKind){case 'none':return '';case 'null':ensure(c.nullable&&!c.primary,'NOT NULL cannot have a NULL default.');return 'NULL';case 'text':return mysql(e)?'('+literal(c.defaultValue,e)+')':literal(c.defaultValue,e);case 'number':ensure(/^[+-]?\d+(?:\.\d+)?$/.test(c.defaultValue),'Enter a valid number.');return c.defaultValue;case 'now':return 'CURRENT_TIMESTAMP';}
}
function colSql(c:ColumnDraft,e:Engine,inlinePk=false){
 let t=typeSql(c.type,e),s=id(c.name,e)+' '+t;
 if(c.identity){
  ensure(/^(?:SMALLINT|INTEGER|INT|BIGINT|TINYINT)$/.test(t),'Identity requires an integer type.');
  ensure(c.defaultKind==='none','Identity cannot have a separate default.');
  if(e==='sqlite'){ensure(t==='INTEGER'&&c.primary&&inlinePk,'SQLite identity requires a single INTEGER PRIMARY KEY.');return s+' PRIMARY KEY AUTOINCREMENT';}
  if(mysql(e)){ensure(c.primary||c.unique,'MySQL identity needs an indexed column.');s+=' AUTO_INCREMENT';}
  else if(e==='postgres')s+=' GENERATED BY DEFAULT AS IDENTITY';
  else s+=' IDENTITY(1,1)';
 }
 if(!c.nullable||c.primary)s+=' NOT NULL';
 const d=defaultSql(c,e);if(d)s+=' DEFAULT '+d;
 if(c.unique)s+=' UNIQUE';
 if(c.primary&&inlinePk)s+=' PRIMARY KEY';
 return s;
}
export const actions:Record<Action,string>={createTable:'Create table',renameTable:'Rename table',dropTable:'Drop table',truncate:'Clear all rows',copyTable:'Copy table',addColumn:'Add column',renameColumn:'Rename column',dropColumn:'Drop column',alterType:'Change column type',alterNull:'Change NULL / NOT NULL',setDefault:'Set default',dropDefault:'Drop default',createIndex:'Create index',dropIndex:'Drop index',addPrimary:'Add primary key',dropPrimary:'Drop primary key',addUnique:'Add unique constraint',addCheck:'Add CHECK constraint',dropConstraint:'Drop constraint',addForeign:'Create foreign key',dropForeign:'Drop foreign key',createSchema:'Create schema',dropSchema:'Drop schema',createDatabase:'Create database',alterDatabase:'Alter database defaults',renameSchema:'Rename schema',dropDatabase:'Drop database',createView:'Create view',dropView:'Drop view',createSequence:'Create sequence',dropSequence:'Drop sequence',advanced:'Advanced SQL'};
const destructive='Potential irreversible data or dependency loss. Back up first.';
const review='Review existing column defaults, collation, comments, generated values, identity and other attributes. Use Advanced SQL for attributes not represented here.';
const rebuild='SQLite requires a reviewed table-rebuild migration for this operation. Export the existing DDL and preserve constraints, indexes, triggers and data. Use Advanced SQL.';
export function supported(a:Action,e:Engine){
 if(e==='athena')return a==='advanced';
 if(a==='alterDatabase')return e==='mysql'||e==='mariadb';
 if(a==='renameSchema')return e==='postgres';
 if(e==='sqlite'&&['alterType','alterNull','setDefault','dropDefault','addPrimary','dropPrimary','addUnique','addCheck','dropConstraint','addForeign','dropForeign','createSchema','dropSchema','createDatabase','dropDatabase','createSequence','dropSequence'].includes(a))return false;
 if(mysql(e)&&['createSchema','dropSchema'].includes(a))return false; // schema = database
 if(e==='mysql'&&['createSequence','dropSequence'].includes(a))return false;
 return true;
}
export const tableActions:Action[]=['renameTable','dropTable','truncate','copyTable','addColumn','renameColumn','dropColumn','alterType','alterNull','setDefault','dropDefault','createIndex','dropIndex','addPrimary','dropPrimary','addUnique','addCheck','dropConstraint','addForeign','dropForeign'];
export function buildDDL(d:Draft,e:Engine):DdlStep[]{
 ensure(supported(d.action,e),e==='sqlite'?rebuild:'This operation is not supported by this engine.');
 const t=()=>table(d.table,e),a=()=> 'ALTER TABLE '+t()+' ',n=()=>id(d.name,e),c=()=>id(d.column,e),cols=()=>{ensure(d.columns.length>0&&new Set(d.columns).size===d.columns.length,'Select distinct columns.');return d.columns.map(x=>id(x,e)).join(', ');},obj=()=>table({schema:d.table.schema,name:d.name},e);
 const step=(sql:string,warning?:string)=>[{sql:sql.trim().replace(/;+\s*$/,'')+';',warning}];
 switch(d.action){
 case 'createTable':{
  ensure(d.newColumns.length>0,'Add at least one column.');
  ensure(new Set(d.newColumns.map(c=>c.name.toLowerCase())).size===d.newColumns.length,'Column names must be distinct.');
  const pk=d.newColumns.filter(c=>c.primary),inline=e==='sqlite'&&pk.length===1;
  ensure(d.newColumns.filter(c=>c.identity).length<=1,'Only one identity column is supported by this form.');
  const definitions=d.newColumns.map(c=>colSql(c,e,inline&&c.primary));
  if(pk.length&&!inline)definitions.push('PRIMARY KEY ('+pk.map(c=>id(c.name,e)).join(', ')+')');
  for(const fk of d.inlineForeign??[]){ensure(fk.columns.every(c=>d.newColumns.some(x=>x.name===c)),'Foreign key source columns must exist in the new table.');const rules=e==='mssql'?['NO ACTION','CASCADE','SET NULL','SET DEFAULT']:mysql(e)?['NO ACTION','RESTRICT','CASCADE','SET NULL']:['NO ACTION','RESTRICT','CASCADE','SET NULL','SET DEFAULT'];ensure(fk.columns.length>0&&fk.columns.length===fk.targetColumns.length&&new Set(fk.columns).size===fk.columns.length&&new Set(fk.targetColumns).size===fk.targetColumns.length,'Select matching foreign key columns.');ensure(rules.includes(fk.onDelete)&&rules.includes(fk.onUpdate),'Unsupported referential action.');definitions.push('CONSTRAINT '+id(fk.name,e)+' FOREIGN KEY ('+fk.columns.map(c=>id(c,e)).join(', ')+') REFERENCES '+table(fk.target,e)+' ('+fk.targetColumns.map(c=>id(c,e)).join(', ')+') ON DELETE '+fk.onDelete+' ON UPDATE '+fk.onUpdate);}
  return step('CREATE TABLE '+obj()+' (\n  '+definitions.join(',\n  ')+'\n)');
 }
 case 'renameTable':return step(e==='mssql'?'EXEC sp_rename '+literal(t(),e)+', '+literal(d.name,e)+", N'OBJECT'":a()+'RENAME TO '+n(),'Dependencies and saved queries may need updating.');
 case 'dropTable':return step('DROP TABLE '+t(),destructive);
 case 'truncate':return step(e==='sqlite'?'DELETE FROM '+t():'TRUNCATE TABLE '+t(),destructive+(e==='sqlite'?' SQLite DELETE does not reset identity counters.':''));
 case 'copyTable':return step(e==='postgres'?'CREATE TABLE '+obj()+' (LIKE '+t()+' INCLUDING ALL)':mysql(e)?'CREATE TABLE '+obj()+' LIKE '+t():e==='sqlite'?'CREATE TABLE '+obj()+' AS SELECT * FROM '+t():'SELECT * INTO '+obj()+' FROM '+t(),e==='postgres'||mysql(e)?'Structure copy only. Foreign keys, triggers and some attributes are not copied.':'Data copy only. Constraints, indexes and triggers are not preserved.');
 case 'addColumn':ensure(!d.definition.primary&&!d.definition.identity,'Use a separate key operation or Advanced SQL for identity on an existing table.');ensure(e!=='sqlite'||(!d.definition.unique&&d.definition.defaultKind!=='now'),'SQLite ADD COLUMN cannot add UNIQUE or CURRENT_TIMESTAMP here.');return step(a()+(e==='mssql'?'ADD ':'ADD COLUMN ')+colSql(d.definition,e));
 case 'renameColumn':return step(e==='mssql'?'EXEC sp_rename '+literal(t()+'.'+c(),e)+', '+literal(d.name,e)+", N'COLUMN'":a()+'RENAME COLUMN '+c()+' TO '+n(),'Requires a modern engine version. Review dependent queries.');
 case 'dropColumn':return step(a()+'DROP COLUMN '+c(),destructive);
 case 'alterType':{
  const type=typeSql(d.definition.type,e);
  if(e==='postgres')return step(a()+'ALTER COLUMN '+c()+' TYPE '+type,'Existing values must be convertible. Use Advanced SQL for an explicit USING expression.');
  if(e==='mssql')return step(a()+'ALTER COLUMN '+c()+' '+type+(d.definition.nullable?' NULL':' NOT NULL'),review);
  return step(a()+'MODIFY COLUMN '+colSql({...d.definition,name:d.column,primary:false,unique:false,identity:false},e),review+' MySQL/MariaDB MODIFY replaces the full column definition.');
 }
 case 'alterNull':{
  if(e==='postgres')return step(a()+'ALTER COLUMN '+c()+(d.definition.nullable?' DROP NOT NULL':' SET NOT NULL'));
  if(e==='mssql')return step(a()+'ALTER COLUMN '+c()+' '+typeSql(d.definition.type,e)+(d.definition.nullable?' NULL':' NOT NULL'),review);
  return step(a()+'MODIFY COLUMN '+colSql({...d.definition,name:d.column,primary:false,unique:false,identity:false},e),review+' MySQL/MariaDB MODIFY replaces the full column definition.');
 }
 case 'setDefault':{const v=defaultSql(d.definition,e);ensure(!!v,'Choose a default value.');return step(e==='mssql'?a()+'ADD CONSTRAINT '+n()+' DEFAULT '+v+' FOR '+c():a()+'ALTER COLUMN '+c()+' SET DEFAULT '+v,e==='mssql'?'Drop the existing named default constraint first, if present.':undefined);}
 case 'dropDefault':return step(e==='mssql'?a()+'DROP CONSTRAINT '+n():a()+'ALTER COLUMN '+c()+' DROP DEFAULT');
 case 'createIndex':{
  const method=d.method.toUpperCase();ensure(method===''||(e==='postgres'&&['BTREE','HASH','GIN','GIST','BRIN'].includes(method)),'Unsupported index method.');
  ensure(!d.unique||!method||method==='BTREE','Unique PostgreSQL indexes require BTREE.');
  return step('CREATE '+(d.unique?'UNIQUE ':'')+'INDEX '+n()+' ON '+t()+(method?' USING '+method:'')+' ('+cols()+')');
 }
 case 'dropIndex':return step('DROP INDEX '+(mysql(e)||e==='mssql'?n()+' ON '+t():obj()),'Removing an index may slow queries or remove a uniqueness guarantee.');
 case 'addPrimary':return step(a()+(mysql(e)?'ADD PRIMARY KEY ':'ADD CONSTRAINT '+n()+' PRIMARY KEY ')+'('+cols()+')');
 case 'dropPrimary':return step(a()+(mysql(e)?'DROP PRIMARY KEY':'DROP CONSTRAINT '+n()),destructive);
 case 'addUnique':return step(a()+'ADD CONSTRAINT '+n()+' UNIQUE ('+cols()+')');
 case 'addCheck':ensure(!!d.expression.trim(),'Enter a CHECK expression.');return step(a()+'ADD CONSTRAINT '+n()+' CHECK ('+d.expression+')','Raw SQL expression: review it before executing.');
 case 'dropConstraint':return step(a()+'DROP CONSTRAINT '+n(),'Check engine version and constraint kind; use DROP INDEX or DROP FOREIGN KEY where required.');
 case 'addForeign':{
  const rules=e==='mssql'?['NO ACTION','CASCADE','SET NULL','SET DEFAULT']:mysql(e)?['NO ACTION','RESTRICT','CASCADE','SET NULL']:['NO ACTION','RESTRICT','CASCADE','SET NULL','SET DEFAULT'];
  ensure(rules.includes(d.onDelete)&&rules.includes(d.onUpdate),'Unsupported referential action.');ensure(d.targetColumns.length===d.columns.length&&d.targetColumns.length>0&&new Set(d.targetColumns).size===d.targetColumns.length,'Select matching source and target columns in the same order.');
  return step(a()+'ADD CONSTRAINT '+n()+' FOREIGN KEY ('+cols()+') REFERENCES '+table(d.target,e)+' ('+d.targetColumns.map(x=>id(x,e)).join(', ')+') ON DELETE '+d.onDelete+' ON UPDATE '+d.onUpdate,'Existing data and referenced keys must satisfy the new relationship.');
 }
 case 'dropForeign':return step(a()+(mysql(e)?'DROP FOREIGN KEY ':'DROP CONSTRAINT ')+n(),'This removes referential integrity enforcement.');
 case 'createSchema':return step('CREATE SCHEMA '+n());
 case 'dropSchema':return step('DROP SCHEMA '+n(),destructive+' No CASCADE is added.');
 case 'alterDatabase':{if(!/^[A-Za-z0-9_]+$/.test(d.expression)||!d.sql||!/^[A-Za-z0-9_]+$/.test(d.sql))throw Error('Enter a valid character set and collation.');return step('ALTER DATABASE '+n()+' CHARACTER SET '+d.expression+' COLLATE '+d.sql,'Changes defaults for new objects, not existing column definitions.');}
 case 'renameSchema':if(!d.expression.trim())throw Error('Enter the new schema name.');return step('ALTER SCHEMA '+n()+' RENAME TO '+quote(d.expression,e),'Existing qualified references may need updating.');
 case 'createDatabase':return step('CREATE DATABASE '+n(),'Requires database-administration privileges; use a separate administrative connection where required.');
 case 'dropDatabase':return step('DROP DATABASE '+n(),destructive+' Connect to a different database first.');
 case 'createView':ensure(/^\s*(SELECT|WITH)\b/i.test(d.expression),'Enter the SELECT query for the view.');return step('CREATE VIEW '+obj()+' AS '+d.expression,'Review the raw SELECT definition.');
 case 'dropView':return step('DROP VIEW '+obj(),destructive);
 case 'createSequence':return step('CREATE SEQUENCE '+obj()+' START WITH 1 INCREMENT BY 1');
 case 'dropSequence':return step('DROP SEQUENCE '+obj(),destructive);
 case 'advanced':ensure(!!d.sql.trim(),'Enter one SQL statement.');return step(d.sql,'Advanced SQL is executed exactly as shown. Database privileges apply. Do not include passwords in exported plans.');
 }
}
