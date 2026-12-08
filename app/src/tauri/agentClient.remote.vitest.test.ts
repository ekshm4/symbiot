import {afterEach,beforeEach,expect,it,vi} from 'vitest';
const mocks=vi.hoisted(()=>({invoke:vi.fn(),listen:vi.fn(),push:undefined as undefined|((e:any)=>void),events:new Map<string,(e:any)=>void>()}));
vi.mock('@tauri-apps/api/core',()=>({invoke:mocks.invoke}));
vi.mock('@tauri-apps/api/event',()=>({listen:mocks.listen}));
import {connectTauriAgent} from './agentClient';
beforeEach(()=>{
 vi.useFakeTimers();mocks.invoke.mockReset();mocks.listen.mockReset();mocks.events.clear();
 mocks.listen.mockImplementation(async(name:string,cb:any)=>{mocks.events.set(name,cb);if(name==='symbiot://push')mocks.push=cb;return vi.fn()});
 mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office-agent',hostname:'office',platform:'linux'},connection:{id:'generation-2',kind:'ssh',address:'owner@office:22'}}:args?.method==='events.subscribe'?{subscription:'sub-1'}:{capture:'capturing'});
});
afterEach(()=>vi.useRealTimers());
it('pins every request to the connection returned by native SSH setup',async()=>{
 const ssh={host:'office',user:'owner',port:22};const client=await connectTauriAgent({ssh,propagateErrors:true});
 expect(mocks.invoke).toHaveBeenCalledWith('agent_connect',{socket:null,background:false,ssh});
 expect(client!.info.platform).toBe('linux');
 await client!.rpc('actions.confirm',{plan:'office-plan'});
 expect(mocks.invoke).toHaveBeenCalledWith('agent_rpc',{method:'actions.confirm',params:{plan:'office-plan'},connectionId:'generation-2'});
 client!.dispose();await expect(client!.rpc('system.status')).rejects.toMatchObject({code:'STALE_CONNECTION'});
});
it('drops pushes from the previous native connection',async()=>{
 const client=await connectTauriAgent();const received=vi.fn();client!.subscribe('events',null,received);await vi.advanceTimersByTimeAsync(0);
 mocks.push!({payload:{connection_id:'generation-1',subscription:'sub-1',items:[{id:'other-machine'}]}});expect(received).not.toHaveBeenCalled();
 mocks.push!({payload:{connection_id:'generation-2',subscription:'sub-1',items:[{id:'office'}]}});expect(received).toHaveBeenCalledWith([{id:'office'}],0);
 client!.dispose();
 expect(mocks.invoke).toHaveBeenCalledWith('agent_rpc',{method:'events.unsubscribe',params:{subscription:'sub-1'},connectionId:'generation-2'});
});
it('preserves actionable SSH errors instead of replacing them with socket-not-found',async()=>{
 mocks.invoke.mockRejectedValue({code:'SSH',message:'Host key verification failed'});
 await expect(connectTauriAgent({propagateErrors:true})).rejects.toMatchObject({code:'SSH'});
 expect(await connectTauriAgent()).toBeNull();
});

