import React from 'react';
import {createRoot} from 'react-dom/client';
import {loader} from '@monaco-editor/react';
import * as monaco from 'monaco-editor';
import EditorWorker from 'monaco-editor/esm/vs/editor/editor.worker?worker';
import App from './App';
import './style.css';
(self as any).MonacoEnvironment={getWorker:()=>new EditorWorker()};
loader.config({monaco});
class StartupBoundary extends React.Component<React.PropsWithChildren,{failed:boolean}> {
 state={failed:false};
 static getDerivedStateFromError(){return {failed:true}}
 render(){return this.state.failed?<main style={{padding:30,fontFamily:'system-ui'}}><h1>DadoDatabase could not start</h1><p>Restart the app. If the problem persists, report it on GitHub with your app version and operating system. Do not include passwords or database contents.</p><button onClick={()=>location.reload()}>Reload</button></main>:this.props.children}
}
async function start(){
 const root=createRoot(document.getElementById('root')!);
 try {
   if(import.meta.env.MODE==='demo'){const {installDemoBridge}=await import('./demo');await installDemoBridge();}
   root.render(<StartupBoundary><App/></StartupBoundary>);
 }catch{root.render(<main style={{padding:30,fontFamily:'system-ui'}}><h1>Could not initialize the demo</h1><p>Reload the page and try again.</p></main>)}
}
void start();
