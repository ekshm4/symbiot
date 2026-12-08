import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {waitFor} from '@testing-library/react';
import {BackgroundListening,isListening,loadListenPreferences,saveListenPreferences} from './listening';
import {LOCAL,targetKey,type SavedMachine} from './machines';

const connect=vi.fn();
vi.mock('../tauri/agentClient',()=>({connectTauriAgent:(...args:unknown[])=>connect(...args)}));
vi.mock('./desktopNotifications',()=>({sendGenericDesktopNotice:vi.fn().mockResolvedValue(true)}));
const remote:SavedMachine={id:'office',name:'Office PC',target:{kind:'ssh',host:'office',user:'owner',port:22}};

beforeEach(()=>{localStorage.clear();connect.mockReset();});
afterEach(()=>{vi.restoreAllMocks();});

it('defaults to listening locally and lets saved remotes opt in independently',()=>{
 const prefs=loadListenPreferences();
 expect(isListening(prefs,LOCAL)).toBe(true);
 expect(isListening(prefs,remote.target)).toBe(false);
 prefs[targetKey(remote.target)]=true;saveListenPreferences(prefs);
 expect(isListening(loadListenPreferences(),remote.target)).toBe(true);
});

it('stops a remote stream without closing its connection and resumes with saved history',async()=>{
 const off=vi.fn(),client={id:'remote-agent',info:{hostname:'office'},setStatusPollInterval:vi.fn(),onStatus:vi.fn(()=>vi.fn()),queryEvents:vi.fn().mockResolvedValueOnce({items:[{event:{sequence:1}}]}).mockResolvedValueOnce({items:[{event:{sequence:1}}]}).mockResolvedValue({items:[{event:{sequence:4}}]}),rpc:vi.fn().mockResolvedValue({items:[]}),subscribe:vi.fn(()=>off),dispose:vi.fn()};
 connect.mockResolvedValue(client);
 const manager=new BackgroundListening(vi.fn()),key=targetKey(remote.target);
 manager.sync([remote],LOCAL,{[key]:true});
 await waitFor(()=>expect(client.subscribe).toHaveBeenCalledOnce());
 expect(manager.state(remote.target).connection).toBe('connected');
 manager.sync([remote],LOCAL,{[key]:false});
 expect(off).toHaveBeenCalledOnce();
 expect(client.dispose).not.toHaveBeenCalled();
 expect(manager.state(remote.target)).toMatchObject({enabled:false,connection:'connected'});
 manager.sync([remote],LOCAL,{[key]:true});
 await waitFor(()=>expect(client.subscribe).toHaveBeenCalledTimes(2));
 expect(client.queryEvents).toHaveBeenCalledWith({limit:1000});
 expect(manager.state(remote.target).gap).toBe(true);
 manager.stop();
 expect(client.dispose).toHaveBeenCalledOnce();
});

it('keeps a previously selected computer connected without listening after a view switch',async()=>{
 const client={id:'remote-agent',setStatusPollInterval:vi.fn(),onStatus:vi.fn(()=>vi.fn()),queryEvents:vi.fn(),rpc:vi.fn(),subscribe:vi.fn(),dispose:vi.fn()};
 connect.mockResolvedValue(client);
 const manager=new BackgroundListening(vi.fn());
 manager.sync([remote],LOCAL,{},remote.target);
 await waitFor(()=>expect(manager.state(remote.target).connection).toBe('connected'));
 expect(manager.state(remote.target).enabled).toBe(false);
 expect(client.subscribe).not.toHaveBeenCalled();
 manager.stop();expect(client.dispose).toHaveBeenCalledOnce();
});

it('lets two remote computers listen independently',async()=>{
 const second:SavedMachine={id:'lab',name:'Lab PC',target:{kind:'ssh',host:'lab',user:'owner',port:22}};
 const makeClient=()=>({id:'agent',setStatusPollInterval:vi.fn(),onStatus:vi.fn(()=>vi.fn()),queryEvents:vi.fn().mockResolvedValue({items:[]}),rpc:vi.fn().mockResolvedValue({items:[]}),subscribe:vi.fn(()=>vi.fn()),dispose:vi.fn()});
 const officeClient=makeClient(),labClient=makeClient();
 connect.mockImplementation(async(options:{ssh?:{host:string}})=>options.ssh?.host==='office'?officeClient:labClient);
 const manager=new BackgroundListening(vi.fn()),machines=[remote,second];
 manager.sync(machines,LOCAL,{[targetKey(remote.target)]:true,[targetKey(second.target)]:true});
 expect(targetKey(remote.target)).not.toBe(targetKey(second.target));
 expect(manager.state(second.target)).toMatchObject({enabled:true,connection:'connecting'});
 await waitFor(()=>expect(officeClient.subscribe).toHaveBeenCalledOnce());
 expect(connect).toHaveBeenCalledTimes(2);
 expect(manager.state(second.target)).toMatchObject({connection:'connected',error:''});
 await waitFor(()=>expect(labClient.subscribe).toHaveBeenCalledOnce());
 manager.sync(machines,LOCAL,{[targetKey(remote.target)]:false,[targetKey(second.target)]:true});
 expect(manager.state(remote.target).enabled).toBe(false);
 expect(manager.state(second.target).enabled).toBe(true);
 expect(labClient.dispose).not.toHaveBeenCalled();
 manager.stop();
});
