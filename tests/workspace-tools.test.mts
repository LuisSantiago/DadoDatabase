import test from 'node:test';
import assert from 'node:assert/strict';
import {tabsToClose,configurationBackup,csvText} from '../src/workspaceTools.ts';
test('bulk close protects pinned tabs',()=>{const tabs=[{id:'p',pinned:true},{id:'a'},{id:'b'},{id:'c'}];assert.deepEqual(tabsToClose(tabs,'b','left'),['a']);assert.deepEqual(tabsToClose(tabs,'b','right'),['c']);assert.deepEqual(tabsToClose(tabs,'b','others'),['a','c']);assert.deepEqual(tabsToClose(tabs,'p','one'),[]);assert.deepEqual(tabsToClose(tabs,'b','all'),['a','b','c']);});
test('configuration backup uses allowlisted connection fields',()=>{const p={id:'a',name:'db',engine:'postgres',host:'localhost',port:5432,database:'sample',user:'user',tls:true,readOnly:true,remember:true,password:'sql-secret',folderId:'f',ssh:{host:'host',port:22,user:'user',auth:'key',keyPath:'/path/to/key',knownHosts:'/path/to/hosts',password:'ssh-secret'},aws:{region:'eu-west-1',profile:'default',catalog:'catalog',workgroup:'primary',output:'s3://bucket/',secretAccessKey:'aws-secret'}};const source={profiles:[p],folders:[{id:'f',name:'Test',collapsed:true}],theme:'dark',history:[{sql:'secret-query'}],favorites:[{sql:'secret-favorite'}],secrets:{a:'secret-keyring'}};const config=configurationBackup(source);assert.equal(config.profiles[0].remember,false);assert.equal(config.profiles[0].folderId,'f');assert.equal(config.folders[0].collapsed,true);const raw=JSON.stringify(config);for(const secret of ['sql-secret','ssh-secret','aws-secret','secret-query','secret-favorite','secret-keyring'])assert.ok(!raw.includes(secret));});
test('csv exports headers on empty results and escapes quotes',()=>{assert.equal(csvText(['id','name'],[]),'"id","name"\r\n');assert.equal(csvText(['name'],[['a"b'],[null]]),'"name"\r\n"a""b"\r\n""\r\n');});

import {tsvText,parseTsv} from '../src/workspaceTools.ts';
test('row clipboard preserves quotes, tabs and line breaks',()=>{
 const rows=[['1','a\tb','"quotes"'],['2','line\nnext','']];
 assert.deepEqual(parseTsv(tsvText(rows)),rows);
 assert.equal(tsvText([[null,'NULL']]),'NULL\tNULL');
});
