import type {Engine} from './schema.ts';
export type QueryPage={source:string;offset:number;size:number;total?:number};
export function pageSize(value:number,fallback=50){return Number.isFinite(value)?Math.max(1,Math.min(1000,Math.floor(value))):fallback}
export function lastOffset(total:number,size:number){return Math.max(0,Math.ceil(total/pageSize(size))-1)*pageSize(size)}
// Deliberately narrow grammar: plain single-table SELECTs, identifiers, optional
// simple comparisons, and ORDER BY. No functions, CTEs, locks, comments,
// batches, existing limits, INTO, variables, or side-effecting expressions.
// Queries outside the grammar execute exactly as originally written.
const ident='(?:[A-Za-z_][A-Za-z0-9_]*|"[^"\\r\\n]+"|\x60[^\x60\\r\\n]+\x60|\\[[^\\]\\r\\n]+\\])';
const col=ident+'(?:\\.'+ident+'){0,2}';
const value="(?:-?\\d+(?:\\.\\d+)?|'[A-Za-z0-9 _.-]*'|NULL|TRUE|FALSE)";
const predicate=col+'\\s*(?:(?:=|<>|!=|<=|>=|<|>)\\s*'+value+'|IS\\s+(?:NOT\\s+)?NULL)';
const order=col+'(?:\\s+(?:ASC|DESC))?';
const simple=new RegExp('^SELECT\\s+(?:\\*|'+col+'(?:\\s*,\\s*'+col+')*)\\s+FROM\\s+'+col+'(?:\\s+WHERE\\s+'+predicate+'(?:\\s+(?:AND|OR)\\s+'+predicate+')*)?(\\s+ORDER\\s+BY\\s+'+order+'(?:\\s*,\\s*'+order+')*)?
export function pageableSelect(sql:string):string|null{
 const source=sql.trim().replace(/;$/,'').trim();
 if(/[;\\#@]|\x00|--|\/\*|\*\//.test(source)||!simple.test(source))return null;
 return source;
}
export function queryPageSql(source:string,e:Engine,offset:number,size:number){
 if(pageableSelect(source)!==source)throw Error('SQL cannot be safely paginated.');
 const n=pageSize(size)+1,o=Math.max(0,Math.floor(offset));
 if(!Number.isSafeInteger(o))throw Error('Invalid page offset');
 if(e==='mssql')return source+(/\bORDER\s+BY\b/i.test(source)?'':' ORDER BY (SELECT NULL)')+' OFFSET '+o+' ROWS FETCH NEXT '+n+' ROWS ONLY;';
 if(e==='athena')return source+(o?' OFFSET '+o+' ROWS':'')+' LIMIT '+n+';';
 return source+' LIMIT '+n+' OFFSET '+o+';';
}
export function queryCountSql(source:string){if(pageableSelect(source)!==source)throw Error('SQL cannot be safely counted.');return 'SELECT COUNT(*) AS dado_total FROM ('+source.slice(0,source.length-(simple.exec(source)?.[1]?.length||0))+') AS dado_count;'}
export function countValue(value:string|null|undefined){if(!value||!/^\d+$/.test(value))return undefined;const n=Number(value);return Number.isSafeInteger(n)?n:undefined}
,'i');
export function pageableSelect(sql:string):string|null{
 const source=sql.trim().replace(/;$/,'').trim();
 if(/[;\\#@]|\x00|--|\/\*|\*\//.test(source)||!simple.test(source))return null;
 return source;
}
export function queryPageSql(source:string,e:Engine,offset:number,size:number){
 if(pageableSelect(source)!==source)throw Error('SQL cannot be safely paginated.');
 const n=pageSize(size)+1,o=Math.max(0,Math.floor(offset));
 if(!Number.isSafeInteger(o))throw Error('Invalid page offset');
 if(e==='mssql')return source+(/\bORDER\s+BY\b/i.test(source)?'':' ORDER BY (SELECT NULL)')+' OFFSET '+o+' ROWS FETCH NEXT '+n+' ROWS ONLY;';
 if(e==='athena')return source+(o?' OFFSET '+o+' ROWS':'')+' LIMIT '+n+';';
 return source+' LIMIT '+n+' OFFSET '+o+';';
}
export function queryCountSql(source:string){if(pageableSelect(source)!==source)throw Error('SQL cannot be safely counted.');return 'SELECT COUNT(*) AS dado_total FROM ('+source.replace(/\s+ORDER\s+BY\s+[\s\S]+$/i,'')+') AS dado_count;'}
export function countValue(value:string|null|undefined){if(!value||!/^\d+$/.test(value))return undefined;const n=Number(value);return Number.isSafeInteger(n)?n:undefined}
