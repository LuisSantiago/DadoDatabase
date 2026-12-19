import {chromium} from 'playwright';
import {mkdir} from 'node:fs/promises';
const dir='docs/screenshots';
await mkdir(dir,{recursive:true});
const browser=await chromium.launch({headless:true});
let page;
try{
 page=await browser.newPage({viewport:{width:1280,height:800},deviceScaleFactor:1});
 const pageErrors=[];
 page.on('pageerror',error=>{pageErrors.push(error);console.error('Browser error:',error.stack||error.message)});
 await page.addInitScript(()=>{
  const profile={id:'demo',name:'Demo workspace',engine:'postgres',host:'localhost',port:5432,database:'sample',user:'demo',tls:true,readOnly:true,ssh:null,remember:false};
  const fields={customers:[['id','integer','NO','1'],['name','text','NO','0'],['email','text','YES','0']],orders:[['id','integer','NO','1'],['customer_id','integer','NO','0'],['total','numeric','NO','0'],['status','text','NO','0']],products:[['id','integer','NO','1'],['name','text','NO','0'],['price','numeric','NO','0']],order_items:[['id','integer','NO','1'],['order_id','integer','NO','0'],['product_id','integer','NO','0'],['quantity','integer','NO','0']]};
  const catalog=Object.entries(fields).flatMap(([name,cols])=>cols.map(([c,type,nullable,pk])=>['public',name,c,type,nullable,null,pk]));
  const relations=[['public','orders','fk_customer','public','customers','customer_id','id','1'],['public','order_items','fk_order','public','orders','order_id','id','1'],['public','order_items','fk_product','public','products','product_id','id','1']];
  const result=(columns,rows)=>({columns,rows,affected:0,truncated:false,elapsedMs:24});
  let cb=0,connectionState='connected';
  window.__demoReconnectCalls=0;
  window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>++cb,unregisterCallback:()=>{},invoke:async(cmd,args={})=>{
   if(cmd==='load_workspace')return JSON.stringify({profiles:[profile],favorites:[{id:'fav',profileId:'demo',name:'Recent orders',sql:"SELECT * FROM orders WHERE status = 'paid';"}],history:[],theme:'dark',language:'en',checkUpdates:new URLSearchParams(location.search).has('startup-auto')});
   if(cmd==='save_workspace'||cmd==='frontend_ready'||cmd==='set_idle_timeout')return null;
   if(cmd==='connection_status')return {demo:connectionState};
   if(cmd==='transaction_status')return {demo:{state:'none',startedAt:null,count:0,pending:[],events:[]}};
   if(cmd==='reconnect'){window.__demoReconnectCalls++;connectionState='connected';return null;}
   if(cmd==='disconnect'){connectionState='disconnected';return null;}
   if(cmd==='plugin:app|version')return '0.10.5';
   if(cmd==='suite_build_info')return {version:'0.10.5',platform:'linux',arch:'x86_64',build:'test',revision:'local'};
   if(cmd==='suite_releases'){
    await new Promise(resolve=>setTimeout(resolve,300));
    return [{application_id:2,version:'0.10.6-preview',status:'published',channel:'preview',linux_x64_appimage_url:'https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.6-preview/DadoDatabase_0.10.6_amd64.AppImage'}];
   }
   if(cmd==='run_query'){
    const sql=args.sql.toLowerCase();
    if(sql.includes('information_schema.schemata'))return result(['schema_name'],[['public']]);
     if(sql.includes('information_schema.tables'))return result(['table_schema','table_name'],Object.keys(fields).map(n=>['public',n]));
    if(sql.includes('pg_attribute')&&sql.includes("k.contype='p'"))return result(['schema','table','column','type','nullable','default','pk'],catalog);
    if(sql.includes('pg_constraint')&&sql.includes("k.contype='f'"))return result(['schema','table','constraint','target_schema','target_table','column','target_column','ordinal'],relations);
    if(sql.includes('orders'))return result(['id','customer_id','total','status'],[['1048','42','125.00','paid'],['1047','56','89.90','paid'],['1046','18','210.00','pending'],['1045','92','49.50','paid']]);
    return result(['id','name'],[['42','Sample customer']]);
   }
   return null;
  }};
 });
 await page.goto('http://127.0.0.1:1420/?startup-auto',{waitUntil:'domcontentloaded'});
 const welcome=page.locator('dialog.dado-preload');
 await welcome.getByRole('progressbar').waitFor();
 if(!await welcome.getByRole('checkbox',{name:'Show on startup',exact:true}).isChecked())throw Error('Welcome should be enabled by default');
 await welcome.getByRole('button',{name:'Continue',exact:true}).click();
 await welcome.waitFor({state:'detached'});
 await page.locator('.suite-mini-progress').waitFor({state:'hidden'});
 if(await page.locator('dialog.suite-dialog').count())throw Error('Dismissing the welcome must not reopen an update dialog');
 await page.goto('http://127.0.0.1:1420',{waitUntil:'networkidle'});
 // A new installation always shows the welcome, including when updates are disabled.
 await welcome.waitFor();
 await welcome.getByRole('button',{name:'Continue',exact:true}).click();
 await welcome.waitFor({state:'detached'});
 await page.keyboard.press('F1');
 const helpCheck=page.locator('.help-update-controls').getByRole('button',{name:'Check for updates',exact:true});
 const updates=page.locator('dialog.suite-dialog');
 await helpCheck.click();
 await updates.getByRole('button',{name:'Download',exact:true}).waitFor();
 await page.keyboard.press('Escape');
 await updates.waitFor({state:'detached'});
 await helpCheck.waitFor();
 await helpCheck.click();
 await updates.getByRole('button',{name:'Close',exact:true}).last().click();
 await updates.waitFor({state:'detached'});
 await helpCheck.waitFor();
 await page.locator('.help-update-controls').locator('..').locator('.modal-head button').click();
 await page.locator('aside .connection-name').filter({hasText:'Demo workspace'}).click();
 await page.locator('.database-link').filter({hasText:'public'}).waitFor();
 await page.locator('.database-link').filter({hasText:'public'}).click();
 await page.locator('.object-tree .tree-group[aria-expanded]').first().click();
 await page.getByRole('button',{name:'public.orders',exact:true}).click();
 await page.getByRole('cell',{name:'1048',exact:true}).waitFor();
 await page.screenshot({path:dir+'/workspace.png'});
 await page.getByRole('button',{name:'New connection',exact:true}).first().click();
 await page.getByText('Import connection URL',{exact:true}).waitFor();
 await page.screenshot({path:dir+'/connection.png'});
 await page.locator('.overlay .modal-head button').click();
 await page.locator('.table-tools').getByRole('button',{name:'Diagram',exact:true}).click();
 await page.getByText('Entity relationship diagram',{exact:true}).waitFor();
 await page.locator('.diagram-table').nth(3).waitFor();
 if(await page.locator('.diagram-table').count()!==4)throw Error('Expected four demo tables');
 if(pageErrors.length)throw Error('Browser errors: '+pageErrors.map(e=>e.message).join('; '));
 await page.screenshot({path:dir+'/relationships.png'});
 const openSettings=page.locator('header').getByRole('button',{name:'Settings',exact:true});
 const settings=page.getByRole('dialog',{name:'Settings',exact:true});
 await openSettings.click();
 await settings.waitFor();
 await settings.getByRole('button',{name:'Connections',exact:true}).click();
 await settings.getByText('Idle disconnect (seconds)',{exact:true}).waitFor();
 await settings.getByLabel('Idle disconnect (seconds)',{exact:false}).fill('30');
 await settings.getByRole('button',{name:'Save',exact:true}).click();
 await settings.waitFor({state:'hidden'});
 await openSettings.click();
 await settings.waitFor();
 await settings.getByRole('button',{name:'Connections',exact:true}).click();
 if(await settings.getByLabel('Idle disconnect (seconds)',{exact:false}).inputValue()!=='30')throw Error('Settings were not saved');
 await settings.getByRole('button',{name:'Cancel',exact:true}).click();
 await settings.waitFor({state:'hidden'});
 page.on('dialog',d=>d.accept());
 await page.locator('footer').getByRole('button',{name:'Disconnect',exact:true}).click();
 await page.locator('.connection-state.disconnected').waitFor();
 await page.locator('footer').getByRole('button',{name:'Reconnect',exact:true}).click();
 await page.waitForFunction(()=>window.__demoReconnectCalls===1);
 await page.locator('.connection-state.connected').waitFor();
 await page.locator('.object-tree .tree-line button[aria-expanded="false"]').first().waitFor();
 await page.waitForFunction(()=>!document.querySelector('aside .connection button[title="Tables"]')?.disabled);
 if(await page.locator('.object-tree .table-link').count()!==0)throw Error('Schemas must be collapsed on reconnect');
 await page.locator('aside').getByRole('button',{name:'Schema designer',exact:true}).click();
 const designer=page.getByRole('region',{name:'Schema designer'});
 await designer.waitFor();
 await designer.locator('nav').getByRole('button',{name:'Create index',exact:true}).click();
 await designer.getByRole('combobox',{name:'Table',exact:true}).selectOption(JSON.stringify(['public','orders']));
 await designer.getByLabel('Name',{exact:true}).fill('idx_orders_status');
 await designer.getByRole('checkbox',{name:'status',exact:true}).check();
 await designer.getByRole('button',{name:'Add to plan',exact:true}).click();
 await designer.getByText('Added to plan.',{exact:true}).waitFor();
 await page.screenshot({path:dir+'/schema-designer.png'});
 await designer.getByRole('button',{name:'Close',exact:true}).click();
 await page.locator('header').getByRole('button',{name:'Transactions',exact:true}).click();
 await page.getByRole('dialog',{name:'Transactions'}).waitFor();
 await page.screenshot({path:dir+'/transactions.png'});
 if(pageErrors.length)throw Error('Browser errors: '+pageErrors.map(e=>e.message).join('; '));
}catch(error){
 if(page){
  console.error('Browser state at failure:',(await page.locator('body').innerText().catch(()=>'' )).slice(0,6000));
  await page.screenshot({path:'browser-failure.png',fullPage:true}).catch(()=>{});
 }
 throw error;
}finally{await browser.close()}
