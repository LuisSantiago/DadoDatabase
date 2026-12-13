import {chromium} from 'playwright';
import assert from 'node:assert/strict';
const browser=await chromium.launch({headless:true});
let page;
try{
 page=await browser.newPage({viewport:{width:1280,height:800}});
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto('http://127.0.0.1:4173',{waitUntil:'networkidle'});
 await page.getByText('DEMO · Sample data',{exact:true}).waitFor();
 await page.getByRole('button',{name:'Sample shop'}).waitFor();
 const data=await page.evaluate(async()=>{
  const bridge=window.__TAURI_INTERNALS__;
  const ws=JSON.parse(await bridge.invoke('load_workspace'));
  const result=await bridge.invoke('run_query',{profile:ws.profiles[0],sql:'SELECT count(*) AS total FROM orders',autoReconnect:true});
  const joined=await bridge.invoke('run_query',{profile:ws.profiles[0],sql:'SELECT c.name FROM customers c JOIN orders o ON o.customer_id=c.id WHERE o.id=1048'});
  let rejected=false;try{await bridge.invoke('run_query',{profile:{id:'external'},sql:'SELECT 1'})}catch{rejected=true}
  return {result,joined,rejected};
 });
 assert.equal(data.result.rows[0][0],'4');assert.equal(data.joined.rows[0][0],'Alex Rivera');assert.equal(data.rejected,true);
 await page.getByRole('button',{name:'Sample shop'}).click();
 await page.getByRole('button',{name:'Tables',exact:true}).first().click();
 await page.getByRole('button',{name:'orders',exact:true}).click();
 await page.getByRole('cell',{name:'1048',exact:true}).waitFor();
 await page.getByRole('button',{name:'ER diagram',exact:true}).click();
 await page.getByText('Entity relationship diagram',{exact:true}).waitFor();
 assert.equal(await page.locator('.diagram-table').count(),4);
 await page.locator('aside').getByRole('button',{name:'Schema designer',exact:true}).click();
 const designer=page.getByRole('dialog',{name:'Schema designer'});
 await designer.waitFor();
 await designer.locator('nav').getByRole('button',{name:'Create index',exact:true}).click();
 await designer.getByRole('combobox',{name:'Table',exact:true}).selectOption(JSON.stringify(['','orders']));
 await designer.getByLabel('Name',{exact:true}).fill('idx_demo_status');
 await designer.getByRole('checkbox',{name:'status',exact:true}).check();
 await designer.getByRole('button',{name:'Add to plan',exact:true}).click();
 await designer.getByText('Added to plan.',{exact:true}).waitFor();
 await designer.locator('.schema-footer').getByRole('button',{name:'Review changes',exact:true}).click();
 await designer.getByLabel('I reviewed the SQL and have a backup or accept the risk.').check();
 await designer.getByLabel('Confirm connection name').fill('Sample shop');
 await designer.getByRole('button',{name:'Apply changes',exact:true}).click();
 await designer.getByText('Changes applied. Reopen the designer for a fresh catalog.').waitFor();
 const verified=await page.evaluate(async()=>{const b=window.__TAURI_INTERNALS__;const ws=JSON.parse(await b.invoke('load_workspace'));return b.invoke('run_query',{profile:ws.profiles[0],sql:"SELECT name FROM sqlite_master WHERE type='index' AND name='idx_demo_status'"})});
 assert.equal(verified.rows[0][0],'idx_demo_status');
 await designer.getByRole('button',{name:'Close',exact:true}).click();
 page.on('dialog',d=>d.accept());
 await page.getByRole('button',{name:'Transactions',exact:true}).click();
 const tx=page.getByRole('dialog',{name:'Transactions'});
 await tx.getByRole('button',{name:'Begin transaction',exact:true}).click();
 await tx.getByText('Transaction open',{exact:true}).waitFor();
 await tx.getByRole('button',{name:'Close',exact:true}).last().click();
 await page.evaluate(async()=>{const b=window.__TAURI_INTERNALS__;const ws=JSON.parse(await b.invoke('load_workspace'));await b.invoke('run_query',{profile:ws.profiles[0],sql:"UPDATE orders SET status='test' WHERE id=1048"});});
 await page.getByRole('button',{name:'Transactions',exact:true}).click();
 await tx.getByText("UPDATE orders SET status='test' WHERE id=1048",{exact:true}).waitFor();
 await tx.getByLabel('I reviewed the pending changes.').check();
 await tx.getByRole('button',{name:'Rollback',exact:true}).click();
 await tx.getByText('No managed transaction',{exact:true}).waitFor();
 await tx.getByRole('button',{name:'Close',exact:true}).last().click();
 const result=await page.evaluate(async()=>{const b=window.__TAURI_INTERNALS__;const ws=JSON.parse(await b.invoke('load_workspace'));return b.invoke('run_query',{profile:ws.profiles[0],sql:'SELECT status FROM orders WHERE id=1048'})});
 assert.equal(result.rows[0][0],'paid');
 const committed=await page.evaluate(async()=>{const b=window.__TAURI_INTERNALS__;const ws=JSON.parse(await b.invoke('load_workspace'));const profile=ws.profiles[0];await b.invoke('transaction_action',{profile,action:'begin',confirmed:true});await b.invoke('run_query',{profile,sql:"UPDATE orders SET status='shipped' WHERE id=1048"});await b.invoke('transaction_action',{profile,action:'commit',confirmed:true});return b.invoke('run_query',{profile,sql:'SELECT status FROM orders WHERE id=1048'})});
 assert.equal(committed.rows[0][0],'shipped');
 await page.getByRole('button',{name:'Settings',exact:true}).click();
 const settings=page.getByRole('dialog',{name:'Settings'});
 await settings.waitFor();
 assert.equal(await page.locator('.shell > main').evaluate(el=>el.inert),true);
 assert.equal(await page.locator('.shell > aside').evaluate(el=>el.inert),true);
 const before=await page.locator('.shell > aside').evaluate(el=>el.scrollTop);
 await page.mouse.move(20,300);await page.mouse.wheel(0,650);
 assert.equal(await page.locator('.shell > aside').evaluate(el=>el.scrollTop),before);
 await settings.getByRole('button',{name:'Cancel',exact:true}).click();
 await page.waitForFunction(()=>!document.querySelector('.shell > main').inert);
 assert.deepEqual(errors,[]);
}catch(error){
 if(page){
  console.error('Browser state at failure:',(await page.locator('body').innerText().catch(()=>'' )).slice(0,6000));
  await page.screenshot({path:'browser-failure.png',fullPage:true}).catch(()=>{});
 }
 throw error;
}finally{await browser.close()}
