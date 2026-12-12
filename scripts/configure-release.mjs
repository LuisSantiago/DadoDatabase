import {readFileSync,writeFileSync} from 'node:fs';
const {PUBLIC_KEY,SIGNING_KEY}=process.env;
if(!PUBLIC_KEY?.trim()||!SIGNING_KEY?.trim())throw Error('Configure public key and signing secrets before publishing.');
const path='src-tauri/tauri.conf.json',config=JSON.parse(readFileSync(path,'utf8'));
config.bundle.createUpdaterArtifacts=true;
config.plugins={...config.plugins,updater:{pubkey:PUBLIC_KEY.trim(),endpoints:['https://github.com/LuisSantiago/DadoDatabase/releases/latest/download/latest.json']}};
writeFileSync(path,JSON.stringify(config,null,2));
