export type Preferences={idleSeconds:number;connectTimeout:number;queryTimeout:number;autoReconnect:boolean;rowLimit:number;pageSize:number;fontSize:number;wordWrap:boolean;lineNumbers:boolean;saveHistory:boolean;historyLimit:number;readOnlyDefault:boolean};
export const defaults:Preferences={idleSeconds:120,connectTimeout:20,queryTimeout:60,autoReconnect:true,rowLimit:1000,pageSize:100,fontSize:14,wordWrap:true,lineNumbers:true,saveHistory:true,historyLimit:100,readOnlyDefault:true};
const bounded=(v:unknown,d:number,min:number,max:number)=>typeof v==='number'&&Number.isFinite(v)?Math.max(min,Math.min(max,Math.floor(v))):d;
export function normalizeSettings(raw?:Partial<Preferences>):Preferences{
 const p=raw||{},limit=bounded(p.rowLimit,1000,100,20000);
 return {idleSeconds:bounded(p.idleSeconds,120,0,86400),connectTimeout:bounded(p.connectTimeout,20,1,120),queryTimeout:bounded(p.queryTimeout,60,1,3600),autoReconnect:p.autoReconnect!==false,rowLimit:limit,pageSize:bounded(p.pageSize,100,10,Math.min(1000,limit)),fontSize:bounded(p.fontSize,14,10,28),wordWrap:p.wordWrap!==false,lineNumbers:p.lineNumbers!==false,saveHistory:p.saveHistory!==false,historyLimit:bounded(p.historyLimit,100,10,1000),readOnlyDefault:p.readOnlyDefault!==false};
}
