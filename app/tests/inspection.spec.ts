import {test,expect} from '@playwright/test';
import {backend,nav} from './backend';

test('inspection separates observed traffic from opt-in proxy captures',async({page})=>{
 await backend(page,{
  'destinations.list':{items:[{ip:'192.0.2.45',first_seen:'2026-10-22T10:00:00Z',last_seen:'2026-10-22T10:01:00Z',times_seen:3,bytes:{out:100,in:200},verdict:'watch',domains:['example.test'],programs:[{executable:'/usr/bin/firefox'}],geo:{city:'Kigali',country:'RW'}}]},
  'traffic.status':{running:true,address:'127.0.0.1:45678',scope:'Explicit proxy'},
  'traffic.requests':{items:[{id:'req-1',time:'2026-10-22T10:02:00Z',method:'GET',host:'example.test',path:'/index',status:200,tls:false,headers:[],changes:[],duration_ms:12}]}
 });
 await page.addInitScript(()=>{const w=window as any;w.isTauri=true;w.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>1,unregisterCallback:()=>{},invoke:async(cmd:string,p:any={})=>{
  if(cmd==='agent_connect')return {agent:{id:'machine',hostname:'backend-host',version:'1'},role:'owner'};
  if(cmd==='agent_rpc'){const r=await fetch('http://127.0.0.1:5184/rpc',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({method:p.method,params:p.params})}).then(r=>r.json());if(r.error)throw r.error;return r.result}
  if(cmd.startsWith('plugin:event|'))return 1;return null;
 }};});
 await page.goto('/');await nav(page,'Deep inspection');
 await expect(page.getByText('firefox',{exact:true}).first()).toBeVisible();
 await expect(page.getByText('example.test',{exact:true}).first()).toBeVisible();
 await expect(page.getByText('Observed destinations: 1; identified apps: 1; domains: 1; marked for review: 1',{exact:false})).toBeVisible();
 await page.getByRole('tab',{name:'Proxy HTTP'}).click();
 await expect(page.getByText('Listening on http://127.0.0.1:45678',{exact:false})).toBeVisible();
 await expect(page.getByText('GET',{exact:true}).first()).toBeVisible();
 await page.getByRole('tab',{name:'TLS tunnels'}).click();
 await expect(page.getByText('keep the app or browser on this Agent machine configured with proxy 127.0.0.1:45678',{exact:false})).toBeVisible();
});
