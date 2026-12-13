import {type Engine,type TableRef,type Cell,literal,qualified,quote} from './schema.ts';
export function saveFile(name:string,data:string,type='text/plain;charset=utf-8'){const url=URL.createObjectURL(new Blob([data],{type}));const a=document.createElement('a');a.href=url;a.download=name.replace(/[\\/:*?"<>|]/g,'_');a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);}
export function insertRows(t:TableRef,e:Engine,columns:string[],rows:Cell[][]){
 if(!columns.length||new Set(columns).size!==columns.length||columns.some(c=>!c))throw Error('Missing or duplicate column names.');
 return rows.map(row=>{if(row.length!==columns.length)throw Error('Invalid row width.');if(row.some(v=>v!==null&&(/^\[tipo no representado:/.test(v)||/^0x[0-9a-f]+…?$/i.test(v))))throw Error('Binary or unsupported values detected. Use a native backup tool.');return 'INSERT INTO '+qualified(t,e)+' ('+columns.map(c=>quote(c,e)).join(', ')+') VALUES ('+row.map(v=>literal(v,e)).join(', ')+');';});
}
export function parseCSV(raw:string):string[][]{
 const s=raw.replace(/^\uFEFF/,'');let rows:string[][]=[],row:string[]=[],field='',quoted=false,afterQuote=false;
 const push=()=>{row.push(field);field='';afterQuote=false;};
 for(let i=0;i<s.length;i++){const c=s[i];if(quoted){if(c==='"'){if(s[i+1]==='"'){field+='"';i++;}else{quoted=false;afterQuote=true;}}else field+=c;continue;}if(c==='"'&&!field&&!afterQuote){quoted=true;continue;}if(c===','){push();continue;}if(c==='\r'||c==='\n'){if(c==='\r'&&s[i+1]==='\n')i++;push();rows.push(row);row=[];continue;}if(afterQuote||c==='"')throw Error('Invalid CSV quotation.');field+=c;}
 if(quoted)throw Error('Unclosed CSV quote.');if(field||row.length||afterQuote){push();rows.push(row);}if(rows.length<2||rows.some(r=>r.length!==rows[0].length))throw Error('CSV needs a header and rows of equal width.');return rows;
}
export function splitBasicSQL(raw:string,engine:Engine):string[]{
 const s=raw.replace(/^\uFEFF/,'');let parts:string[]=[],start=0,q='',line=false,block=false;
 if(/\b(?:DELIMITER|GO)\s*(?:\r?\n|$)/im.test(s)||/\$\w*\$/.test(s)||/\bCREATE\s+(?:OR\s+REPLACE\s+)?(?:TRIGGER|PROCEDURE|FUNCTION)\b/i.test(s))throw Error('Advanced SQL scripts require a native database tool.');
 const meaningful=(x:string)=>x.replace(/--[^\n]*|\/\*[\s\S]*?\*\//g,'').trim();
 for(let i=0;i<s.length;i++){const c=s[i],next=s[i+1];if(line){if(c==='\n')line=false;continue}if(block){if(c==='*'&&next==='/'){block=false;i++;}continue}if(q){if(c==='\\'&&(engine==='mysql'||engine==='mariadb'||engine==='postgres'))throw Error('Backslash escapes need a native import tool.');if(c===q){if(next===q){i++;continue;}q='';}continue}if(c==='-'&&next==='-'){line=true;i++;continue}if(c==='/'&&next==='*'){if(s[i+2]==='!')throw Error('Executable comments need a native database tool.');block=true;i++;continue;}if(c==='#'&&(engine==='mysql'||engine==='mariadb')){line=true;continue}if(c==="'"||c==='"'||c==='\x60'||(c==='['&&engine==='mssql')){q=c==='['?']':c;continue;}if(c===';'){const part=s.slice(start,i).trim();if(meaningful(part))parts.push(part+';');start=i+1;}}
 if(q||block)throw Error('Unclosed SQL quote or comment.');const tail=s.slice(start).trim();if(meaningful(tail))parts.push(tail+';');if(!parts.length)throw Error('No SQL statements found.');if(parts.some(p=>/^(?:BEGIN|START TRANSACTION|COMMIT|ROLLBACK|SAVEPOINT|RELEASE|SET\s+AUTOCOMMIT)\b/i.test(meaningful(p))))throw Error('Basic import does not accept manual transaction controls. Use the SQL editor or a native restore tool.');return parts;
}
