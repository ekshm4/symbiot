import {test,expect} from '@playwright/test';
import {backend,nav} from './backend';
test('saved SSH machines require an explicit connection and keep terminal commands on this PC',async({page})=>{
 const b=await backend(page,{'terminal.history':{uid:1000,items:[]}});
 await page.addInitScript(()=>{
  const w=window as any;w.isTauri=true;let generation=0,capture='capturing',next=0;
  const callbacks=new Map<number,any>(),listeners=new Map<number,{event:string;handler:number}>();
  w.__machineMock={connections:[],rpcs:[],setCapture:(next:string)=>capture=next,emit:(event:string,payload:unknown)=>{for(const[id,listener]of listeners)if(listener.event===event)callbacks.get(listener.handler)?.({id,event,payload})}};
  w.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(_event:string,id:number)=>{const listener=listeners.get(id);if(listener)callbacks.delete(listener.handler);listeners.delete(id)}};
  w.__TAURI_INTERNALS__={transformCallback:(callback:any)=>{const id=++next;callbacks.set(id,callback);return id},unregisterCallback:(id:number)=>callbacks.delete(id),metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},invoke:async(cmd:string,p:any={})=>{
   if(cmd==='agent_connect'){w.__machineMock.connections.push(p);generation++;return {agent:{id:p.ssh?'office-agent':'local-agent',hostname:p.ssh?'office-pc':'this-pc',version:'1'},role:'owner',connection:{id:'connection-'+generation,kind:p.ssh?'ssh':'local',address:p.ssh?'owner@office':'This PC'}}}
   if(cmd==='agent_rpc'){w.__machineMock.rpcs.push(p);if(p.connectionId!=='connection-'+generation)throw {code:'STALE_CONNECTION',message:'Wrong machine'};return fetch('http://127.0.0.1:5184/rpc',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({method:p.method,params:p.params})}).then(r=>r.json()).then(r=>{if(r.error)throw r.error;return p.method==='system.status'?{...r.result,capture}:r.result})}
   if(cmd==='plugin:event|listen'){const id=++next;listeners.set(id,{event:p.event,handler:p.handler});return id}
   if(cmd==='plugin:event|unlisten'){listeners.delete(p.eventId);return null}
   if(cmd==='term_open')return {id:'local-terminal',cwd:'/workspace',ready:true,alive:true,active:null};
   if(cmd==='term_poll')return {session:{id:'local-terminal',ready:true,alive:true},items:[],gap:false};
   return null;
  }};
 });
 await page.goto('/');await page.getByRole('banner').waitFor();await page.keyboard.press('Control+,');await page.getByText('Add a computer',{exact:true}).click();
 await page.getByRole('textbox',{name:'Machine name',exact:true}).fill('Office PC');await page.getByRole('textbox',{name:'Machine hostname'}).fill('192.0.2.66');await page.getByRole('textbox',{name:'SSH account',exact:true}).fill('owner');
 await page.getByRole('button',{name:'Save computer',exact:true}).click();
 expect(await page.evaluate(()=>(window as any).__machineMock.connections.length)).toBe(1);
 await page.getByRole('button',{name:'Connect to Office PC',exact:true}).click();
 await expect(page.getByRole('banner')).toContainText('Office PC · office-pc');
 await page.evaluate(()=>(window as any).__machineMock.emit('symbiot://status',{connection_id:'connection-1',capture:'paused'}));
 await expect(page.getByText('Capture is paused. Nothing new is being recorded.',{exact:true})).toHaveCount(0);
 await page.evaluate(()=>{const mock=(window as any).__machineMock;mock.setCapture('paused');mock.emit('symbiot://status',{connection_id:'connection-2',capture:'paused'})});
 await expect(page.getByText('Capture is paused. Nothing new is being recorded.',{exact:true})).toBeVisible();
 await page.evaluate(()=>{const mock=(window as any).__machineMock;mock.setCapture('capturing');mock.emit('symbiot://status',{connection_id:'connection-2',capture:'capturing'})});
 await expect(page.getByText('Capture is paused. Nothing new is being recorded.',{exact:true})).toHaveCount(0);

 await nav(page,'Terminal');await expect(page.getByRole('textbox',{name:'Terminal command'})).toBeDisabled();await expect(page.locator('.terminal-notice')).toContainText('Select This PC');
 expect(b.requests.some(r=>r.method==='terminal.run'||r.method==='actions.confirm')).toBe(false);
 const connects=await page.evaluate(()=>(window as any).__machineMock.connections);expect(connects[1].ssh).toEqual({host:'192.0.2.66',user:'owner',port:22});
 await page.screenshot({path:test.info().outputPath('remote-machine-terminal.png')});
 await page.getByRole('banner').getByRole('button').filter({hasText:'Office PC · office-pc'}).click();await page.getByRole('button',{name:'This PC',exact:false}).first().click();await expect(page.getByRole('banner')).toContainText('this-pc');await expect(page.getByRole('textbox',{name:'Terminal command'})).toBeEnabled();
});
