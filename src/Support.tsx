import {forwardRef,useEffect,useImperativeHandle,useRef,useState} from 'react';
import {check,type Update} from '@tauri-apps/plugin-updater';
import {relaunch} from '@tauri-apps/plugin-process';
import {openUrl} from '@tauri-apps/plugin-opener';
import {Coffee,Bug,RefreshCw,X} from 'lucide-react';
import {type Language,translate} from './i18n';
export type SupportHandle={isOpen:()=>boolean};
const enabled=import.meta.env.VITE_UPDATE_CHANNEL==='true';
const publicRepo=import.meta.env.VITE_PUBLIC_REPO==='LuisSantiago/DadoDatabase';
const repo=publicRepo?'DadoDatabase':'Dabase';
type Props={version:string;lang:Language;ready:boolean;busy:boolean;auto:boolean;onAuto:(v:boolean)=>void;beforeInstall:()=>Promise<unknown>};
export const Support=forwardRef<SupportHandle,Props>(function Support({version,lang,ready,busy,auto,onAuto,beforeInstall},ref){
 const t=(s:string)=>translate(lang,s);
 const [modal,setModal]=useState<'updates'|'feedback'|null>(null),[pending,setPending]=useState<Update|null>(null),[status,setStatus]=useState(''),[working,setWorking]=useState(false),[installing,setInstalling]=useState(false);
 const checked=useRef(false),lock=useRef(false),pendingRef=useRef<Update|null>(null);
 useImperativeHandle(ref,()=>({isOpen:()=>!!modal||installing}),[modal,installing]);
 useEffect(()=>()=>{void pendingRef.current?.close().catch(()=>{})},[]);
 async function look(manual=false){
  if(manual)setModal('updates');
  if(lock.current)return;
  if(!enabled){setStatus('Canal de actualizaciones aún no configurado.');return}
  lock.current=true;setWorking(true);setStatus('Comprobando…');
  try{const u=await check({timeout:8000});if(pendingRef.current)await pendingRef.current.close().catch(()=>{});pendingRef.current=u;setPending(u);setStatus(u?'Actualización disponible':'No hay actualizaciones disponibles.');if(u)setModal('updates')}
  catch{setStatus('No se pudo comprobar la actualización.')}
  finally{lock.current=false;setWorking(false)}
 }
 useEffect(()=>{if(ready&&auto&&!checked.current){checked.current=true;void look()}},[ready,auto]);
 async function install(){
  if(!pending||busy||lock.current)return;
  if(!confirm(lang==='es'?'¿Instalar la actualización firmada y reiniciar? Se recuperarán las pestañas SQL, pero no los resultados de las tablas.':t('Conservar consultas sin guardar antes de actualizar.')))return;
  lock.current=true;setInstalling(true);setStatus('Descargando e instalando…');
  try{await beforeInstall();await pending.downloadAndInstall();await relaunch()}
  catch{setStatus('No se pudo instalar la actualización.');setInstalling(false);lock.current=false}
 }
 async function external(url:string){try{await openUrl(url)}catch{alert(t('No se pudo abrir el navegador.'))}}
 function report(kind:'bug'|'feature'){
  const title=kind==='bug'?'[Bug] ':'[Feature] ';
  const body=kind==='bug'?'## What happened?\n\n## Steps to reproduce\n\n## Expected behavior\n\n':'## Suggestion\n\n## Why is it useful?\n\n';
  const qs=new URLSearchParams({title,body:body+'Version: '+version+'\n\nPlease do not include passwords, SQL queries or private data.'});
  void external('https://github.com/LuisSantiago/'+repo+'/issues/new?'+qs.toString());
 }
 return <div className="support">
 <button className="coffee" title={t('Apoyar el proyecto')} onClick={()=>external('https://github.com/sponsors/LuisSantiago')}><Coffee size={16}/> <span>Buy me a coffee</span></button>
 <button title={t('Errores y sugerencias')} onClick={()=>setModal('feedback')}><Bug size={16}/><span>{t('Errores y sugerencias')}</span></button>
 <button title={t('Buscar actualizaciones')} onClick={()=>look(true)}><RefreshCw size={16} className={working?'spinning':''}/>{pending&&<span className="update-dot"/>}</button>
 {modal&&<div className="overlay support-overlay"><div className="modal"><div className="modal-head"><h2>{t(modal==='updates'?'Buscar actualizaciones':'Errores y sugerencias')}</h2><button disabled={installing} onClick={()=>setModal(null)}><X/></button></div>
 {modal==='updates'?<><p>DadoDatabase {version}{pending?' → '+pending.version:''}</p><p role="status">{t(status)}</p>{pending?.body&&<pre className="release-notes">{pending.body}</pre>}<label className="check"><input type="checkbox" checked={auto} onChange={e=>onAuto(e.target.checked)}/> {t('Comprobar al iniciar')}</label><div className="modal-actions"><span className="spacer"/><button disabled={working||installing} onClick={()=>look(true)}>{t('Buscar actualizaciones')}</button><button disabled={installing} onClick={()=>setModal(null)}>{t('Más tarde')}</button>{pending&&<button className="primary" disabled={busy||working||installing} onClick={install}>{t('Actualizar ahora')}</button>}</div></>:<><p>{t('No adjuntes contraseñas, consultas ni datos privados.')}</p>{!publicRepo&&<p className="hint">{t('El repositorio actual es privado: solo usuarios autorizados pueden enviar informes.')}</p>}<div className="modal-actions"><button onClick={()=>report('bug')}><Bug size={16}/>{t('Reportar un error')}</button><button className="primary" onClick={()=>report('feature')}>{t('Sugerir una mejora')}</button></div></>}
 </div></div>}
 </div>
});
