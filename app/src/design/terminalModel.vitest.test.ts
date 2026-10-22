import {describe,expect,it,vi} from 'vitest';
import {terminalModel} from './terminalModel';
import {initialSnapshot,resource} from './runtime';
import type {Host} from './models';
function host():Host {const snapshot=initialSnapshot();snapshot.connection='connected';snapshot.terminal={...resource({uid:1000,cwd:'/observed/workspace',shell:'bash',items:[]}),state:'ready'};return {state:{snapshot,termQ:'pwd'},props:{runtime:{native:true}},setState:vi.fn(),runCommand:vi.fn(),ask:vi.fn()} as unknown as Host;}
describe('terminal readiness',()=>{
 it('renders real multiline output oldest first and keeps exit failures',()=>{const h=host();h.state.snapshot.terminal.value.items=[{id:'new',command:'false',state:'completed',exit_code:1,output:'line one\nline two'},{id:'old',command:'pwd',state:'completed',exit_code:0,output:'/observed/workspace'}];const t=terminalModel(h);expect(t.blocks.map(b=>b.id)).toEqual(['old','new']);expect(t.blocks[1].lines.map((l:{v:string})=>l.v)).toEqual(['line one','line two']);expect(t.blocks[1].exitText).toBe('exit 1');});
 it('blocks conflicting submissions while running or reviewing',()=>{const h=host();h.state.confirm={};let t=terminalModel(h);expect(t.runDisabled).toBe(true);t.run();expect(h.runCommand).not.toHaveBeenCalled();h.state.confirm=null;h.state.snapshot.terminal.value.items=[{state:'running'}];t=terminalModel(h);expect(t.help).toContain('Command is running');expect(t.runDisabled).toBe(true);});
 it('explains an unusable root Agent, disconnected transport and profile denial',()=>{const h=host();h.state.snapshot.terminal.value.uid=0;expect(terminalModel(h).notice).toContain('runs as root');h.state.snapshot.connection='offline';expect(terminalModel(h).notice).toContain('Connect to the Agent');h.state.snapshot.connection='connected';h.state.snapshot.terminal.value.uid=1000;h.state.snapshot.status={active_profile:'read-only'};expect(terminalModel(h).notice).toContain('read-only profile');});
 it('only submits a non-composing Enter and preserves the typed text in state',()=>{const h=host(),t=terminalModel(h),preventDefault=vi.fn();t.key({key:'Enter',isComposing:true,preventDefault});expect(h.runCommand).not.toHaveBeenCalled();t.key({key:'Enter',preventDefault});expect(preventDefault).toHaveBeenCalledOnce();expect(h.runCommand).toHaveBeenCalledOnce();expect(h.state.termQ).toBe('pwd');});
});

describe('slash commands',()=>{
 const key=(h:Host,k:string,extra:Record<string,unknown>={})=>terminalModel(h).key({key:k,preventDefault:vi.fn(),target:{selectionStart:0},...extra});

 it('never reaches runCommand — a command is not a shell line or a question',()=>{
  const h=host();h.state.termQ='/clear';
  key(h,'Enter');
  expect(h.runCommand).not.toHaveBeenCalled();
  // And it is not gated on `blocked`: /help has to work on a dead Agent,
  // which is exactly when someone needs it.
  const off=host();off.state.snapshot.connection='offline';off.state.termQ='/help';
  key(off,'Enter');
  expect(off.runCommand).not.toHaveBeenCalled();
  expect(off.setState).toHaveBeenCalledWith(expect.objectContaining({termHelpOpen:true}));
 });

 it('says so when the command does not exist, rather than running it',()=>{
  const h=host();h.state.termQ='/nope';
  key(h,'Enter');
  expect(h.runCommand).not.toHaveBeenCalled();
  expect(h.setState).toHaveBeenCalledWith(expect.objectContaining({
   termError:expect.stringContaining('no /nope command')}));
 });

 it('offers commands by prefix while the line is still being typed',()=>{
  const h=host();h.state.termQ='/m';
  const t=terminalModel(h);
  expect(t.slashOpen).toBe(true);
  expect(t.slashItems.map(c=>c.name)).toEqual(['mode','model']);
 });

 it('sets a mode by name and refuses an unknown one',()=>{
  const h=host();h.state.termQ='/mode edits';
  key(h,'Enter');
  expect(h.setState).toHaveBeenCalledWith(expect.objectContaining({codingMode:'acceptEdits'}));
  const bad=host();bad.state.termQ='/mode wyvern';
  key(bad,'Enter');
  expect(bad.setState).toHaveBeenCalledWith(expect.objectContaining({
   termError:expect.stringContaining('Modes are')}));
 });

 it('/clear empties the transcript without claiming to delete anything',()=>{
  const h=host();h.state.termQ='/clear';
  key(h,'Enter');
  expect(h.setState).toHaveBeenCalledWith(expect.objectContaining({termAi:[]}));
 });
});

