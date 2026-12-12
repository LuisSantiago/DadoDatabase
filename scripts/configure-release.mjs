import {readFileSync,writeFileSync} from 'node:fs';
const {PUBLIC_KEY,RELEASE_TOKEN,SIGNING_KEY}=process.env;
if(!PUBLIC_KEY?.trim()||!RELEASE_TOKEN?.trim()||!SIGNING_KEY?.trim())throw Error('Configure public key and release/signing secrets before publishing.');
const path='src-tauri/tauri.conf.json',config=JSON.parse(readFileSync(path,'utf8'));
config.bundle.createUpdaterArtifacts=true;
config.plugins={...config.plugins,updater:{pubkey:PUBLIC_KEY.trim(),endpoints:['https://github.com/LuisSantiago/DadoDatabase/releases/latest/download/latest.json']}};
writeFileSync(path,JSON.stringify(config,null,2));
