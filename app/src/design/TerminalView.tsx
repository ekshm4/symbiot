import {Fragment,useLayoutEffect,useRef,useState} from 'react';
import type {terminalModel} from './terminalModel';
import './styles/terminal.css';
import NativeTerminalPane from './NativeTerminalPane';
import {ChangeSetView,PlanView} from './DiffView';
type Model=ReturnType<typeof terminalModel>;
// A TUI has no icon set. Every glyph below is plain Unicode that any mono
// font carries — nerd fonts are not bundled, and faking them gives tofu.
const GUTTER={command:'❯',ai:'✦',task:'✦'} as const;
function duration(ms:number|null|undefined){return typeof ms==='number'&&Number.isFinite(ms)?ms<1000?Math.round(ms)+' ms':(ms/1000).toFixed(1)+' s':'';}
function Inline({text}:{text:string}) {return <>{text.split(/(\x60[^\x60]+\x60|\*\*[^*]+\*\*)/g).map((part,i)=>part.startsWith(String.fromCharCode(96))?<code key={i}>{part.slice(1,-1)}</code>:part.startsWith('**')?<strong key={i}>{part.slice(2,-2)}</strong>:<Fragment key={i}>{part}</Fragment>)}</>;}
function Code({text,language,review}:{text:string;language:string;review:(s:string)=>void}){
 const[copied,setCopied]=useState(false);const shell=['bash','sh','shell','zsh','console'].includes(language.toLowerCase());
 return <div className="tui-code"><pre><code>{text}</code></pre><div className="tui-code-keys"><span>{language||'code'}</span><button onClick={()=>{void navigator.clipboard.writeText(text).then(()=>{setCopied(true);setTimeout(()=>setCopied(false),1500)}).catch(()=>{})}}>{copied?'copied':'copy'}</button>{shell&&text.length<=8192&&<button onClick={()=>review(text)}>Review command</button>}</div></div>;
}

