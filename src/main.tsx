import React from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import {loader} from '@monaco-editor/react';
import * as monaco from 'monaco-editor';
import EditorWorker from 'monaco-editor/esm/vs/editor/editor.worker?worker';
import App from './App';
import './style.css';
(self as any).MonacoEnvironment={getWorker:()=>new EditorWorker()};
loader.config({monaco});
function Boot(){React.useEffect(()=>{void invoke('frontend_ready').catch(()=>{})},[]);return <App/>}
createRoot(document.getElementById('root')!).render(<Boot/>);
