import {test} from 'node:test';
import assert from 'node:assert/strict';
import {defaults,normalizeSettings} from '../src/preferences.ts';
test('defaults and disabling idle disconnect',()=>{assert.deepEqual(normalizeSettings(),defaults);assert.equal(normalizeSettings({idleSeconds:0}).idleSeconds,0);assert.equal(normalizeSettings({autoReconnect:false}).autoReconnect,false)});
test('settings clamp invalid inputs and keep page size within result limit',()=>{const p=normalizeSettings({idleSeconds:-10,queryTimeout:9000,connectTimeout:0,rowLimit:100,pageSize:1000,fontSize:NaN});assert.equal(p.idleSeconds,0);assert.equal(p.queryTimeout,3600);assert.equal(p.connectTimeout,1);assert.equal(p.pageSize,100);assert.equal(p.fontSize,14)});

test('new page default is 15; migrate old default without overriding custom sizes',()=>{assert.equal(normalizeSettings().pageSize,15);assert.equal(normalizeSettings({pageSize:50}).pageSize,15);assert.equal(normalizeSettings({pageSize:100}).pageSize,100);assert.equal(normalizeSettings({pageSize:50,pageSizeRevision:1}).pageSize,50)});
