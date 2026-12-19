import {forwardRef,useImperativeHandle,useRef,useState} from 'react';
import {openUrl} from '@tauri-apps/plugin-opener';
import Feedback from './Feedback';
import {Coffee,Bug,X} from 'lucide-react';
import {type Language,translate} from './i18n';
import {SuiteUpdate,suiteLabels,type SuiteUpdateHandle} from './SuiteUpdate';
export type SupportHandle={isOpen:()=>boolean;openUpdates:()=>void};
type Props={engine?:string;version:string;lang:Language;ready:boolean;busy:boolean;auto:boolean;onAuto:(v:boolean)=>void;showPreload:boolean;onShowPreload:(v:boolean)=>void;beforeInstall:()=>Promise<unknown>};
export const Support=forwardRef<SupportHandle,Props>(function Support({version,lang,ready,auto,onAuto,showPreload,onShowPreload},ref){
 const t=(s:string)=>translate(lang,s);
 const [modal,setModal]=useState(false),[updatesOpen,setUpdatesOpen]=useState(false);
 const updates=useRef<SuiteUpdateHandle>(null);
 const demoPreload=import.meta.env.MODE==='demo'&&new URLSearchParams(location.search).has('preload');
 useImperativeHandle(ref,()=>({isOpen:()=>modal||updatesOpen,openUpdates:()=>updates.current?.openUpdates()}),[modal,updatesOpen]);
 async function external(url:string){try{await openUrl(url)}catch{alert(t('No se pudo abrir el navegador.'))}}
 return <div className="support">
 <button className="coffee" title={t('Apoyar el proyecto')} onClick={()=>external('https://github.com/sponsors/LuisSantiago')}><Coffee size={16}/> <span>{suiteLabels(lang)[2]}</span></button>
 <button title={t('Errores y sugerencias')} onClick={()=>setModal(true)}><Bug size={16}/><span>{t('Errores y sugerencias')}</span></button>
 <SuiteUpdate ref={updates} app="DadoDatabase" lang={lang} version={version} ready={ready&&(import.meta.env.MODE!=='demo'||demoPreload)} auto={auto||demoPreload} onAuto={onAuto} showAtStartup={showPreload} onShowAtStartup={onShowPreload} onDialogOpen={setUpdatesOpen} compact/>
 {modal&&<div className="overlay support-overlay"><div className="modal"><div className="modal-head"><h2>{t('Errores y sugerencias')}</h2><button onClick={()=>setModal(false)}><X/></button></div>
 <Feedback lang={lang}/>
 </div></div>}
 </div>
});