describe('the keys a terminal is expected to have',()=>{
 const press=(h:Host,k:string,at=0)=>{
  const preventDefault=vi.fn();
  terminalModel(h).key({key:k,preventDefault,target:{selectionStart:at}});
  return preventDefault;
 };

 it('recalls previous commands with ↑ from the start of the line',()=>{
  const h=host();
  h.state.snapshot.terminal.value.items=[{id:'a',command:'pwd',state:'completed'},
                                         {id:'b',command:'ls -la',state:'completed'}];
  h.state.termQ='';
  expect(press(h,'ArrowUp')).toHaveBeenCalled();
  // Newest first: `items` is reversed for the feed, which is the order ↑ wants.
  expect(h.setState).toHaveBeenCalledWith(expect.objectContaining({termQ:'ls -la',termHistIdx:0}));
 });

 it('leaves ↑ alone mid-line, where it should move the caret',()=>{
  const h=host();h.state.termQ='pwd';
  expect(press(h,'ArrowUp',3)).not.toHaveBeenCalled();
  expect(h.setState).not.toHaveBeenCalled();
 });

 it('Esc interrupts what is running before it clears anything',()=>{
  const interrupt=vi.fn();
  const h=host();
  (h as any).terminal={interrupt};
  h.state.termNative={session:{active:{command:'sleep 100'},alive:true,ready:true}};
  press(h,'Escape');
  expect(interrupt).toHaveBeenCalled();
 });

 it('Esc clears the line when nothing is running',()=>{
  const h=host();h.state.termQ='half typed';
  press(h,'Escape');
  expect(h.setState).toHaveBeenCalledWith(expect.objectContaining({termQ:''}));
 });
});

describe('the statusline',()=>{
 it('leads with the reason nothing can run',()=>{
  const h=host();h.state.snapshot.terminal.value.uid=0;
  const segs=terminalModel(h).segments;
  expect(segs[0].id).toBe('blocked');
  expect(segs[0].text).toContain('runs as root');
  expect(segs[0].tone).toBe('bad');
 });

 it('carries the mode and keeps its caveat reachable',()=>{
  const h=host();h.state.workspace={name:'symbiot',sandboxReady:true};
  h.state.codingMode='acceptEdits';
  const mode=terminalModel(h).segments.find(s=>s.id==='mode');
  expect(mode?.text).toBe('apply edits');
  // The sentence that stops "apply edits" reading as "do anything".
  expect(mode?.title).toContain('always go through a plan you confirm');
 });

 it('flags a workspace where commands cannot be sandboxed',()=>{
  const h=host();h.state.workspace={name:'symbiot',sandboxReady:false,sandboxNote:'bubblewrap is not installed'};
  const seg=terminalModel(h).segments.find(s=>s.id==='nosandbox');
  expect(seg?.tone).toBe('warn');
  expect(seg?.title).toContain('bubblewrap');
 });
});
