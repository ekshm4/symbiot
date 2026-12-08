import {test,expect,type Page} from '@playwright/test';
import {backend,nav} from './backend';
async function desktop(page:Page){
 await page.addInitScript(()=>{
  const w=window as any;w.isTauri=true;let seq=0;const items:any[]=[];const session:any={id:'native-session',cwd:'/observed/workspace',ready:true,alive:true,active:null};
  const mock=w.__ptyMock={runs:[]as any[],inputs:[]as string[],resizes:[]as any[],opens:0};
  const coding=w.__codingMock={opens:0,reads:[]as string[],proposals:[]as any[],applies:[]as string[],undos:[]as string[]};
  function output(data:string){items.push({seq:++seq,kind:'output',data:[...new TextEncoder().encode(data)]})}
  function draw(){output('\x1b[2J\x1b[H\x1b[38;2;240;180;80mInteractive monitor\r\n\x1b[31mPalette check\r\n\x1b[0mPress q to quit')}
  w.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>1,unregisterCallback:()=>{},invoke:async(cmd:string,p:any={})=>{
   if(cmd==='agent_connect')return {agent:{id:'machine',hostname:'backend-host',version:'1'},role:'owner'};
   if(cmd==='agent_rpc'){const r=await fetch('http://127.0.0.1:5184/rpc',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({method:p.method,params:p.params})}).then(r=>r.json());if(r.error)throw r.error;return r.result}
   if(cmd==='endpoint_request')return fetch(p.request.baseUrl+'/api/chat',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(p.request.body)}).then(r=>r.json());
   if(cmd==='coding_open'){coding.opens++;return {id:'ws-1',root:p.path,name:'workspace',isGit:true,sandboxReady:true,sandboxNote:''}}
   if(cmd==='coding_read_file'){coding.reads.push(p.path);return 'export const answer = 1;\n'}
   if(cmd==='coding_propose'){coding.proposals.push(p);return {id:'cs-1',task_id:p.taskId,edits:p.edits,state:'proposed',checkpoint_id:''}}
   if(cmd==='coding_apply'){coding.applies.push(p.changeSetId);return {applied:['src/index.ts'],checkpoint:'cp-1',state:'applied'}}
   if(cmd==='coding_undo_warning')return 'This will put src/index.ts back.';
   if(cmd==='coding_undo'){coding.undos.push(p.changeSetId);return {restored:['src/index.ts'],state:'reverted'}}
   if(cmd==='term_open'){mock.opens++;if(!session.alive){session.id='native-session-'+mock.opens;session.alive=true;session.ready=true;session.active=null;items.length=0;}return {...session}}
   if(cmd==='term_poll')return {session:{...session},items:items.filter(e=>e.seq>p.after),gap:false};
   if(cmd==='term_run'){mock.runs.push(p);session.active={id:'active-1',command:p.input};session.ready=false;output('\x1b[?1049h\x1b]11;rgb:14/25/36\x07\x1b]10;rgb:dd/ee/ff\x07\x1b]4;1;rgb:ab/cd/ef\x07');draw();return {command_id:'active-1'}}
   if(cmd==='term_resize'){mock.resizes.push(p);if(session.active)draw();return}
   if(cmd==='term_input'){mock.inputs.push(p.data);if(p.data==='q'||p.data==='\u0003'){output('\x1b[?1049l');session.active=null;session.ready=true;items.push({seq:++seq,kind:'end',exit_code:0})}return}
   if(cmd==='term_close'){session.active=null;session.ready=false;session.alive=false;return}
   if(cmd.startsWith('plugin:event|'))return 1;
   return null;
  }};
 });
}
test('interactive programs receive keys, resize, survive page navigation, and return the composer on exit',async({page})=>{
 const b=await backend(page,{'terminal.history':{uid:1000,cwd:'/observed/workspace',items:[]}});await desktop(page);await page.goto('/');await nav(page,'Terminal');const command=page.getByRole('textbox',{name:'Terminal command'});await command.fill('htop');await command.press('Enter');
 const live=page.getByLabel('Interactive terminal');await expect(live).toBeVisible();await expect(command).toHaveCount(0);await expect(live).toContainText('Interactive monitor');await expect.poll(()=>page.evaluate(()=>(window as any).__ptyMock.resizes.length)).toBeGreaterThan(0);
 await expect(page.locator('.tui')).toHaveAttribute('data-fullscreen','true');
 const main=page.locator('main');const bounds=await main.boundingBox(),screen=await live.boundingBox();expect(bounds).toBeTruthy();expect(screen).toBeTruthy();for(const field of ['x','y','width','height']as const)expect(Math.abs(bounds![field]-screen![field])).toBeLessThan(2);await expect(page.getByRole('banner')).toBeVisible();await expect(page.locator('nav')).toBeVisible();await expect(page.locator('.tui-head')).toBeHidden();await expect(page.locator('.tui-composer-wrap')).toBeHidden();
 const themedText=live.locator('.xterm-rows span').filter({hasText:'Interactive monitor'}).first(),palette=live.locator('.xterm-rows span').filter({hasText:'Palette check'}).first();await expect(themedText).toHaveCSS('color','rgb(240, 180, 80)');await expect(palette).toHaveCSS('color','rgb(171, 205, 239)');await expect(live.locator('.native-pty-screen')).toHaveCSS('background-color','rgb(20, 37, 54)');
 await page.screenshot({path:test.info().outputPath('fullscreen-program.png')});
 await nav(page,'Home');await nav(page,'Terminal');await expect(live).toBeVisible();await expect.poll(()=>page.evaluate(()=>(window as any).__ptyMock.opens)).toBe(1);
 await page.setViewportSize({width:1200,height:800});await expect.poll(()=>page.evaluate(()=>(window as any).__ptyMock.resizes.length)).toBeGreaterThan(1);
 await expect(themedText).toHaveCSS('color','rgb(240, 180, 80)');await expect(palette).toHaveCSS('color','rgb(171, 205, 239)');await page.getByLabel('Terminal actions',{exact:true}).click();await page.getByRole('button',{name:'Ask AI',exact:true}).click();await expect(page.getByRole('textbox',{name:'Prompt to AI'})).toBeVisible();await page.getByRole('group',{name:'Terminal input mode'}).getByRole('button',{name:'Command',exact:true}).click();await expect(live).toBeVisible();
 await live.locator('.xterm-helper-textarea').press('ArrowDown');await live.locator('.xterm-helper-textarea').press('q');await expect(command).toBeVisible();await expect(command).toBeFocused();
 expect(await page.evaluate(()=>(window as any).__ptyMock.inputs)).toContain('q');
 await command.fill('top');await command.press('Enter');await expect(live).toBeVisible();await page.getByLabel('Terminal actions',{exact:true}).click();await page.getByRole('button',{name:'Close session',exact:true}).click();await expect(command).toBeVisible();await command.fill('top');await command.press('Enter');await expect(live).toBeVisible();await live.locator('.xterm-helper-textarea').press('q');await expect(command).toBeVisible();expect(await page.evaluate(()=>(window as any).__ptyMock.opens)).toBe(2);
 expect(b.requests.some(r=>r.method==='terminal.run'||r.method==='actions.confirm')).toBe(false);
});
test('approved AI commands claim the native PTY permit only after confirmation',async({page})=>{
 let steps:any[]=[];const b=await backend(page,{'terminal.history':{uid:1000,items:[]},'actions.plan':p=>{steps=p.steps;return {plan:{id:'native-plan',state:'proposed',steps:steps.map(s=>({...s,id:'s1',description:'Run suggested command',technical:s.args.command,gate:'confirm',state:'awaiting_confirm'}))},ran:[]}},'actions.confirm':()=>({plan:{id:'native-plan',steps:steps.map(s=>({...s,state:'succeeded',result:{applied:true,command_id:'approved-native-command',native_session:'native-session'}}))},ran:[]})});await desktop(page);
 await page.addInitScript(()=>localStorage.setItem('symbiot-settings-v1',JSON.stringify({version:1,appearance:{theme:'dark',mode:'Simple',direction:0,sidebar:true},capture:{startup:'live'},assistant:{enabled:true,endpointId:'test',model:'test-model',includeContext:false,timeout:10},endpoints:[{id:'test',name:'Test model',kind:'ollama',url:'http://127.0.0.1:11434',models:['test-model']}]})));
 await page.route('http://127.0.0.1:11434/**',r=>r.fulfill({json:{message:{content:String.fromCharCode(96).repeat(3)+'bash\nhtop\n'+String.fromCharCode(96).repeat(3)}}}));await page.goto('/');await nav(page,'Terminal');await page.getByRole('group',{name:'Terminal input mode'}).getByRole('button',{name:'Ask AI',exact:true}).click();await page.getByRole('textbox',{name:'Prompt to AI'}).fill('Show a process monitor');await page.getByRole('textbox',{name:'Prompt to AI'}).press('Enter');await page.getByRole('button',{name:'Review command',exact:true}).click();await expect(page.getByRole('button',{name:'Run command',exact:true})).toBeVisible();expect(await page.evaluate(()=>(window as any).__ptyMock.runs)).toHaveLength(0);
 await page.getByRole('button',{name:'Run command',exact:true}).click();await expect.poll(()=>page.evaluate(()=>(window as any).__ptyMock.runs.length)).toBe(1);expect(await page.evaluate(()=>(window as any).__ptyMock.runs[0])).toMatchObject({input:'htop',approval:'approved-native-command'});await expect(page.getByLabel('Interactive terminal')).toBeVisible();expect(steps[0].args.native_session).toBe('native-session');expect(b.requests.filter(r=>r.method==='actions.confirm')).toHaveLength(1);
});

