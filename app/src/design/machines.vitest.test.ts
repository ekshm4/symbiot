import {beforeEach,expect,it} from 'vitest';
import {loadMachines,saveMachines,targetKey,validateMachine} from './machines';
beforeEach(()=>localStorage.clear());
const machine={id:'office',name:'Office PC',target:{kind:'ssh' as const,host:'192.168.1.66',user:'owner',port:22}};
it('stores only machine metadata and never credentials or extra fields',()=>{
 saveMachines([{...machine,password:'not-for-storage',privateKey:'not-for-storage'} as any]);
 expect(localStorage.getItem('symbiot-gpt-machines')).not.toContain('not-for-storage');
 expect(loadMachines()).toEqual([{...machine,target:{...machine.target,platform:'linux'}}]);
 expect(targetKey(machine.target)).not.toBe(targetKey({kind:'local'}));
});
it('rejects SSH options, command injection and invalid ports',()=>{
 for(const host of ['-oProxyCommand=id','host;id','user@host','$(id)','host\nHost *'])expect(()=>validateMachine({...machine,target:{...machine.target,host}})).toThrow();
 for(const port of [0,-1,65536,2.5])expect(()=>validateMachine({...machine,target:{...machine.target,port}})).toThrow();
 expect(()=>validateMachine({...machine,target:{...machine.target,platform:'other'}})).toThrow();
});
it('migrates saved Linux targets without changing their Listen or chat keys',()=>{
 const oldKey=JSON.stringify([machine.target.host,machine.target.user,machine.target.port]);
 localStorage.setItem('symbiot-gpt-machines',JSON.stringify([machine]));
 const [restored]=loadMachines();
 expect(restored.target.platform).toBe('linux');
 expect(targetKey(restored.target)).toBe(oldKey);
 const windows=validateMachine({...machine,target:{...machine.target,platform:'windows'}});
 expect(targetKey(windows.target)).not.toBe(oldKey);
 expect(targetKey(windows.target)).not.toBe(targetKey(restored.target));
});
it('recovers safely from invalid stored configurations',()=>{
 localStorage.setItem('symbiot-gpt-machines','{"target":"bad"}');expect(loadMachines()).toEqual([]);
 localStorage.setItem('symbiot-gpt-machines','[');expect(loadMachines()).toEqual([]);
});