export function FormattedAnswer({text,review}:{text:string;review:(s:string)=>void}) {
 const lines=text.slice(0,65536).split('\n'),out=[];let i=0;
 while(i<lines.length){const line=lines[i];const fence=line.match(/^\x60{3}([a-zA-Z0-9_-]*)\s*$/);
  if(fence){const body=[];i++;while(i<lines.length&&!/^\x60{3}\s*$/.test(lines[i]))body.push(lines[i++]);i++;out.push(<Code key={out.length} text={body.join('\n')} language={fence[1]} review={review}/>);continue;}
  if(!line.trim()){i++;continue;}
  if(/^#{1,4}\s/.test(line)){out.push(<h3 key={out.length}><Inline text={line.replace(/^#+\s/,'')}/></h3>);i++;continue;}
  if(/^\s*[-*]\s/.test(line)){const items=[];while(i<lines.length&&/^\s*[-*]\s/.test(lines[i]))items.push(lines[i++].replace(/^\s*[-*]\s/,''));out.push(<ul key={out.length}>{items.map((t,n)=><li key={n}><Inline text={t}/></li>)}</ul>);continue;}
  if(/^\d+[.)]\s/.test(line)){const items=[];while(i<lines.length&&/^\d+[.)]\s/.test(lines[i]))items.push(lines[i++].replace(/^\d+[.)]\s/,''));out.push(<ol key={out.length}>{items.map((t,n)=><li key={n}><Inline text={t}/></li>)}</ol>);continue;}
  const paragraph=[line];i++;while(i<lines.length&&lines[i].trim()&&!/^([#*-]|\d+[.)]|\x60{3})/.test(lines[i]))paragraph.push(lines[i++]);out.push(<p key={out.length}><Inline text={paragraph.join('\n')}/></p>);
 }
 return <div className="tui-answer">{out}</div>;
}
export function CommandOutput({output,state}:{output:string;state:string}) {
 const text=output.replace(/\x1b\][^\x07]*(?:\x07|\x1b\\)/g,'').replace(/\x1b\[[0-?]*[ -/]*[@-~]/g,'').replace(/\r\n/g,'\n');
 let pretty=text,format='text';
 if(text.trim().startsWith('{')||text.trim().startsWith('[')){try{pretty=JSON.stringify(JSON.parse(text),null,2);format='json'}catch{}}
 return <div className="tui-output" data-format={format}><pre>{pretty||<span className="tui-dim">{state==='running'?'running…':'no output'}</span>}</pre></div>;
}

function ToolStep({step}:{step:any}) {
 const detail=step.args?.path??step.args?.command??step.args?.needle??'';
 return <div className="tui-row tui-step" data-failed={step.failed||undefined}>
  <span aria-hidden="true" className="tui-gutter">{step.failed?'✗':'⏺'}</span>
  <span><span className="tui-step-name">{step.name}</span>{detail&&<span className="tui-dim"> {String(detail)}</span>}
   {step.result&&<span className="tui-branch">⎿ {String(step.result).split('\n')[0].slice(0,120)}</span>}</span>
 </div>;
}

export default function TerminalView({model:m}:{model:Model}) {
 const feed=useRef<HTMLDivElement>(null),entry=useRef<HTMLTextAreaElement>(null),following=useRef(true);
 const tail=m.blocks.map(b=>b.id+':'+b.state+':'+b.output.length).join('|');
 useLayoutEffect(()=>{if(m.busy)following.current=true;if(following.current&&feed.current)feed.current.scrollTop=feed.current.scrollHeight;},[tail,m.busy]);
 useLayoutEffect(()=>{if(!m.nativeActive&&!m.busy&&!m.disabled)entry.current?.focus()},[m.nativeActive,m.busy,m.disabled,m.mode]);
 return <section className="tui" data-fullscreen={m.nativeFullScreen} aria-label={m.codingView ? "Coding Agent" : "Terminal"}>
  <div className="tui-head" hidden={m.nativeFullScreen}>
   <h1>{m.codingView ? "Coding Agent" : "Terminal"}</h1><span>{m.machine}</span>{m.cwd && <span className="tui-cwd" title={m.cwd}>{m.cwd}</span>}
   <span className="tui-dim">{m.shell}</span>
   <span className="tui-head-end tui-dim">{m.native?'history masked':'secrets masked'}</span>
  </div>
  <div className="tui-feed" hidden={!!m.nativeActive&&!m.isAi} ref={feed} onScroll={e=>{const el=e.currentTarget;following.current=el.scrollHeight-el.scrollTop-el.clientHeight<100}}>
   {m.empty&&<div className="tui-hints"><p>{m.emptyText}</p><p className="tui-dim">{m.codingView ? "Open a workspace to plan or review changes." : "Choose Command to run it, or Ask AI for help."}</p></div>}
   {m.blocks.map((b:any)=><article key={b.id} className="tui-turn" data-kind={b.kind} data-state={b.state} data-exit={b.exit_code} aria-label={b.kind==='command'?'Command result':b.kind==='task'?'Coding task':'AI response'}>
    <div className="tui-row tui-turn-head">
     <span aria-hidden="true" className="tui-gutter">{GUTTER[b.kind as keyof typeof GUTTER]??'·'}</span>
     <pre className="tui-cmd">{b.cmd}</pre>
     <span className="tui-meta tui-dim">{b.exitText}{duration(b.duration)&&<> · {duration(b.duration)}</>}</span>
     <span className="tui-actions"><button onClick={b.copy}>{b.kind==='command'?'Copy command':'Copy response'}</button>
      {b.kind==='command'&&<><button disabled={m.running||m.busy} onClick={b.rerun}>Run again</button><button onClick={b.explain}>Explain with AI</button></>}
     </span>
    </div>
    {b.kind==='task'?<>
      {(b.steps??[]).filter((step:any)=>step.kind==='plan').slice(-1).map((step:any,i:number)=><PlanView key={i} steps={step.steps} done={(b.steps??[]).filter((item:any)=>item.kind==='tool').length}/>)}
      {(b.steps??[]).filter((step:any)=>step.kind==='tool').map((step:any,i:number)=><ToolStep key={i} step={step}/>)}
      {b.state==='running'&&<div className="tui-body tui-dim" role="status">Working with {b.model}…</div>}
      {b.changeSet?<ChangeSetView changeSet={b.changeSet} undoWarning={b.undoWarning} onApprove={b.approve} onReject={b.reject} onUndo={b.undoChange}/>:b.output&&b.state!=='running'?<div className="tui-body"><FormattedAnswer text={b.output} review={m.review}/></div>:null}
    </>:b.kind==='ai'?<div className="tui-body">
      {b.state==='running'?<p role="status" className="tui-dim">Thinking with {b.model}…</p>:<FormattedAnswer text={b.output} review={m.review}/>}
      <p className="tui-dim tui-note">Suggestions only · commands require your approval</p>
    </div>:<CommandOutput output={b.output} state={b.state}/>}
   </article>)}
  </div>
  {m.native&&<div className="tui-live" hidden={!m.nativeActive||m.isAi}><div className="tui-live-bar" hidden={m.nativeFullScreen}><span className="tui-dim">running <code>{m.nativeCommand}</code></span><span><button onClick={()=>void m.native?.interrupt()}>Send Ctrl+C</button><button onClick={()=>void m.native?.close()}>Close session</button></span></div><NativeTerminalPane controller={m.native} connected={m.nativeConnected} active={m.nativeActive&&!m.isAi} theme={m.nativeTheme}/></div>}
  {m.nativeFullScreen&&<details className="tui-screen-menu"><summary aria-label="Terminal actions" title="Terminal actions">•••</summary><div><button onClick={()=>m.setMode('ai')}>Ask AI</button><button onClick={()=>void m.native?.interrupt()}>Send Ctrl+C</button><button onClick={()=>void m.native?.close()}>Close session</button></div></details>}
  <div className="tui-composer-wrap" hidden={m.nativeFullScreen}>
   {m.notice&&<p role="status" className="tui-notice">{m.notice}{m.windowsDesktop&&<button className="tui-inline-btn" onClick={m.settings}>Open Settings</button>}{m.nativeStarting&&<button className="tui-inline-btn" onClick={()=>void m.native?.close()}>Close session</button>}</p>}
   {(m.error||m.nativeError)&&<p id="terminal-error" role="alert" className="tui-error">{m.error||m.nativeError}</p>}
   <div role="group" aria-label="Terminal input mode" className="tui-mode">
    {!m.codingView && <><button type="button" aria-pressed={!m.isAi} onClick={()=>m.setMode('command')}>Command</button>
    <button type="button" aria-pressed={m.mode==='ai'} onClick={()=>m.setMode('ai')}>Ask AI</button></>}
    {m.codingView && <><button type="button" aria-pressed={m.mode==='plan'} onClick={()=>m.setMode('plan')}>Plan</button>
    <button type="button" aria-pressed={m.mode==='build'} onClick={()=>m.setMode('build')}>Build</button></>}
    <span className="tui-dim">{m.detail}</span>
   </div>
   {(m.mode==='plan'||m.mode==='build')&&<div className="tui-workspace">{m.workspace?<><span title={m.workspace.root}>Workspace: {m.workspace.name}{m.remote?' · remote':''}</span><button onClick={m.closeWorkspace}>Close workspace</button></>:<><span>No coding workspace open</span>{m.remote&&<input aria-label="Remote project folder" placeholder="/home/user/project" value={m.remoteWorkspacePath} onChange={m.setRemoteWorkspacePath}/>}<button onClick={m.openWorkspace} disabled={!m.canOpenWorkspace}>{m.remote?'Open remote folder':'Use current folder'}</button></>}</div>}
   {(m.mode==='plan'||m.mode==='build')&&<label className="tui-workspace">Changes <select aria-label="Coding permission" value={m.codingPermissionMode} onChange={m.setCodingPermissionMode} disabled={m.busy}>{m.codingModes.map(mode=><option key={mode.id} value={mode.id}>{mode.label}</option>)}</select><span className="tui-dim">{m.codingModes.find(mode=>mode.id===m.codingPermissionMode)?.note}</span></label>}
   {(!m.nativeActive||m.isAi)&&<div className="tui-box" data-route={m.isAi?'ai':'shell'}>
    <span aria-hidden="true" className="tui-gutter">{m.isAi?'✦':'❯'}</span>
    <textarea ref={entry} autoFocus rows={1} maxLength={8192} aria-label={m.mode==='plan'?'Coding plan':m.mode==='build'?'Coding task':m.isAi?'Prompt to AI':'Terminal command'} aria-describedby={m.error?'terminal-error terminal-help':'terminal-help'} disabled={m.disabled} value={m.q} onChange={m.setQ} onKeyDown={m.key} placeholder={m.mode==='plan'?'What should the coding agent plan?':m.mode==='build'?'What should the coding agent build?':m.isAi?'Ask anything about your system…':'Type a command…'} spellCheck={false}/>
   </div>}
   <div id="terminal-help" className="tui-status">
    <span className="tui-status-end tui-dim">{m.nativeActive&&!m.isAi?'Keys go to the running program · exit it to return':m.help}</span>
    {m.isAi&&<button className="tui-settings" onClick={m.settings}>Model settings</button>}
    <button className="tui-run" onClick={m.run} disabled={m.runDisabled}>{m.busy?(m.isAi?'Working…':'Running…'):m.mode==='plan'?'Plan':m.mode==='build'?'Build':m.isAi?'Ask AI':'Run'}</button>
   </div>
  </div>
 </section>;
}
