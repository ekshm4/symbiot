import {test,expect} from '@playwright/test';
import {backend,nav} from './backend';

test('current Rules page shows replay matches and unavailable named lists',async({page})=>{
 await backend(page,{'rules.replay':{
  run_id:'sha256:fixture',event_count:2,active_rule_count:3,evaluated_rule_count:1,
  list_rule_count:2,list_evaluation:'unavailable',generated_alert_count:1,
  alerts:[{id:'replay-1',rule_id:'plain.match',what:'Review curl'}],
  input_truncated:false,output_truncated:false,content_matches:{available:false}
 }});
 await page.addInitScript(()=>{const w=window as any;w.isTauri=true;w.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>1,unregisterCallback:()=>{},invoke:async(cmd:string,p:any={})=>{
  if(cmd==='agent_connect')return {agent:{id:'machine',hostname:'backend-host',version:'1'},role:'owner'};
  if(cmd==='agent_rpc'){const r=await fetch('http://127.0.0.1:5184/rpc',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({method:p.method,params:p.params})}).then(r=>r.json());if(r.error)throw r.error;return r.result}
  if(cmd.startsWith('plugin:event|'))return 1;return null;
 }};});
 await page.goto('/');await nav(page,'Rules');
 await page.getByRole('button',{name:'Replay recent events'}).click();
 await expect(page.getByText('Replay checked 1 rules against 2 retained events and found 1 alert matches.',{exact:false})).toBeVisible();
 await expect(page.getByText('2 named-list rules could not be evaluated',{exact:false})).toBeVisible();
 await expect(page.getByText('plain.match: Review curl',{exact:false})).toBeVisible();
});
