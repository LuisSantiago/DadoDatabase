export type TransactionInfo={state:'none'|'active'|'uncertain';startedAt:string|null;count:number;pending:{operation:string;sql:string;at:string;affected:number}[];events:{action:string;at:string;statements:number}[]};
export type TransactionAction='begin'|'commit'|'rollback'|'acknowledge';
export const emptyTransaction=():TransactionInfo=>({state:'none',startedAt:null,count:0,pending:[],events:[]});
