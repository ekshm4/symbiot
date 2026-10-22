#!/usr/bin/env node
// One isolated development session. It owns only the child processes it starts.
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import fs from 'node:fs/promises';
import net from 'node:net';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..');
const browser=process.argv.includes('--browser');
const devDir=process.env.SYMBIOT_DEV_DIR||path.join(root,'.local/state');
const socket=process.env.SYMBIOT_SOCKET||path.join(devDir,'symbiotd.sock');
// A THROWAWAY config dir for the window. `machines.rs` reads agents.toml from
// $XDG_CONFIG_HOME/symbiot, so without this a development run writes its
// machine list into the real one — which is how a `vps` entry from fleet
// testing ended up as the saved ACTIVE machine and left the App dialling a
// socket that no longer existed, on every later launch.
const configDir=process.env.SYMBIOT_DEV_CONFIG||path.join(devDir,'config');
const children=[];let stopping=false;
function launch(command,args,cwd,env={}){const p=spawn(command,args,{cwd,env:{...process.env,...env},detached:process.platform!=='win32',stdio:'inherit'});children.push(p);p.once('error',e=>{console.error(e.message);stop(1)});return p;}
function stop(code=0){if(stopping)return;stopping=true;for(const p of children)if(p.exitCode===null){try{if(process.platform==='win32')p.kill('SIGTERM');else process.kill(-p.pid,'SIGTERM')}catch{}}process.exitCode=code;}
process.on('SIGINT',()=>stop());process.on('SIGTERM',()=>stop());
async function main(){
 await fs.mkdir(devDir,{recursive:true,mode:0o700});
 await fs.mkdir(path.join(configDir,'symbiot'),{recursive:true,mode:0o700});
 const agentDir=path.join(root,'agent/symbiotd');
 const useEbpf=!process.argv.includes('--proc');
 if(useEbpf){console.log('Building kernel probes and eBPF-enabled symbiotd. Use --proc only for an explicit polling build.');const probes=launch('cargo',['+nightly','build','--offline','--release','-j','1'],path.join(root,'agent/symbiotd-ebpf'));const result=await new Promise(resolve=>probes.once('close',resolve));if(result!==0)throw new Error('Kernel probe build failed. Install nightly, rust-src and bpf-linker, or explicitly select --proc.');}
 const build=launch('cargo',['build','--offline','-j','1',...(useEbpf?['--features','ebpf']:[])],agentDir,{CARGO_BUILD_JOBS:'1'});
 const code=await new Promise(resolve=>build.once('close',resolve));if(code!==0){stop(1);return;}
 try {
  const stat=await fs.lstat(socket);
  if(!stat.isSocket()) throw new Error('The configured socket path contains a non-socket file.');
  const alive=await new Promise(resolve=>{const s=net.createConnection(socket);s.once('connect',()=>{s.destroy();resolve(true)});s.once('error',()=>resolve(false));});
  if(alive)throw new Error('An Agent is already using '+socket+'. Stop that development Agent or choose another SYMBIOT_DEV_DIR.');
  await fs.unlink(socket);
 } catch(e){if(e.code!=='ENOENT')throw e;}
 const agent=launch(path.join(agentDir,'target/debug/symbiotd'),['--dev'],agentDir,{SYMBIOT_DEV_DIR:devDir,SYMBIOT_WORKSPACE:root});
 agent.once('exit',code=>{if(!stopping)stop(code||1)});
 let ready=false;for(let i=0;i<200&&!stopping;i++){try{await fs.stat(socket);ready=true;break}catch{}await new Promise(r=>setTimeout(r,100));}
 if(!ready)throw new Error('The Agent did not create its socket. See its startup output.');
 const appDir=path.join(root,'app');
 if(browser){
  launch('node',[path.join(root,'tools/dev/bridge.mjs'),'--socket',socket,'--port','5184'],root).once('exit',()=>stop(1));
  console.log('Browser UI: http://127.0.0.1:5183');
  launch('npm',['run','dev'],appDir,{VITE_SYMBIOT_BRIDGE:'http://127.0.0.1:5184'}).once('exit',()=>stop());
 }else launch('npm',['run','app:dev'],appDir,{SYMBIOT_SOCKET:socket,XDG_CONFIG_HOME:configDir}).once('exit',()=>stop());
}
main().catch(e=>{console.error(e.message);stop(1)});
