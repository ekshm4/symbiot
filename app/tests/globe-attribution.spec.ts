import {test,expect} from '@playwright/test';
import {backend,nav} from './backend';
test('globe names the observed app and associated domain for a destination',async({page})=>{
 await backend(page,{'destinations.list':{items:[{ip:'192.0.2.45',times_seen:2,verdict:'watch',domains:['example.test'],programs:[{executable:'/usr/bin/firefox'}],geo:{city:'Kigali',country:'RW'}}]}});
 await page.addInitScript(()=>{const w=window as any;w.isTauri=true;w.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>1,unregisterCallback:()=>{},invoke:async(cmd:string,p:any={})=>{
   if(cmd==='agent_connect')return {agent:{id:'machine',hostname:'backend-host',version:'1'},role:'owner'};
   if(cmd==='agent_rpc'){const r=await fetch('http://127.0.0.1:5184/rpc',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({method:p.method,params:p.params})}).then(r=>r.json());if(r.error)throw r.error;return r.result}
   if(cmd.startsWith('plugin:event|'))return 1;return null;
  }};});
 await page.goto('/');await nav(page,'Globe');
 await expect(page.getByText('Observed app: firefox')).toBeVisible();
 await expect(page.getByText('Associated website/domain: example.test')).toBeVisible();
 await expect(page.getByText('the exact browser tab is not observed.',{exact:false})).toBeVisible();
});
