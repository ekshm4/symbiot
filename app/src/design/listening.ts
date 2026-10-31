import {isHostKeyVerificationFailure} from './runtime';
import {LOCAL,targetKey,type MachineTarget,type SavedMachine} from './machines';
import {observeActNowAlerts,type NoticeTracker} from './desktopNoticeTracker';
import {sendGenericDesktopNotice} from './desktopNotifications';
import type {TauriAgentClient} from '../tauri/agentClient';

let nativeClientModule:Promise<typeof import('../tauri/agentClient')>|undefined;
function nativeClient(){return nativeClientModule??=import('../tauri/agentClient');}

const KEY='symbiot-listening-v1';
export type ListenPreferences=Record<string,boolean>;
export function loadListenPreferences():ListenPreferences{
  try{const value=JSON.parse(localStorage.getItem(KEY)||'{}');return value&&typeof value==='object'&&!Array.isArray(value)?value:{};}catch{return {};}
}
export function isListening(prefs:ListenPreferences,target:MachineTarget):boolean{
  const value=prefs[targetKey(target)];return typeof value==='boolean'?value:target.kind==='local';
}
export function saveListenPreferences(prefs:ListenPreferences):void{localStorage.setItem(KEY,JSON.stringify(prefs));}

type Entry={target:MachineTarget;name:string;enabled:boolean;keepIdle:boolean;client:TauriAgentClient|null;connecting:boolean;starting?:number;error:string;gap:boolean;lastSequence:number;token:number;offEvents?:()=>void;offStatus?:()=>void;timer?:ReturnType<typeof setInterval>;retry?:ReturnType<typeof setTimeout>;tracker:NoticeTracker};
export type ListenState={enabled:boolean;connection:'idle'|'connecting'|'connected'|'unavailable';gap:boolean;error:string};