it('delivers a live pause immediately and ignores status and close events from another generation',async()=>{
 const client=await connectTauriAgent();await vi.advanceTimersByTimeAsync(0);const status=vi.fn();client!.onStatus(status);
 const emit=(name:string,payload:unknown)=>mocks.events.get(name)!({payload});
 emit('symbiot://status',{connection_id:'generation-1',capture:'paused'});expect(status).not.toHaveBeenCalled();
 emit('symbiot://status',{connection_id:'generation-2',capture:'paused'});expect(client!.status().capture).toBe('paused');
 emit('symbiot://closed',{connection_id:'generation-1'});expect(client!.status().capture).toBe('paused');
 emit('symbiot://closed',{connection_id:'generation-2'});expect(client!.status().capture).toBe('offline');
 const callsAfterClose=status.mock.calls.length;
 emit('symbiot://status',{connection_id:'generation-2',capture:'paused'});
 expect(client!.status().capture).toBe('offline');expect(status).toHaveBeenCalledTimes(callsAfterClose);
 await expect(client!.rpc('tools.call',{tool:'system.modules',args:{}})).rejects.toMatchObject({code:'TRANSPORT'});
 client!.dispose();
});
it('a delayed poll cannot overwrite a newer pause or disconnect notification',async()=>{
 let resolveStatus!:(value:unknown)=>void;mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:args?.method==='system.status'?new Promise(resolve=>{resolveStatus=resolve}):{});
 const client=await connectTauriAgent();const status=vi.fn();client!.onStatus(status);
 mocks.events.get('symbiot://status')!({payload:{connection_id:'generation-2',capture:'paused'}});
 resolveStatus({capture:'capturing'});await vi.advanceTimersByTimeAsync(0);expect(client!.status().capture).toBe('paused');
 await vi.advanceTimersByTimeAsync(1000);mocks.events.get('symbiot://closed')!({payload:{connection_id:'generation-2'}});
 resolveStatus({capture:'capturing'});await vi.advanceTimersByTimeAsync(0);expect(client!.status().capture).toBe('offline');
 client!.dispose();const calls=status.mock.calls.length;mocks.events.get('symbiot://status')!({payload:{connection_id:'generation-2',capture:'paused'}});expect(status).toHaveBeenCalledTimes(calls);
});
it('rejects delayed read and action replies after this connection closes',async()=>{
 const pending=new Map<string,(value:unknown)=>void>();
 mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:args?.method==='system.status'?{capture:'capturing'}:new Promise(resolve=>{pending.set(args.method,resolve)}));
 const client=await connectTauriAgent();await vi.advanceTimersByTimeAsync(0);
 const read=client!.rpc('tools.call',{tool:'system.modules',args:{}});
 const action=client!.rpc('actions.confirm',{plan:'pending-plan'});
 const readFailure=expect(read).rejects.toMatchObject({code:'TRANSPORT'});
 const actionFailure=expect(action).rejects.toMatchObject({code:'TRANSPORT'});
 mocks.events.get('symbiot://closed')!({payload:{connection_id:'generation-2'}});
 pending.get('tools.call')!({ok:true,output:{items:['stale']}});
 pending.get('actions.confirm')!({plan:{state:'completed'}});
 await Promise.all([readFailure,actionFailure]);
 expect(client!.status().capture).toBe('offline');
 client!.dispose();
});
it('classifies lost replies for every reliability tool and refuses later calls before admission',async()=>{
 const pending:((value:unknown)=>void)[]=[];
 mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:args?.method==='system.status'?{capture:'capturing'}:new Promise(resolve=>{pending.push(resolve)}));
 const client=await connectTauriAgent();await vi.advanceTimersByTimeAsync(0);
 const cases:[string,object][]=[
  ['rules.replay',{limit:1}],['content.status',{}],['lookups.list',{}],['docker.status',{}],['file.baseline.status',{}],
  ['assessment.status',{}],['assessment.jobs.list',{}],['assessment.jobs.get',{id:'missing'}],
  ['vulnerability.preview',{}],['config_check.preview',{}],['config_check.runs.list',{}],['vulnerability.evaluations.list',{}],
  ['vulnerability.evaluations.get',{id:'missing'}],['config.preview',{section:'capture',generation:'missing',changes:{}}],
  ['content.import',{trust:'unverified',content:{}}],['assessment.jobs.start',{}],
  ['vulnerability.evaluations.start',{}],['config_check.runs.start',{}],['lookups.update',{name:'probe',kind:'ip',values:['203.0.113.9']}],['file.baseline.reconcile',{roots:['/tmp'],gap_detected:false}],
  ['file.baseline.stop_watching',{}],['docker.reconcile',{gap_detected:false}],['docker.stop_watching',{}],
 ];
 const results=cases.map(([tool,args])=>client!.call(tool,args));
 expect(pending).toHaveLength(cases.length);
 mocks.events.get('symbiot://closed')!({payload:{connection_id:'generation-2'}});
 pending.forEach(resolve=>resolve({ok:true,output:{state:'stale'}}));
 for(const result of results)await expect(result).resolves.toMatchObject({ok:false,error:{code:'TRANSPORT',outcome:'unknown',retry:'inspect_state',retryable:false}});
 const sent=mocks.invoke.mock.calls.filter(([,args])=>args?.method==='tools.call').map(([,args])=>args.params.tool);
 expect(sent).toEqual(cases.map(([tool])=>tool));
 const before=mocks.invoke.mock.calls.length;
 await expect(client!.call('assessment.jobs.start',{})).resolves.toMatchObject({ok:false,error:{code:'TRANSPORT',outcome:'not_admitted',retry:'never'}});
 expect(mocks.invoke.mock.calls).toHaveLength(before);
 client!.dispose();
 await expect(client!.call('content.import',{trust:'unverified',content:{}})).resolves.toMatchObject({ok:false,error:{code:'STALE_CONNECTION',outcome:'not_admitted',retry:'never'}});
 expect(mocks.invoke.mock.calls).toHaveLength(before+1);
 expect(mocks.invoke).toHaveBeenCalledWith('agent_disconnect',{connectionId:'generation-2'});
});
it('treats a native transport rejection without a close event as an unknown tool outcome',async()=>{
 mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:args?.method==='system.status'?{capture:'capturing'}:Promise.reject({code:'TRANSPORT',message:'relay closed'}));
 const client=await connectTauriAgent();await vi.advanceTimersByTimeAsync(0);
 await expect(client!.call('content.import',{trust:'unverified',content:{}})).resolves.toMatchObject({ok:false,error:{code:'TRANSPORT',outcome:'unknown',retry:'inspect_state',retryable:false}});
 client!.dispose();
});
it('accepts a delayed read reply when capture pauses but the connection remains open',async()=>{
 let resolveRead!:(value:unknown)=>void;
 mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:args?.method==='system.status'?{capture:'capturing'}:new Promise(resolve=>{resolveRead=resolve}));
 const client=await connectTauriAgent();await vi.advanceTimersByTimeAsync(0);
 const read=client!.rpc('tools.call',{tool:'system.modules',args:{}});
 mocks.events.get('symbiot://status')!({payload:{connection_id:'generation-2',capture:'paused'}});
 resolveRead({ok:true,output:{items:['current']}});
 await expect(read).resolves.toMatchObject({ok:true,output:{items:['current']}});
 client!.dispose();
});
it('cleans up a subscription that completes after disposal using its original connection',async()=>{
 let resolveSubscription!:(value:unknown)=>void;mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:args?.method==='events.subscribe'?new Promise(resolve=>{resolveSubscription=resolve}):{capture:'capturing'});
 const client=await connectTauriAgent();const received=vi.fn();client!.subscribe('events',null,received);client!.dispose();
 resolveSubscription({subscription:'late-sub'});await vi.advanceTimersByTimeAsync(0);
 expect(mocks.invoke).toHaveBeenCalledWith('agent_rpc',{method:'events.unsubscribe',params:{subscription:'late-sub'},connectionId:'generation-2'});
 mocks.push!({payload:{connection_id:'generation-2',subscription:'late-sub',items:['late']}});expect(received).not.toHaveBeenCalled();
});
it('does not overlap slow status polls and rejects an in-flight reply after disposal',async()=>{
 let resolveStatus!:(value:unknown)=>void;let resolveQuery!:(value:unknown)=>void;
 mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:command==='agent_disconnect'?undefined:args?.method==='system.status'?new Promise(resolve=>{resolveStatus=resolve}):new Promise(resolve=>{resolveQuery=resolve}));
 const client=await connectTauriAgent();await vi.advanceTimersByTimeAsync(5000);
 expect(mocks.invoke.mock.calls.filter(([,args])=>args?.method==='system.status')).toHaveLength(1);
 const query=client!.rpc('events.query');const rejected=expect(query).rejects.toMatchObject({code:'STALE_CONNECTION'});client!.dispose();resolveStatus({capture:'capturing'});resolveQuery({items:[]});await rejected;
});

it('merges newer pushed capture state into a slow status request made by a screen',async()=>{
 const pending:((value:unknown)=>void)[]=[];let count=0;
 mocks.invoke.mockImplementation(async(command:string,args:any)=>command==='agent_connect'?{agent:{id:'office'},connection:{id:'generation-2'}}:args?.method==='system.status'&&++count>1?new Promise(resolve=>{pending.push(resolve)}):{capture:'capturing'});
 const client=await connectTauriAgent();await vi.advanceTimersByTimeAsync(0);const status=client!.rpc('system.status');
 mocks.events.get('symbiot://status')!({payload:{connection_id:'generation-2',capture:'paused'}});pending[0]({capture:'capturing',version:'2'});
 await expect(status).resolves.toMatchObject({capture:'paused',version:'2'});client!.dispose();pending[1]?.({capture:'paused'});
});
