import {test} from 'node:test';
import assert from 'node:assert/strict';
import {parseConnection,updateSql,relationWhere,decodeCatalog,selectSql,ddlQuery,dataPredicate} from '../src/schema.ts';
test('URL decoding and safe defaults',()=>{const p=parseConnection('postgresql://u:p%40ss@db.example:5433/my%20db?sslmode=require');assert.equal(p.password,'p@ss');assert.equal(p.database,'my db');assert.equal(p.port,5433);assert.equal(p.tls,true);assert.equal(parseConnection('mysql://u:p@localhost/db?ssl=false').tls,false);assert.equal(parseConnection('sqlite:///tmp/a.db').database,'/tmp/a.db');assert.throws(()=>parseConnection('https://x/db'));});
const c=decodeCatalog([['s','t','id','integer','NO',null,'1'],['s','t','tenant','integer','NO',null,'2'],['s','t','name','text','YES',null,'0']],[['s','t','fk','s','parent','id','id','1'],['s','t','fk','s','parent','tenant','tenant','2']],false);
test('edit is constrained by all primary key parts',()=>{const t={schema:'s',name:'t'};assert.equal(updateSql(t,c.columns,['id','tenant','name'],['1','2','old'],'name',{kind:'null'},'postgres'),'UPDATE "s"."t" SET "name" = NULL WHERE "id" = 1 AND "tenant" = 2;');assert.throws(()=>updateSql(t,c.columns,['id','name'],['1','old'],'name',{kind:'null'},'postgres'));assert.throws(()=>updateSql(t,c.columns,['id','tenant'],['1 OR 1=1','2'],'name',{kind:'null'},'postgres'));});
test('foreign keys use every part',()=>{assert.equal(relationWhere(c.relations[0],false,c,['id','tenant'],['1','2'],'postgres'),'"id" = 1 AND "tenant" = 2');assert.match(selectSql({schema:'dbo',name:'users'},'mssql','','[id]',100),/OFFSET 100 ROWS FETCH NEXT 100 ROWS ONLY/);});

test('safe text values',()=>{const t={schema:'s',name:'t'};const q=updateSql(t,c.columns,['id','tenant','name'],['1','2','old'],'name',{kind:'text',text:"a'b\\c"},'mysql');assert.match(q,/CONVERT\(X'6127625c63' USING utf8mb4\)/);});

test('safe filters and DDL introspection',()=>{assert.equal(dataPredicate('name','null','','sqlite'),'"name" IS NULL');assert.equal(ddlQuery({schema:'',name:'test'},'sqlite'),"SELECT sql FROM sqlite_master WHERE name='test' AND type IN ('table','view')");});