test('coding Plan reads a workspace and Build proposes a diff before applying it',async({page})=>{
 const b=await backend(page,{'terminal.history':{uid:1000,cwd:'/observed/workspace',items:[]}});await desktop(page);
 await page.addInitScript(()=>localStorage.setItem('symbiot-settings-v1',JSON.stringify({version:1,appearance:{theme:'dark',mode:'Simple',direction:0,sidebar:true},capture:{startup:'live'},assistant:{enabled:true,endpointId:'test',model:'test-model',includeContext:false,timeout:10},endpoints:[{id:'test',name:'Test model',kind:'ollama',url:'http://127.0.0.1:11434',models:['test-model']}]})));
 const replies=['{"tool":"read_file","args":{"path":"src/index.ts"}}','{"plan":["Update the exported value","Run the tests"]}','{"plan":["Read file","Propose edit"]}','{"tool":"read_file","args":{"path":"src/index.ts"}}',JSON.stringify({edits:[{path:'src/index.ts',kind:'modify',diff:'@@ -1 +1 @@\n-export const answer = 1;\n+export const answer = 2;',explanation:'Use the requested value.'}]})];
 let n=0;await page.route('http://127.0.0.1:11434/**',r=>r.fulfill({json:{message:{content:replies[Math.min(n++,replies.length-1)]}}}));
 await page.goto('/');await nav(page,'Terminal');
 await page.getByRole('group',{name:'Terminal input mode'}).getByRole('button',{name:'Plan'}).click();
 await page.getByRole('button',{name:'Use current folder'}).click();
 await expect(page.getByText('Workspace: workspace')).toBeVisible();
 await page.getByRole('textbox',{name:'Coding plan'}).fill('Improve the exported value');await page.getByRole('textbox',{name:'Coding plan'}).press('Enter');
 await expect(page.getByRole('article',{name:'Coding task'})).toContainText('Update the exported value');
 expect(await page.evaluate(()=>(window as any).__codingMock.proposals)).toHaveLength(0);
 await page.getByRole('group',{name:'Terminal input mode'}).getByRole('button',{name:'Build'}).click();
 await page.getByRole('textbox',{name:'Coding task'}).fill('Set answer to two');await page.getByRole('textbox',{name:'Coding task'}).press('Enter');
 await expect(page.getByRole('region',{name:'Terminal'}).getByRole('region',{name:'Proposed changes'})).toBeVisible();
 expect(await page.evaluate(()=>(window as any).__codingMock.applies)).toHaveLength(0);
 await page.getByRole('button',{name:'Apply this change'}).click();
 await expect.poll(()=>page.evaluate(()=>(window as any).__codingMock.applies.length)).toBe(1);
 await page.getByRole('button',{name:'Undo'}).click();
 await expect.poll(()=>page.evaluate(()=>(window as any).__codingMock.undos.length)).toBe(1);
 expect(b.requests.some(r=>r.method==='terminal.run'||r.method==='actions.confirm')).toBe(false);
});