/** One low-cost background session per nonselected PC. The selected PC belongs to AppRuntime. */
export class BackgroundListening{
  private entries=new Map<string,Entry>();
  private queued:string[]=[];
  private activeConnects=0;
  private stopped=false;
  constructor(private changed:()=>void){}
  state(target:MachineTarget):ListenState{
    const entry=this.entries.get(targetKey(target));
    return entry?{enabled:entry.enabled,connection:entry.connecting?'connecting':entry.client?'connected':entry.error?'unavailable':'idle',gap:entry.gap,error:entry.error}:{enabled:false,connection:'idle',gap:false,error:''};
  }
  sync(machines:SavedMachine[],selected:MachineTarget,prefs:ListenPreferences,retain?:MachineTarget){
    if(this.stopped)return;
    const wanted=new Map<string,{target:MachineTarget;name:string}>();
    wanted.set(targetKey(LOCAL),{target:LOCAL,name:'This PC'});
    for(const machine of machines)wanted.set(targetKey(machine.target),{target:machine.target,name:machine.name});
    const selectedKey=targetKey(selected);
    const retainKey=retain&&targetKey(retain);
    for(const [key,entry] of this.entries){if(key===selectedKey||!wanted.has(key)){this.close(entry);this.entries.delete(key);}}
    for(const [key,item] of wanted){
      if(key===selectedKey)continue;
      const enabled=isListening(prefs,item.target);
      let entry=this.entries.get(key);
      if(!entry){if(!enabled&&key!==retainKey)continue;entry={...item,enabled,keepIdle:key===retainKey,client:null,connecting:false,error:'',gap:false,lastSequence:0,token:0,tracker:{agentId:'',ids:null}};this.entries.set(key,entry);}
      entry.name=item.name;
      if(key===retainKey)entry.keepIdle=true;
      if(entry.enabled!==enabled){entry.enabled=enabled;entry.token++;entry.connecting=false;this.stopStream(entry);if(entry.retry)clearTimeout(entry.retry);entry.retry=undefined;if(enabled){entry.tracker={agentId:'',ids:null};entry.error='';}this.changed();}
      if(enabled&&entry.client&&!entry.offEvents)void this.startStream(entry);
      if((enabled||entry.keepIdle)&&!entry.client&&!entry.connecting&&!entry.retry&&!isHostKeyVerificationFailure(entry.error))this.enqueue(key);
    }
    this.pump();
  }
  stop(){this.stopped=true;for(const entry of this.entries.values())this.close(entry);this.entries.clear();this.queued=[];}
  private enqueue(key:string){if(!this.queued.includes(key))this.queued.push(key);}
  private pump(){
    while(!this.stopped&&this.activeConnects<2&&this.queued.length){
      const key=this.queued.shift()!,entry=this.entries.get(key);
      if(!entry||(!entry.enabled&&!entry.keepIdle)||entry.client||entry.connecting)continue;
      this.activeConnects++;entry.connecting=true;const token=++entry.token;this.changed();
      void this.connect(entry,token).finally(()=>{this.activeConnects--;this.pump();});
    }
  }
  private async connect(entry:Entry,token:number){
    try{
      const {connectTauriAgent}=await nativeClient();
      const client=await connectTauriAgent({background:true,propagateErrors:true,...(entry.target.kind==='ssh'?{ssh:entry.target}:{})});
      if(!client)throw Error('Agent is unavailable');
      if(this.stopped||entry.token!==token){client.dispose();return;}
      entry.client=client;entry.error='';client.setStatusPollInterval(30000);
      entry.offStatus=client.onStatus(status=>{if(status.capture==='offline'&&entry.client===client){this.disconnect(entry,'Agent disconnected');}});
      if(entry.enabled)await this.startStream(entry);
    }catch(error){
      if(!this.stopped&&entry.token===token){entry.error=error instanceof Error?error.message:String(error);if(entry.enabled&&!isHostKeyVerificationFailure(error))entry.retry=setTimeout(()=>{entry.retry=undefined;this.enqueue(targetKey(entry.target));this.pump();},30000);}
    }finally{if(entry.token===token){entry.connecting=false;this.changed();}}
  }
  private async startStream(entry:Entry){
    const client=entry.client;if(!client||!entry.enabled||entry.offEvents||entry.starting===entry.token)return;
    const token=entry.token;
    entry.starting=token;
    try{
      const latest=await client.queryEvents({limit:1000});
      if(entry.token!==token||!entry.enabled||entry.client!==client)return;
      const sequences=latest.items.map(row=>row.event?.sequence).filter((n):n is number=>typeof n==='number');
      if(entry.lastSequence&&sequences.length&&Math.min(...sequences)>entry.lastSequence+1)entry.gap=true;
      if(sequences.length)entry.lastSequence=Math.max(entry.lastSequence,...sequences);
      entry.tracker={agentId:'',ids:null};
      await this.checkAlerts(entry,token);
      if(entry.token!==token||!entry.enabled||entry.client!==client)return;
      entry.offEvents=client.subscribe('events',null,(items,dropped)=>{
        if(!entry.enabled||entry.client!==client)return;
        if(dropped&&!entry.gap){entry.gap=true;this.changed();}
        for(const item of items){const seq=(item as {event?:{sequence?:number}})?.event?.sequence;if(typeof seq==='number')entry.lastSequence=Math.max(entry.lastSequence,seq);}
      });
      const afterSubscribe=await client.queryEvents({limit:1000});
      if(entry.token!==token||!entry.enabled||entry.client!==client)return;
      const seqs=afterSubscribe.items.map(row=>row.event?.sequence).filter((n):n is number=>typeof n==='number');if(seqs.length)entry.lastSequence=Math.max(entry.lastSequence,...seqs);
      entry.timer=setInterval(()=>void this.checkAlerts(entry,entry.token),10000);
      this.changed();
    }catch(error){if(entry.token===token){entry.error=error instanceof Error?error.message:String(error);this.stopStream(entry);if(entry.enabled&&!entry.retry)entry.retry=setTimeout(()=>{entry.retry=undefined;void this.startStream(entry);},30000);this.changed();}}
    finally{if(entry.starting===token)entry.starting=undefined;}
  }
  private async checkAlerts(entry:Entry,token:number){
    const client=entry.client;if(!client||!entry.enabled)return;
    try{
      const reply=await client.rpc('alerts.query',{limit:1000}) as {items?:Array<{alert?:{id?:string;status?:unknown;severity?:unknown}}>};
      if(entry.token!==token||!entry.enabled||entry.client!==client)return;
      const result=observeActNowAlerts(entry.tracker,client.id,reply.items??[],true);
      entry.tracker=result.tracker;
      if(result.newCount&&localStorage.getItem('symbiot.desktop-notices-enabled')==='true')void sendGenericDesktopNotice(entry.name).catch(()=>{});
    }catch(error){if(entry.token===token){entry.error=error instanceof Error?error.message:String(error);this.changed();}}
  }
  private stopStream(entry:Entry){entry.offEvents?.();entry.offEvents=undefined;if(entry.timer)clearInterval(entry.timer);entry.timer=undefined;}
  private disconnect(entry:Entry,error:string){
    this.stopStream(entry);entry.offStatus?.();entry.offStatus=undefined;entry.client?.dispose();entry.client=null;entry.error=error;entry.token++;this.changed();
    if(entry.enabled&&!this.stopped&&!entry.retry)entry.retry=setTimeout(()=>{entry.retry=undefined;this.enqueue(targetKey(entry.target));this.pump();},30000);
  }
  private close(entry:Entry){entry.token++;this.stopStream(entry);if(entry.retry)clearTimeout(entry.retry);entry.retry=undefined;entry.offStatus?.();entry.client?.dispose();entry.client=null;entry.connecting=false;}
}
