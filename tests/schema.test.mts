import {test} from 'node:test';
import assert from 'node:assert/strict';
import {parseConnection,updateSql,relationWhere,decodeCatalog,selectSql,ddlQuery,dataPredicate} from '../src/schema.ts';
test('URL decoding and safe defaults',()=>{const p=parseConnection('postgresql://u:p%40ss@db.example:5433/my%20db?sslmode=require');assert.equal(p.password,'p@ss');assert.equal(p.database,'my db');assert.equal(p.port,5433);assert.equal(p.tls,true);assert.equal(parseConnection('mysql://u:p@localhost/db?ssl=false').tls,false);assert.equal(parseConnection('sqlite:///tmp/a.db').database,'/tmp/a.db');assert.throws(()=>parseConnection('https://x/db'));});
const c=decodeCatalog([['s','t','id','integer','NO',null,'1'],['s','t','tenant','integer','NO',null,'2'],['s','t','name','text','YES',null,'0']],[['s','t','fk','s','parent','id','id','1'],['s','t','fk','s','parent','tenant','tenant','2']],false);
test('edit is constrained by all primary key parts',()=>{const t={schema:'s',name:'t'};assert.equal(updateSql(t,c.columns,['id','tenant','name'],['1','2','old'],'name',{kind:'null'},'postgres'),'UPDATE "s"."t" SET "name" = NULL WHERE "id" = 1 AND "tenant" = 2;');assert.throws(()=>updateSql(t,c.columns,['id','name'],['1','old'],'name',{kind:'null'},'postgres'));assert.throws(()=>updateSql(t,c.columns,['id','tenant'],['1 OR 1=1','2'],'name',{kind:'null'},'postgres'));});
test('foreign keys use every part',()=>{assert.equal(relationWhere(c.relations[0],false,c,['id','tenant'],['1','2'],'postgres'),'"id" = 1 AND "tenant" = 2');assert.match(selectSql({schema:'dbo',name:'users'},'mssql','','[id]',100),/OFFSET 100 ROWS FETCH NEXT 100 ROWS ONLY/);});

test('safe text values',()=>{const t={schema:'s',name:'t'};const q=updateSql(t,c.columns,['id','tenant','name'],['1','2','old'],'name',{kind:'text',text:"a'b\\c"},'mysql');assert.match(q,/CONVERT\(X'6127625c63' USING utf8mb4\)/);});

test('safe filters and DDL introspection',()=>{assert.equal(dataPredicate('name','null','','sqlite'),'"name" IS NULL');assert.equal(ddlQuery({schema:'',name:'test'},'sqlite'),"SELECT sql FROM sqlite_master WHERE name='test' AND type IN ('table','view')");});

test('unescaped email user and reserved password characters',()=>{
 const p=parseConnection('mariadb://demo@example.org:fake#123@db.example.org:3123/sample_db');
 assert.equal(p.engine,'mariadb');assert.equal(p.user,'demo@example.org');assert.equal(p.password,'fake#123');
 assert.equal(p.host,'db.example.org');assert.equal(p.port,3123);assert.equal(p.database,'sample_db');assert.equal(p.tls,true);
 const q=parseConnection('postgresql://demo%40example.org:p%40ss#word@db.example.org:5432/sample?sslmode=disable');
 assert.equal(q.user,'demo@example.org');assert.equal(q.password,'p@ss#word');assert.equal(q.tls,false);
 const v=parseConnection('mysql://demo:p#%/?:@word@[2001:db8::1]:3307/sample');
 assert.equal(v.password,'p#%/?:@word');assert.equal(v.host,'2001:db8::1');assert.equal(v.port,3307);
 assert.throws(()=>parseConnection('mariadb://demo:fake#123@db.example.org:99999/sample'),/URL de conexión inválida/);
 assert.equal(parseConnection('mysql://demo:p%23ss@db.example.org/sample').password,'p#ss');
});

