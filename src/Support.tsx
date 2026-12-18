import {forwardRef,useImperativeHandle,useRef,useState} from 'react';
import {openUrl} from '@tauri-apps/plugin-opener';
import {invoke} from '@tauri-apps/api/core';
import {Coffee,Bug,X} from 'lucide-react';
import {type Language,translate} from './i18n';
import {SuiteUpdate,suiteLabels,type SuiteUpdateHandle} from './SuiteUpdate';
export type SupportHandle={isOpen:()=>boolean;openUpdates:()=>void};
type Props={engine?:string;version:string;lang:Language;ready:boolean;busy:boolean;auto:boolean;onAuto:(v:boolean)=>void;showPreload:boolean;onShowPreload:(v:boolean)=>void;beforeInstall:()=>Promise<unknown>};
export const Support=forwardRef<SupportHandle,Props>(function Support({engine,version,lang,ready,auto,onAuto,showPreload,onShowPreload},ref){
 const t=(s:string)=>translate(lang,s);
 const [modal,setModal]=useState(false),[updatesOpen,setUpdatesOpen]=useState(false);
 const updates=useRef<SuiteUpdateHandle>(null);
 const demoPreload=import.meta.env.MODE==='demo'&&new URLSearchParams(location.search).has('preload');
 useImperativeHandle(ref,()=>({isOpen:()=>modal||updatesOpen,openUpdates:()=>updates.current?.openUpdates()}),[modal,updatesOpen]);
 async function external(url:string){try{await openUrl(url)}catch{alert(t('No se pudo abrir el navegador.'))}}
 const [kind,setKind]=useState<'bugs'|'feature_requests'|'contacts'>('bugs'),[title,setTitle]=useState(''),[description,setDescription]=useState(''),[email,setEmail]=useState(''),[feedbackStatus,setFeedbackStatus]=useState(''),[sending,setSending]=useState(false);
 async function sendFeedback(){if(sending||!title.trim()||!description.trim()||(kind==='contacts'&&!email.trim()))return;if(email&&!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)){setFeedbackStatus('Invalid email address');return}setSending(true);setFeedbackStatus('');try{await invoke('submit_feedback',{kind,title:title.trim(),description:description.trim(),email:email.trim(),language:lang,engine:engine||''});setFeedbackStatus(lang==='es'?'Enviado correctamente.':'Sent successfully.');setTitle('');setDescription('');setEmail('')}catch(e){setFeedbackStatus(String(e))}finally{setSending(false)}}
 return <div className="support">
 <button className="coffee" title={t('Apoyar el proyecto')} onClick={()=>external('https://github.com/sponsors/LuisSantiago')}><Coffee size={16}/> <span>{suiteLabels(lang)[2]}</span></button>
 <button title={t('Errores y sugerencias')} onClick={()=>setModal(true)}><Bug size={16}/><span>{t('Errores y sugerencias')}</span></button>
 <SuiteUpdate ref={updates} app="DadoDatabase" lang={lang} version={version} ready={ready&&(import.meta.env.MODE!=='demo'||demoPreload)} auto={auto||demoPreload} onAuto={onAuto} showAtStartup={showPreload} onShowAtStartup={onShowPreload} onDialogOpen={setUpdatesOpen} compact/>
 {modal&&<div className="overlay support-overlay"><div className="modal"><div className="modal-head"><h2>{t('Errores y sugerencias')}</h2><button onClick={()=>setModal(false)}><X/></button></div>
 <form className="feedback-form" onSubmit={e=>{e.preventDefault();void sendFeedback()}}><div className="seg">{(['bugs','feature_requests','contacts'] as const).map(k=><button type="button" key={k} className={kind===k?'current':''} onClick={()=>{setKind(k);setFeedbackStatus('')}}>{k==='bugs'?'Bugs':k==='feature_requests'?(lang==='es'?'Nuevas funcionalidades':'Features'):(lang==='es'?'Contacto':'Contact')}</button>)}</div><label>{lang==='es'?'Correo electrónico':'Email'}<input type="email" value={email} onChange={e=>setEmail(e.target.value)} required={kind==='contacts'} maxLength={254}/></label><label>{lang==='es'?'Asunto':'Title'}<input required maxLength={180} value={title} onChange={e=>setTitle(e.target.value)}/></label><label>{lang==='es'?'Mensaje':'Description'}<textarea required maxLength={6000} value={description} onChange={e=>setDescription(e.target.value)}/></label><p className="hint">{lang==='es'?'Al enviar se adjuntan automáticamente versión, sistema operativo, arquitectura, idioma y motor cuando están disponibles. No incluyas contraseñas, SQL ni datos privados.':'Version, OS, architecture, language and engine are included automatically when available. Do not include passwords, SQL or private data.'}</p>{feedbackStatus&&<p role="status">{feedbackStatus}</p>}<button type="submit" className="primary" disabled={sending||import.meta.env.MODE==='demo'}>{sending?'Sending…':lang==='es'?'Enviar':'Send'}</button>{import.meta.env.MODE==='demo'&&<small>Feedback is disabled in the public demo.</small>}</form>
 </div></div>}
 </div>
});
