#!/usr/bin/env node
import net from 'node:net';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
const socket=process.env.SYMBIOT_SOCKET||fileURLToPath(new URL('../../.local/state/symbiotd.sock',import.meta.url));
const stream=net.createConnection(socket);await new Promise((resolve,reject)=>{stream.once('connect',resolve);stream.once('error',reject)});
let id=0,buf='';const pending=new Map();stream.on('data',chunk=>{buf+=chunk;let nl;while((nl=buf.indexOf('\n'))>=0){const message=JSON.parse(buf.slice(0,nl));buf=buf.slice(nl+1);const p=pending.get(message.id);if(p){pending.delete(message.id);clearTimeout(p.timer);message.error?p.reject(message.error):p.resolve(message.result)}}});
function rpc(method,params={}){return new Promise((resolve,reject)=>{const n=++id;const timer=setTimeout(()=>{pending.delete(n);reject(new Error(method+' timed out'))},10000);pending.set(n,{resolve,reject,timer});stream.write(JSON.stringify({jsonrpc:'2.0',id:n,method,params})+'\n')})}
try{
 await rpc('system.hello',{protocol:'1.0',client:'replacement-integration-check',actor:'human:integration-test'});
 const status=await rpc('system.status');assert.notEqual(status.capture,'offline');
 const tools=await rpc('tools.list');assert(tools.tools.some(t=>t.name==='system_map.get_process_tree'));
 const tree=await rpc('tools.call',{tool:'system_map.get_process_tree',args:{}});assert(tree.items.length>0);
 const rules=await rpc('tools.call',{tool:'rules.list',args:{}});assert(rules.items.length>0);
 const events=await rpc('events.query',{limit:1000});assert(events.items.length>0);
 const proposed=await rpc('actions.plan',{title:'Replacement integration check (documentation address)',source:'user_request',steps:[{tool:'response.block_ip',args:{ip:'192.0.2.45'}}]});
 assert(proposed.plan.steps.some(s=>s.gate==='confirm'));assert(!proposed.ran.length);
 const executed=await rpc('actions.confirm',{plan:proposed.plan.id,step:proposed.plan.steps[0].id});assert(executed.ran.some(s=>s.applied===false),'This check must never apply a firewall operation');
 const bridge=async(method,params={})=>(await(await fetch('http://127.0.0.1:5184/rpc',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({method,params})})).json());
 const browserPlan=await bridge('actions.plan',{actor:'human:spoof-attempt',title:'Browser consent check',source:'user_request',steps:[{tool:'response.block_ip',args:{ip:'192.0.2.46'}}]});assert(browserPlan.result?.plan);
 const refused=await bridge('actions.confirm',{actor:'human:spoof-attempt',plan:browserPlan.result.plan.id,step:browserPlan.result.plan.steps[0].id});assert.equal(refused.error?.code,'DENIED_BY_ACTOR');await bridge('actions.cancel',{plan:browserPlan.result.plan.id});
 const audit=await rpc('audit.query',{limit:1000});assert.equal(audit.chain.ok,true);
 console.log(JSON.stringify({passed:true,checks:10,events:events.items.length,rules:rules.items.length,native_confirm:'unapplied result preserved',browser_confirm:'DENIED_BY_ACTOR even with spoofed actor',audit:'verified'}));
}finally{stream.destroy()}
