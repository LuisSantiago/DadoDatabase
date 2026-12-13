import {invoke} from '@tauri-apps/api/core';
import {saveFile as browserSave} from './transfer';
export async function saveExport(name:string,data:string,type='text/plain;charset=utf-8'):Promise<boolean>{
 const filename=name.replace(/[\\/:*?"<>|\x00-\x1f]/g,'_').slice(0,180)||'export.txt';
 if(import.meta.env.MODE==='demo'){browserSave(filename,data,type);return true}
 const extension=filename.split('.').at(-1)?.toLowerCase()||'txt';
 return await invoke<boolean>('save_export',{name:filename,extension,data});
}
