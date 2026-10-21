import {useState} from 'react';
import {LOCAL,targetKey,validateMachine,type MachineTarget,type SavedMachine} from './machines';
import type {Snapshot} from './runtime';
export default function MachinesPanel({machines,target,snapshot,onSave,onConnect}:{machines:SavedMachine[];target:MachineTarget;snapshot:Snapshot;onSave:(rows:SavedMachine[])=>void;onConnect:(target:MachineTarget)=>Promise<void>}){
 const[draft,setDraft]=useState({name:'',host:'',user:'',port:'22'}),[error,setError]=useState(''),[busy,setBusy]=useState(false);
 const connect=async(next:MachineTarget)=>{setError('');setBusy(true);try{await onConnect(next)}catch(e){setError(e instanceof Error?e.message:String(e))}finally{setBusy(false)}};
 const save=(e:React.FormEvent)=>{e.preventDefault();try{const machine=validateMachine({id:crypto.randomUUID(),name:draft.name,target:{kind:'ssh',host:draft.host.trim(),user:draft.user.trim(),port:Number(draft.port)}});onSave([...machines,machine]);setDraft({name:'',host:'',user:'',port:'22'});setError('')}catch(e){setError(e instanceof Error?e.message:String(e))}};
 return <div className="settings-help" aria-label="Monitored machines"><h3>Monitored machines</h3><p>Install the standalone symbiot-gpt-agent package on each Linux computer. This desktop connects through SSH; the Agent needs no public API port.</p>
 <p role="status">Selected: <strong>{target.kind==='local'?'This PC':target.user+'@'+target.host+':'+target.port}</strong> · {snapshot.connection}</p>
 {error&&<p role="alert" className="settings-notice error">{error}</p>}
 <div className="settings-actions"><button className="ek-btn" data-variant="secondary" disabled={busy||target.kind==='local'&&snapshot.connection==='connected'} onClick={()=>void connect(LOCAL)}>Connect to this PC</button></div>
 {machines.map(m=><article className="settings-endpoint" key={m.id}><strong>{m.name}</strong><p><code>{m.target.user}@{m.target.host}:{m.target.port}</code>{targetKey(m.target)===targetKey(target)?' · Selected':''}</p><div className="settings-actions"><button className="ek-btn" data-variant="secondary" disabled={busy} onClick={()=>void connect(m.target)}>Connect to {m.name}</button><button className="ek-btn" data-variant="ghost" disabled={targetKey(m.target)===targetKey(target)} onClick={()=>onSave(machines.filter(x=>x.id!==m.id))}>Forget {m.name}</button></div></article>)}
 <details><summary>Add a computer</summary><form className="settings-editor" aria-label="Add monitored computer" onSubmit={save}>
 <label className="settings-field"><span>Machine name</span><input aria-label="Machine name" required maxLength={80} value={draft.name} onChange={e=>setDraft({...draft,name:e.target.value})} placeholder="Office PC"/></label>
 <label className="settings-field"><span>Hostname or IP address</span><input aria-label="Machine hostname" required maxLength={253} value={draft.host} onChange={e=>setDraft({...draft,host:e.target.value})} placeholder="192.168.1.66" spellCheck={false}/></label>
 <label className="settings-field"><span>SSH account</span><input aria-label="SSH account" required maxLength={64} value={draft.user} onChange={e=>setDraft({...draft,user:e.target.value})} autoComplete="username"/></label>
 <label className="settings-field"><span>SSH port</span><input aria-label="SSH port" type="number" min={1} max={65535} required value={draft.port} onChange={e=>setDraft({...draft,port:e.target.value})}/></label>
 <p>Verify the host fingerprint and key login with SSH in your normal terminal first. Use a standard SSH key or a key loaded into your SSH agent. Passwords and private keys are never saved here. Custom SSH aliases and jump hosts are not used.</p><p>The remote account must belong to the symbiot-gpt group, and allow the installed Agent relay command.</p>
 <button className="ek-btn" data-variant="primary" type="submit">Save computer</button></form></details>
 <p>Forget removes a saved entry. To revoke remote access, remove the SSH key or Agent group access on that computer.</p>
 <p>Changing machines clears the displayed observations and AI conversation. Finish or close any terminal command first. The terminal itself belongs to this PC.</p></div>
}
