export type MachinePlatform='linux'|'windows';
export type MachineTarget={kind:'local'}|{kind:'ssh';host:string;user:string;port:number;platform?:MachinePlatform};
export interface SavedMachine {id:string;name:string;target:Extract<MachineTarget,{kind:'ssh'}>}
const KEY='symbiot-gpt-machines';
export const LOCAL:MachineTarget={kind:'local'};
// Preserve Linux keys so existing Listen preferences and conversations survive migration.
export function targetKey(target:MachineTarget):string{return target.kind==='local'?'local':target.platform==='windows'?JSON.stringify(['windows',target.host,target.user,target.port]):JSON.stringify([target.host,target.user,target.port])}
export function validateMachine(value:unknown):SavedMachine{
 const v=value as SavedMachine,t=v?.target;
 if(!v||typeof v.id!=='string'||!v.id||v.id.length>128||typeof v.name!=='string'||!v.name.trim()||v.name.length>80||t?.kind!=='ssh'||typeof t.host!=='string'||!t.host||t.host.length>253||t.host.startsWith('-')||!/^[a-zA-Z0-9._:-]+$/.test(t.host)||typeof t.user!=='string'||!t.user||t.user.length>64||t.user.startsWith('-')||!/^[a-zA-Z0-9._-]+$/.test(t.user)||!Number.isInteger(t.port)||t.port<1||t.port>65535||!['linux','windows'].includes(t.platform??'linux'))throw Error('Enter a machine name, Linux or Windows, hostname or IP address, SSH account and valid port.');
 return {id:v.id,name:v.name.trim(),target:{kind:'ssh',host:t.host,user:t.user,port:t.port,platform:t.platform??'linux'}};
}
export function loadMachines():SavedMachine[]{try{const rows=JSON.parse(localStorage.getItem(KEY)||'[]');if(!Array.isArray(rows)||rows.length>100)return [];return rows.map(validateMachine).filter((m,i,a)=>a.findIndex(x=>x.id===m.id)===i)}catch{return []}}
export function saveMachines(machines:SavedMachine[]):SavedMachine[]{if(machines.length>100)throw Error('Save at most 100 machines.');const safe=machines.map(validateMachine);localStorage.setItem(KEY,JSON.stringify(safe));return safe}
