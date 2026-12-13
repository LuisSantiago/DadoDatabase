import {type ColumnInfo,type Catalog,same} from './schema';
import {translate,type Language} from './i18n';
export default function ColumnMarks({column:c,catalog,lang}:{column:ColumnInfo;catalog?:Catalog;lang:Language}){
 const flags:{id:string;title:string}[]=[];
 if(c.pk)flags.push({id:'PK',title:'Clave primaria'});
 if(catalog?.relations.some(f=>same(f.from,c.table)&&f.parts.some(x=>x.from===c.name)))flags.push({id:'FK',title:'Clave foránea'});
 if(c.unique)flags.push({id:'UQ',title:'Valor único'});
 if(c.indexed)flags.push({id:'IDX',title:'Indexada'});
 if(c.identity)flags.push({id:'AI',title:'Autoincremento / identidad'});
 if(!c.nullable)flags.push({id:'NN',title:'No admite NULL'});
 if(c.generated)flags.push({id:'GEN',title:'Columna generada'});
 return <span className="column-marks">{flags.map(f=><span key={f.id} className={'column-mark mark-'+f.id.toLowerCase()} title={translate(lang,f.title)}>{f.id}</span>)}</span>
}
