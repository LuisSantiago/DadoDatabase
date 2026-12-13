import type {Engine} from './schema.ts';
export type Statement={sql:string;start:number;end:number};
// Preserve quotes, comments, PostgreSQL dollar strings and bracket identifiers.
export function statements(source:string,engine:Engine):Statement[]{
 const out:Statement[]=[];let start=0,q='',block=0,line=false;
 const push=(end:number)=>{const raw=source.slice(start,end);if(raw.trim()&&raw.replace(/--[^\n]*|\/\*[\s\S]*?\*\//g,'').trim())out.push({sql:raw.trim(),start,end});start=end};
 for(let i=0;i<source.length;i++){const c=source[i],n=source[i+1];
 if(line){if(c==='\n')line=false;continue}
 if(block){if(c==='/'&&n==='*'&&engine==='postgres'){block++;i++}else if(c==='*'&&n==='/'){block--;i++}continue}
 if(q){if(q.startsWith('$')){if(source.startsWith(q,i)){i+=q.length-1;q=''}continue}if(c==='\\'&&(engine==='mysql'||engine==='mariadb'||engine==='postgres')){i++;continue}if(c===q){if(n===q){i++;continue}q=''}continue}
 if(c==='-'&&n==='-'){line=true;i++;continue}if(c==='#'&&(engine==='mysql'||engine==='mariadb')){line=true;continue}if(c==='/'&&n==='*'){block=1;i++;continue}
 if(c==='$'&&engine==='postgres'){const tag=source.slice(i).match(/^\$(?:[a-zA-Z_]\w*)?\$/)?.[0];if(tag){q=tag;i+=tag.length-1;continue}}
 if(c==="'"||c==='"'||c==='\x60'||(c==='['&&engine==='mssql')){q=c==='['?']':c;continue}
 if(c===';')push(i+1);
 }
 if(q||block)throw Error('Unclosed SQL quote or comment.');push(source.length);return out;
}
export function currentStatement(source:string,offset:number,engine:Engine){const all=statements(source,engine);return all.find(s=>offset>=s.start&&offset<s.end)?.sql||all.at(-1)?.sql||''}
export function scriptStatements(source:string,engine:Engine){if(/^\s*(?:DELIMITER|GO)\b/im.test(source)||/\bCREATE\s+(?:OR\s+(?:REPLACE|ALTER)\s+)?(?:TRIGGER|PROCEDURE|FUNCTION)\b/i.test(source))throw Error('Procedural scripts and custom batch delimiters require native tools or individual execution.');return statements(source,engine)}
