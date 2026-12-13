import {forwardRef,useEffect,useImperativeHandle,useRef,useState} from 'react';
import {check,type Update} from '@tauri-apps/plugin-updater';
import {relaunch} from '@tauri-apps/plugin-process';
import {openUrl} from '@tauri-apps/plugin-opener';
import {invoke} from '@tauri-apps/api/core';
import {Coffee,Bug,RefreshCw,X} from 'lucide-react';
import {type Language,translate} from './i18n';
export type SupportHandle={isOpen:()=>boolean};
const enabled=import.meta.env.VITE_UPDATE_CHANNEL==='true';
const repo='DadoDatabase';
type Props={engine?:string;version:string;lang:Language;ready:boolean;busy:boolean;auto:boolean;onAuto:(v:boolean)=>void;beforeInstall:()=>Promise<unknown>};
export const Support=forwardRef<SupportHandle,Props>(function Support({engine,version,lang,ready,busy,auto,onAuto,beforeInstall},ref){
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
 const [kind,setKind]=useState<'bugs'|'feature_requests'|'contacts'>('bugs'),[title,setTitle]=useState(''),[description,setDescription]=useState(''),[email,setEmail]=useState(''),[feedbackStatus,setFeedbackStatus]=useState(''),[sending,setSending]=useState(false);
 async function sendFeedback(){if(sending||!title.trim()||!description.trim()||(kind==='contacts'&&!email.trim()))return;if(email&&!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)){setFeedbackStatus('Invalid email address');return}setSending(true);setFeedbackStatus('');try{await invoke('submit_feedback',{kind,title:title.trim(),description:description.trim(),email:email.trim(),language:lang,engine:engine||''});setFeedbackStatus(lang==='es'?'Enviado correctamente.':'Sent successfully.');setTitle('');setDescription('');setEmail('')}catch(e){setFeedbackStatus(String(e))}finally{setSending(false)}}
 return <div className="support">
 <button className="coffee" title={t('Apoyar el proyecto')} onClick={()=>external('https://github.com/sponsors/LuisSantiago')}><Coffee size={16}/> <span>Buy me a coffee</span></button>
 <button title={t('Errores y sugerencias')} onClick={()=>setModal('feedback')}><Bug size={16}/><span>{t('Errores y sugerencias')}</span></button>
 <button title={t('Buscar actualizaciones')} onClick={()=>look(true)}><RefreshCw size={16} className={working?'spinning':''}/>{pending&&<span className="update-dot"/>}</button>
 {modal&&<div className="overlay support-overlay"><div className="modal"><div className="modal-head"><h2>{t(modal==='updates'?'Buscar actualizaciones':'Errores y sugerencias')}</h2><button disabled={installing} onClick={()=>setModal(null)}><X/></button></div>
 {modal==='updates'?<><p>DadoDatabase {version}{pending?' → '+pending.version:''}</p><p role="status">{t(status)}</p>{pending?.body&&<pre className="release-notes">{pending.body}</pre>}<label className="check"><input type="checkbox" checked={auto} onChange={e=>onAuto(e.target.checked)}/> {t('Comprobar al iniciar')}</label><div className="modal-actions"><span className="spacer"/><button disabled={working||installing} onClick={()=>look(true)}>{t('Buscar actualizaciones')}</button><button disabled={installing} onClick={()=>setModal(null)}>{t('Más tarde')}</button>{pending&&<button className="primary" disabled={busy||working||installing} onClick={install}>{t('Actualizar ahora')}</button>}</div></>:<form className="feedback-form" onSubmit={e=>{e.preventDefault();void sendFeedback()}}><div className="seg">{(['bugs','feature_requests','contacts'] as const).map(k=><button type="button" key={k} className={kind===k?'current':''} onClick={()=>{setKind(k);setFeedbackStatus('')}}>{k==='bugs'?'Bugs':k==='feature_requests'?(lang==='es'?'Nuevas funcionalidades':'Features'):(lang==='es'?'Contacto':'Contact')}</button>)}</div><label>{lang==='es'?'Correo electrónico':'Email'}<input type="email" value={email} onChange={e=>setEmail(e.target.value)} required={kind==='contacts'} maxLength={254}/></label><label>{lang==='es'?'Asunto':'Title'}<input required maxLength={180} value={title} onChange={e=>setTitle(e.target.value)}/></label><label>{lang==='es'?'Mensaje':'Description'}<textarea required maxLength={6000} value={description} onChange={e=>setDescription(e.target.value)}/></label><p className="hint">{lang==='es'?'Al enviar se adjuntan automáticamente versión, sistema operativo, arquitectura, idioma y motor cuando están disponibles. No incluyas contraseñas, SQL ni datos privados.':'Version, OS, architecture, language and engine are included automatically when available. Do not include passwords, SQL or private data.'}</p>{feedbackStatus&&<p role="status">{feedbackStatus}</p>}<button type="submit" className="primary" disabled={sending||import.meta.env.MODE==='demo'}>{sending?'Sending…':lang==='es'?'Enviar':'Send'}</button>{import.meta.env.MODE==='demo'&&<small>Feedback is disabled in the public demo.</small>}</form>}
 </div></div>}
 </div>
});
