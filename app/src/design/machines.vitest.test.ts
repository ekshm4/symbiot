import {beforeEach,expect,it} from 'vitest';
import {loadMachines,saveMachines,targetKey,validateMachine} from './machines';
beforeEach(()=>localStorage.clear());
const machine={id:'office',name:'Office PC',target:{kind:'ssh' as const,host:'192.168.1.66',user:'owner',port:22}};
it('stores only machine metadata and never credentials or extra fields',()=>{
 saveMachines([{...machine,password:'not-for-storage',privateKey:'not-for-storage'} as any]);
 expect(localStorage.getItem('symbiot-gpt-machines')).not.toContain('not-for-storage');
 expect(loadMachines()).toEqual([machine]);
 expect(targetKey(machine.target)).not.toBe(targetKey({kind:'local'}));
});
it('rejects SSH options, command injection and invalid ports',()=>{
 for(const host of ['-oProxyCommand=id','host;id','user@host','$(id)','host\nHost *'])expect(()=>validateMachine({...machine,target:{...machine.target,host}})).toThrow();
 for(const port of [0,-1,65536,2.5])expect(()=>validateMachine({...machine,target:{...machine.target,port}})).toThrow();
});
it('recovers safely from invalid stored configurations',()=>{
 localStorage.setItem('symbiot-gpt-machines','{"target":"bad"}');expect(loadMachines()).toEqual([]);
 localStorage.setItem('symbiot-gpt-machines','[');expect(loadMachines()).toEqual([]);
});
