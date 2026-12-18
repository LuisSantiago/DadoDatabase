import {test} from 'node:test';
import assert from 'node:assert/strict';
import {languages,defaultLanguage,validLanguage,translate} from '../src/i18n.ts';
test('English is always the default and invalid preferences fall back',()=>{assert.equal(defaultLanguage(),'en');assert.equal(validLanguage('es'),'es');assert.equal(validLanguage('invalid'),'en');assert.equal(translate('en','Nueva conexión'),'New connection');assert.equal(translate('es','Nueva conexión'),'Nueva conexión')});
test('all supported locales localize core navigation and preserve unknown strings',()=>{assert.equal(Object.keys(languages).length,12);for(const code of Object.keys(languages) as (keyof typeof languages)[]){for(const key of ['Nueva conexión','Datos','Ejecutar SQL','Idioma','Ir a la tabla'])assert.ok(translate(code,key).length>0);assert.equal(translate(code,'SQLSTATE 42P01'),'SQLSTATE 42P01')}assert.equal(translate('zh','Nueva conexión'),'新建连接');assert.equal(translate('pt','Guardar'),'Salvar');assert.equal(translate('ar','Idioma'),'اللغة');assert.equal(translate('de','No se pudo abrir el navegador.'),'Could not open browser.')});

import {preloadCopy,readPreloadPreference,writePreloadPreference,PRELOAD_KEY,MIN_PRELOAD_MS} from '../src/preloadContent.ts';
test('every advertised language has translated welcome and privacy copy',()=>{
 assert.deepEqual(Object.keys(preloadCopy).sort(),Object.keys(languages).sort());
 for(const code of Object.keys(languages) as (keyof typeof languages)[]){
  const copy=preloadCopy[code];
  for(const [key,value] of Object.entries(copy)){
   if(key==='tips'){assert.equal(value.length,3);assert.ok(Array.isArray(value)&&value.every(t=>t.length>10));}
   else{assert.equal(typeof value,'string');assert.ok(value.length>0);}
  }
  if(code!=='en')assert.notEqual(copy.showAtStartup,preloadCopy.en.showAtStartup);
 }
 assert.equal(preloadCopy.es.nonProfit,'Software sin ánimo de lucro.');
 assert.equal(preloadCopy.es.noTelemetry,'Sin telemetría ni analítica.');
 assert.equal(preloadCopy.es.showAtStartup,'Mostrar al iniciar');
 assert.ok(MIN_PRELOAD_MS>=1000&&MIN_PRELOAD_MS<=2000);
});
test('startup welcome is enabled by default and can be disabled or restored locally',()=>{
 const values=new Map<string,string>();
 const store={getItem:(key:string)=>values.get(key)??null,setItem:(key:string,v:string)=>{values.set(key,v)}};
 assert.equal(readPreloadPreference(store),true);
 writePreloadPreference(store,false);
 assert.equal(values.get(PRELOAD_KEY),'false');
 assert.equal(readPreloadPreference(store),false);
 writePreloadPreference(store,true);
 assert.equal(readPreloadPreference(store),true);
 assert.equal(readPreloadPreference({getItem(){throw Error('disabled')}}),true);
});
