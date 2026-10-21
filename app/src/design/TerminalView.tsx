import {Fragment,useLayoutEffect,useRef,useState} from 'react';
import type {terminalModel} from './terminalModel';
import './styles/terminal.css';
import NativeTerminalPane from './NativeTerminalPane';
type Model=ReturnType<typeof terminalModel>;
const icon=(name:string)=><span aria-hidden="true" className="terminal-icon" style={{maskImage:'url(/icons/'+name+'.svg)'}}/>;
function duration(ms:number|null|undefined){return typeof ms==='number'&&Number.isFinite(ms)?ms<1000?Math.round(ms)+' ms':(ms/1000).toFixed(1)+' s':'';}
function Inline({text}:{text:string}) {return <>{text.split(/(\x60[^\x60]+\x60|\*\*[^*]+\*\*)/g).map((part,i)=>part.startsWith(String.fromCharCode(96))?<code key={i}>{part.slice(1,-1)}</code>:part.startsWith('**')?<strong key={i}>{part.slice(2,-2)}</strong>:<Fragment key={i}>{part}</Fragment>)}</>;}
function Code({text,language,review}:{text:string;language:string;review:(s:string)=>void}){
 const[copied,setCopied]=useState(false);const shell=['bash','sh','shell','zsh','console'].includes(language.toLowerCase());
 return <div className="terminal-code"><div className="terminal-code-bar"><span>{language||'Code'}</span><span><button onClick={()=>{void navigator.clipboard.writeText(text).then(()=>{setCopied(true);setTimeout(()=>setCopied(false),1500)}).catch(()=>{})}}>{copied?'Copied':'Copy'}</button>{shell&&text.length<=8192&&<button onClick={()=>review(text)}>Review command {icon('arrow-up-right')}</button>}</span></div><pre><code>{text}</code></pre></div>;
}
import {ChangeSetView, PlanView} from './DiffView';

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
 return <div className="terminal-answer">{out}</div>;
}
export function CommandOutput({output,state}:{output:string;state:string}) {
 const text=output.replace(/\x1b\][^\x07]*(?:\x07|\x1b\\)/g,'').replace(/\x1b\[[0-?]*[ -/]*[@-~]/g,'').replace(/\r\n/g,'\n');
 let pretty=text,format='text';
 if(text.trim().startsWith('{')||text.trim().startsWith('[')){try{pretty=JSON.stringify(JSON.parse(text),null,2);format='json'}catch{}}
 return <div className="terminal-command-output" data-format={format}>{format==='json'&&<span className="terminal-format">JSON</span>}<pre>{pretty||<span className="terminal-muted">{state==='running'?'Running… Output appears when the command finishes.':'Command completed without output.'}</span>}</pre></div>;
}
export default function TerminalView({model:m}:{model:Model}) {
 const feed=useRef<HTMLDivElement>(null),entry=useRef<HTMLTextAreaElement>(null),following=useRef(true);
 const tail=m.blocks.map(b=>b.id+':'+b.state+':'+b.output.length).join('|');
 useLayoutEffect(()=>{if(m.busy)following.current=true;if(following.current&&feed.current)feed.current.scrollTop=feed.current.scrollHeight;},[tail,m.busy]);
 useLayoutEffect(()=>{if(!m.nativeActive&&!m.busy&&!m.disabled)entry.current?.focus()},[m.nativeActive,m.busy,m.disabled,m.mode]);
 return <section className="warp-terminal" data-fullscreen={m.nativeFullScreen} aria-label="Terminal">
  <header className="terminal-topbar" hidden={m.nativeFullScreen}><div><h1>Terminal <span className="terminal-session-dot"/></h1><div className="terminal-location">{icon('folder')}<span title={m.cwd}>{m.cwd}</span><span className="terminal-shell">{m.shell}</span></div></div><span className="terminal-private">{icon('lock')} {m.native?'Saved history masked':'Secrets masked'}</span></header>
  <div className="terminal-feed" hidden={!!m.nativeActive&&!m.isAi} ref={feed} onScroll={e=>{const el=e.currentTarget;following.current=el.scrollHeight-el.scrollTop-el.clientHeight<100}}>
   {m.empty&&<div className="terminal-empty"><span className="terminal-empty-symbol">{icon('terminal')}</span><h2>A command, or a conversation.</h2><p>{m.emptyText}</p><div><span>{icon('terminal')} Command runs on this computer</span><span>{icon('sparkles')} Ask AI explains and suggests</span></div></div>}
   {m.blocks.map((b:any)=><article key={b.id} className="terminal-block" data-kind={b.kind} data-state={b.state} data-exit={b.exit_code} aria-label={b.kind==='ai'?'AI response':'Command result'}>
    <div className="terminal-block-meta"><span className="terminal-block-kind">{icon(b.kind==='ai'?'sparkles':'terminal')}{b.kind==='ai'?'AI assistant':'Command'}{b.kind==='ai'&&b.model&&<span className="terminal-model">{b.model}</span>}</span><span className="terminal-block-time">{b.header}<span>{duration(b.duration)}</span></span><span className="terminal-status" data-good={b.exit_code===0||b.state==='completed'&&b.kind==='ai'}>{b.exitText}</span><div className="terminal-block-actions"><button aria-label={b.kind==='ai'?'Copy response':'Copy command'} title={b.kind==='ai'?'Copy response':'Copy command'} onClick={b.copy}>{icon('copy')}</button>{b.kind==='command'&&<><button disabled={m.running||m.busy} aria-label="Run again" title="Run again" onClick={b.rerun}>{icon('rotate-cw')}</button><button aria-label="Explain with AI" title="Explain with AI" onClick={b.explain}>{icon('sparkles')}</button></>}</div></div>
    <div className="terminal-block-input"><span aria-hidden="true" className="terminal-prompt">{b.kind==='ai'?'✦':'❯'}</span><pre>{b.cmd}</pre></div>
    {b.kind==='task'?<div className="terminal-ai-output">
      {/* The plan and each step as they happen: an agent that works in
          silence is one nobody can interrupt. */}
      {(b.steps??[]).filter((x:any)=>x.kind==='plan').slice(-1).map((x:any,i:number)=>
        <PlanView key={i} steps={x.steps} done={(b.steps??[]).filter((y:any)=>y.kind==='tool').length}/>)}
      {(b.steps??[]).filter((x:any)=>x.kind==='tool').map((x:any,i:number)=>
        <p key={i} className="terminal-muted terminal-task-step" data-failed={x.failed||undefined}>
          {x.failed?'✕':'·'} {x.name}{x.args?.path?' '+x.args.path:''}{x.args?.needle?' “'+x.args.needle+'”':''}
        </p>)}
      {b.state==='running'&&<p role="status" className="terminal-muted">Working with {b.model}…</p>}
      {b.changeSet
        ?<ChangeSetView changeSet={b.changeSet} undoWarning={b.undoWarning}
                        onApprove={b.approve} onUndo={b.undoChange}/>
        :b.output?<FormattedAnswer text={b.output} review={m.review}/>:null}
      <span className="terminal-ai-note">Nothing runs or changes until you approve it</span>
    </div>:b.kind==='ai'?<div className="terminal-ai-output">{b.state==='running'?<p role="status" className="terminal-muted">Thinking with {b.model}…</p>:<FormattedAnswer text={b.output} review={m.review}/>}<span className="terminal-ai-note">Suggestions only · commands require your approval</span></div>:<CommandOutput output={b.output} state={b.state}/>}
   </article>)}
  </div>
  {m.native&&<div className="terminal-live" hidden={!m.nativeActive||m.isAi}><div className="terminal-live-bar" hidden={m.nativeFullScreen}><span>Running <code>{m.nativeCommand}</code></span><span><button onClick={()=>void m.native?.interrupt()}>Send Ctrl+C</button><button onClick={()=>void m.native?.close()}>Close session</button></span></div><NativeTerminalPane controller={m.native} connected={m.nativeConnected} active={m.nativeActive&&!m.isAi} theme={m.nativeTheme}/></div>}
  {m.nativeFullScreen&&<details className="terminal-screen-menu"><summary aria-label="Terminal actions" title="Terminal actions">•••</summary><div><button onClick={m.askInstead}>Ask AI</button><button onClick={()=>void m.native?.interrupt()}>Send Ctrl+C</button><button onClick={()=>void m.native?.close()}>Close session</button></div></details>}
  <div className="terminal-composer-wrap" hidden={m.nativeFullScreen}>
   {m.notice&&<p role="status" className="terminal-notice">{m.notice}{m.nativeStarting&&<button className="terminal-startup-close" onClick={()=>void m.native?.close()}>Close session</button>}</p>}{(m.error||m.nativeError)&&<p id="terminal-error" role="alert" className="terminal-error">{m.error||m.nativeError}</p>}
   <div className="terminal-composer" data-mode={m.mode}>
    <div className="terminal-workspace">
     {m.workspace
       ?<><span className="terminal-workspace-name">Working in <code>{m.workspace.name}</code></span>
          {!m.workspace.sandboxReady&&<span className="terminal-workspace-warn" title={m.workspace.sandboxNote}>commands cannot be sandboxed here</span>}
          <label className="terminal-workspace-mode">Changes
           <select value={m.codingMode} onChange={m.setCodingMode} title={m.codingModeNote}>
            {m.codingModes.map((o:any)=><option key={o.id} value={o.id}>{o.label}</option>)}
           </select></label>
          <button className="ek-btn" data-variant="ghost" onClick={m.closeWorkspace}>Stop working here</button></>
       :<><span className="terminal-muted">Ask a question, or open this folder to let the agent work in it.</span>
          <button className="ek-btn" data-variant="secondary" disabled={!m.workspaceCwd} onClick={m.openWorkspace}>Work in {m.workspaceCwd?m.workspaceCwd.split('/').pop():'this folder'}</button></>}
    </div>
    {m.workspace&&<p className="terminal-workspace-caveat">{m.codingCaveat}</p>}
    <div className="terminal-composer-top">{/* One input: the chip says where this line is going, before Enter. */}
     <span className="terminal-route" data-route={m.isAi?'ai':'shell'} data-forced={m.routeForced||undefined} aria-live="polite">{m.routeHint}</span>
     <span className="terminal-composer-detail">{m.detail}</span></div>
    {(!m.nativeActive||m.isAi)&&<div className="terminal-entry"><span aria-hidden="true" className="terminal-prompt">{m.isAi?'✦':'❯'}</span><textarea ref={entry} autoFocus rows={2} maxLength={8192} aria-label="Run a command, or say what you want"  aria-describedby={m.error?'terminal-error terminal-help':'terminal-help'} disabled={m.disabled} value={m.q} onChange={m.setQ} onKeyDown={m.key} placeholder={m.placeholder} spellCheck={false}/><button className="terminal-submit" onClick={m.run} disabled={m.runDisabled}>{m.busy?(m.isAi?'Thinking…':'Running…'):m.isAi?'Ask AI':'Run'}{icon(m.isAi?'arrow-up':'corner-down-left')}</button></div>}
    <div id="terminal-help" className="terminal-composer-help"><span>{m.nativeActive&&!m.isAi?'Keyboard input goes to the running program · exit it to return here':m.help}</span>{m.isAi&&<button onClick={m.settings}>Model settings {icon('arrow-up-right')}</button>}</div>
   </div>
  </div>
 </section>;
}