test('foreign key navigation uses selected non-PK source value and not entire table',()=>{const catalog=decodeCatalog([['s','orders','id','integer','NO',null,'1'],['s','orders','customer_id','integer','YES',null,'0'],['s','customers','id','integer','NO',null,'1']],[['s','orders','fk_customer','s','customers','customer_id','id','1']],false);const fk=catalog.relations[0];assert.equal(relationWhere(fk,false,catalog,['id','customer_id'],['100','42'],'postgres'),'"id" = 42');assert.match(selectSql(fk.to,'postgres',relationWhere(fk,false,catalog,['id','customer_id'],['100','42'],'postgres')),/WHERE "id" = 42/);assert.throws(()=>relationWhere(fk,false,catalog,['id','customer_id'],['100',null],'postgres'));});

import {tableCatalogQueries,mergeTableCatalog,catalogForTable} from '../src/schema.ts';
test('table metadata is scoped on the server for every engine',()=>{
 const t={schema:'tenant_20',name:'customers'};
 for(const e of ['postgres','mysql','mariadb','mssql','athena'] as const){const [c,r]=tableCatalogQueries(e,t);assert.ok(c.includes('tenant_20')||c.includes('74656e616e745f3230'));assert.ok(c.includes('customers')||c.includes('637573746f6d657273'));if(e!=='athena')assert.ok(r.includes('customers')||r.includes('637573746f6d657273'));}
 const [c,r]=tableCatalogQueries('sqlite',{schema:'',name:'customers'});assert.match(c,/pragma_table_info\('customers'\)/);assert.match(r,/pragma_foreign_key_list\('customers'\)/);assert.ok(!c.includes('sqlite_master'));
});
test('table cache does not pretend to be a complete catalog or unlock partial keys',()=>{
 const a={schema:'a',name:'t'},b={schema:'b',name:'t'};
 const ca=decodeCatalog([['a','t','id','int','NO',null,'1']],[],false),cb=decodeCatalog([['b','t','id','int','NO',null,'1']],[],true);
 const merged=mergeTableCatalog(mergeTableCatalog(undefined,a,ca),b,cb);
 assert.equal(merged.truncated,true);assert.equal(catalogForTable(merged,a)?.truncated,false);assert.equal(catalogForTable(merged,b)?.truncated,true);assert.equal(catalogForTable(merged,{schema:'c',name:'t'}),undefined);
});

import {combineFilters,describeFilters,type DataFilter} from '../src/schema.ts';
test('typed AND/OR filters are safe, human readable and preserve precision',()=>{
 const conditions:DataFilter[]=[{column:'id',operator:'gte',value:'9007199254740993',join:'AND'},{column:'name',operator:'contains',value:"O'Reilly_%",join:'AND'},{column:'deleted_at',operator:'null',value:'',join:'OR'}];
 const cols=[{name:'id',type:'bigint'},{name:'name',type:'varchar(255)'},{name:'deleted_at',type:'timestamp'}];
 const q=combineFilters(conditions,cols,'mysql');
 assert.match(q,/9007199254740993/);assert.match(q,/O''Reilly!_!%/);assert.match(q,/ESCAPE '!'/);assert.match(q,/ OR `deleted_at` IS NULL\)$/);
 assert.match(describeFilters(conditions),/O'Reilly_%/);assert.doesNotMatch(describeFilters(conditions),/CONVERT/);
 assert.throws(()=>combineFilters([{...conditions[0],value:'0 OR 1=1'}],cols,'mysql'));
 assert.throws(()=>combineFilters([{...conditions[0],column:'unknown'}],cols,'sqlite'));
 assert.equal(dataPredicate('active','eq','true','postgres','boolean'),'"active" = TRUE');
 assert.match(dataPredicate('name','eq',"a\\b",'mysql'),/CONVERT\(X'/);
 assert.equal(dataPredicate('status','ne','paid','sqlite','text'),'"status" <> \'paid\'');
});
