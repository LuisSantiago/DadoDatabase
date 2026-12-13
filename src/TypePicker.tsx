import {types} from './ddl';
import type {Engine} from './schema';
import {translate,type Language} from './i18n';
export default function TypePicker({engine,value,onChange,lang,label,serverTypes=[],disabled=false}:{engine:Engine;serverTypes?:string[];value:string;onChange:(s:string)=>void;lang:Language;label?:string;disabled?:boolean}){
 const options=[...new Set([...types[engine],...serverTypes,...(value?[value]:[])])];
 const category=(s:string)=>serverTypes.includes(s)?4:/^(?:TINYINT|SMALLINT|MEDIUMINT|INT|INTEGER|BIGINT|DECIMAL|NUMERIC|REAL|FLOAT|DOUBLE|MONEY|SMALLMONEY|SERIAL|BIGSERIAL|SMALLSERIAL)/i.test(s)?0:/^(?:N?CHAR|N?VARCHAR|CHARACTER|TEXT|TINYTEXT|MEDIUMTEXT|LONGTEXT|NTEXT|STRING|CLOB)/i.test(s)?1:/^(?:DATE|TIME|INTERVAL|YEAR|SMALLDATETIME)/i.test(s)?2:3;
 const groups=['Numéricos','Texto','Fecha y hora','Otros tipos','Tipos del servidor'];
 return <div className="type-picker"><select aria-label={label||translate(lang,'Tipo de columna')} disabled={disabled} value={value} onChange={e=>onChange(e.target.value)}>{groups.map((g,i)=><optgroup key={g} label={translate(lang,g)}>{options.filter(v=>category(v)===i).map(v=><option key={v} value={v}>{v}</option>)}</optgroup>)}</select><input aria-label={translate(lang,'Definición del tipo')} disabled={disabled} value={value} onChange={e=>onChange(e.target.value)} spellCheck={false}/></div>
}
