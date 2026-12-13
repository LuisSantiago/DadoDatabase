export type TransactionInfo={state:'none'|'active'|'uncertain';startedAt:string|null;count:number;pending:{operation:string;sql:string;at:string;affected:number}[];events:{action:string;at:string;statements:number;sql?:string[]}[]};
export type TransactionAction='begin'|'commit'|'rollback'|'acknowledge';
export const emptyTransaction=():TransactionInfo=>({state:'none',startedAt:null,count:0,pending:[],events:[]});

export type ArchivedTransaction={id:string;profileId:string;connection:string;action:string;at:string;statements:number;sql?:string[]};
export function pruneTransactions(rows:ArchivedTransaction[],p:{saveTransactions:boolean;transactionDays:number;transactionSQL:boolean}){if(!p.saveTransactions)return [];const min=p.transactionDays?Date.now()-p.transactionDays*86400000:0;return [...new Map(rows.filter(r=>Date.parse(r.at)>=min).map(r=>[r.id,p.transactionSQL?r:{...r,sql:undefined}])).values()].sort((a,b)=>b.at.localeCompare(a.at)).slice(0,500).map(r=>({...r,sql:r.sql?.slice(0,20).map(s=>s.slice(0,500))}));}
