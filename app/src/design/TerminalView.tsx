import {Fragment,useLayoutEffect,useRef,useState} from 'react';
import type {terminalModel} from './terminalModel';
import './styles/terminal.css';
import NativeTerminalPane from './NativeTerminalPane';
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
 return <div className="tui-answer">{out}</div>;
}
export function CommandOutput({output,state}:{output:string;state:string}) {
 const text=output.replace(/\x1b\][^\x07]*(?:\x07|\x1b\\)/g,'').replace(/\x1b\[[0-?]*[ -/]*[@-~]/g,'').replace(/\r\n/g,'\n');
 let pretty=text,format='text';
 if(text.trim().startsWith('{')||text.trim().startsWith('[')){try{pretty=JSON.stringify(JSON.parse(text),null,2);format='json'}catch{}}
 return <div className="tui-output" data-format={format}><pre>{pretty||<span className="tui-dim">{state==='running'?'running…':'no output'}</span>}</pre></div>;
}

/** One tool call the agent made, as a branch off its turn. */
function Step({step}:{step:any}) {
 const arg=step.args?.path??step.args?.command??step.args?.needle??'';
 return <div className="tui-row tui-step" data-failed={step.failed||undefined}>
  <span aria-hidden="true" className="tui-gutter">{step.failed?'✗':'⏺'}</span>
  <span><span className="tui-step-name">{step.name}</span>{arg&&<span className="tui-dim"> {String(arg)}</span>}
   {step.result&&<span className="tui-branch">⎿ {String(step.result).split('\n')[0].slice(0,120)}</span>}</span>
 </div>;
}

export default function TerminalView({model:m}:{model:Model}) {
 const feed=useRef<HTMLDivElement>(null),entry=useRef<HTMLTextAreaElement>(null),following=useRef(true);
 const tail=m.blocks.map(b=>b.id+':'+b.state+':'+b.output.length).join('|');
 useLayoutEffect(()=>{if(m.busy)following.current=true;if(following.current&&feed.current)feed.current.scrollTop=feed.current.scrollHeight;},[tail,m.busy]);
 useLayoutEffect(()=>{if(!m.nativeActive&&!m.busy&&!m.disabled)entry.current?.focus()},[m.nativeActive,m.busy,m.disabled,m.mode]);
 return <section className="tui" data-fullscreen={m.nativeFullScreen} aria-label="Terminal">
  {/* One line, not a page header: the path, the shell, and that writes are
      masked. A 20px <h1> is the thing that made this read as a web app. */}
  <div className="tui-head" hidden={m.nativeFullScreen}>
   <span className="tui-cwd" title={m.cwd}>{m.cwd}</span>
   <span className="tui-dim">{m.shell}</span>
   <span className="tui-head-end tui-dim">{m.native?'history masked':'secrets masked'}</span>
  </div>

  <div className="tui-feed" hidden={!!m.nativeActive&&!m.isAi} ref={feed} onScroll={e=>{const el=e.currentTarget;following.current=el.scrollHeight-el.scrollTop-el.clientHeight<100}}>
   {m.empty&&<div className="tui-hints">
    <p>{m.emptyText}</p>
    <p className="tui-dim">type a command, or just say what you want</p>
    <p className="tui-dim">/ for commands · # asks the AI · ! forces the shell</p>
   </div>}
   {m.blocks.map((b:any)=><article key={b.id} className="tui-turn" data-kind={b.kind} data-state={b.state} data-exit={b.exit_code} aria-label={b.kind==='command'?'Command result':'AI response'}>
    <div className="tui-row tui-turn-head">
     <span aria-hidden="true" className="tui-gutter">{GUTTER[b.kind as keyof typeof GUTTER]??'·'}</span>
     <pre className="tui-cmd">{b.cmd}</pre>
     <span className="tui-meta tui-dim">{b.exitText}{duration(b.duration)&&<> · {duration(b.duration)}</>}</span>
     {/* Real buttons, dim until wanted — a TUI look is the easy place to
         lose keyboard and screen-reader access. */}
     <span className="tui-actions">
      <button onClick={b.copy}>copy</button>
      {b.kind==='command'&&<><button disabled={m.running||m.busy} onClick={b.rerun}>rerun</button><button onClick={b.explain}>explain</button></>}
     </span>
    </div>
    {b.kind==='task'?<>
      {(b.steps??[]).filter((x:any)=>x.kind==='plan').slice(-1).map((x:any,i:number)=>
        <PlanView key={i} steps={x.steps} done={(b.steps??[]).filter((y:any)=>y.kind==='tool').length}/>)}
      {(b.steps??[]).filter((x:any)=>x.kind==='tool').map((x:any,i:number)=><Step key={i} step={x}/>)}
      {b.state==='running'&&<div className="tui-row"><span aria-hidden="true" className="tui-gutter">⏺</span><span role="status" className="tui-dim">working with {b.model}…</span></div>}
      {b.changeSet
        ?<ChangeSetView changeSet={b.changeSet} undoWarning={b.undoWarning} onApprove={b.approve} onUndo={b.undoChange}/>
        :b.output?<div className="tui-body"><FormattedAnswer text={b.output} review={m.review}/></div>:null}
    </>:b.kind==='ai'?<div className="tui-body">
      {b.state==='running'?<p role="status" className="tui-dim">thinking with {b.model}…</p>:<FormattedAnswer text={b.output} review={m.review}/>}
      <p className="tui-dim tui-note">suggestions only · commands need your approval</p>
    </div>:<CommandOutput output={b.output} state={b.state}/>}
   </article>)}
  </div>

  {m.native&&<div className="tui-live" hidden={!m.nativeActive||m.isAi}><div className="tui-live-bar" hidden={m.nativeFullScreen}><span className="tui-dim">running <code>{m.nativeCommand}</code></span><span><button onClick={()=>void m.native?.interrupt()}>Send Ctrl+C</button><button onClick={()=>void m.native?.close()}>Close session</button></span></div><NativeTerminalPane controller={m.native} connected={m.nativeConnected} active={m.nativeActive&&!m.isAi} theme={m.nativeTheme}/></div>}
  {m.nativeFullScreen&&<details className="tui-screen-menu"><summary aria-label="Terminal actions" title="Terminal actions">•••</summary><div><button onClick={m.askInstead}>Ask AI</button><button onClick={()=>void m.native?.interrupt()}>Send Ctrl+C</button><button onClick={()=>void m.native?.close()}>Close session</button></div></details>}

  <div className="tui-composer-wrap" hidden={m.nativeFullScreen}>
   {m.notice&&<p role="status" className="tui-notice">{m.notice}{m.nativeStarting&&<button className="tui-inline-btn" onClick={()=>void m.native?.close()}>Close session</button>}</p>}
   {(m.error||m.nativeError)&&<p id="terminal-error" role="alert" className="tui-error">{m.error||m.nativeError}</p>}

   {/* The slash menu, while the line is still being typed. */}
   {m.slashOpen&&!!m.slashItems.length&&<div className="tui-menu" role="listbox" aria-label="Commands">
    {m.slashItems.map(c=><button key={c.name} role="option" aria-selected={false} onClick={()=>m.runSlash('/'+c.name)}>
     <span className="tui-menu-name">/{c.name}</span>{c.takes&&<span className="tui-dim"> {c.takes}</span>}
     <span className="tui-menu-does tui-dim">{c.does}</span></button>)}
   </div>}

   {m.helpOpen&&<div className="tui-menu tui-help" role="dialog" aria-label="Commands and keys">
    {m.slashCommands.map(c=><div key={c.name}><span className="tui-menu-name">/{c.name}</span><span className="tui-menu-does tui-dim">{c.does}</span></div>)}
    {m.keys.map(([k,what])=><div key={k}><span className="tui-key">{k}</span><span className="tui-menu-does tui-dim">{what}</span></div>)}
    <button className="tui-inline-btn" onClick={m.closePanels}>close</button>
   </div>}

   {m.modeOpen&&<div className="tui-menu" role="dialog" aria-label="How changes are applied">
    {m.codingModes.map((o:any,i:number)=><button key={o.id} onClick={()=>{m.setCodingMode({target:{value:o.id}});m.closePanels()}} aria-pressed={m.codingMode===o.id}>
     <span className="tui-key">{i+1}</span><span className="tui-menu-name">{o.label}</span>
     <span className="tui-menu-does tui-dim">{o.note}</span></button>)}
    <p className="tui-dim tui-note">{m.codingCaveat}</p>
   </div>}

   {(!m.nativeActive||m.isAi)&&<div className="tui-box" data-route={m.isAi?'ai':'shell'}>
    <span aria-hidden="true" className="tui-gutter">{m.isAi?'✦':'❯'}</span>
    <textarea ref={entry} autoFocus rows={1} maxLength={8192} aria-label="Run a command, or say what you want" aria-describedby={m.error?'terminal-error terminal-help':'terminal-help'} disabled={m.disabled} value={m.q} onChange={m.setQ} onKeyDown={m.key} placeholder={m.placeholder} spellCheck={false}/>
   </div>}

   {/* The statusline. Everything that used to be a button row, a dropdown or
       a caption, on one line, in the order it matters. */}
   <div id="terminal-help" className="tui-status">
    {!!m.routeHint&&<span className="tui-route" data-route={m.isAi?'ai':'shell'} data-forced={m.routeForced||undefined} aria-live="polite">{m.routeHint}</span>}
    {m.segments.map(seg=>seg.act
      ?<button key={seg.id} className="tui-seg" data-tone={seg.tone} title={seg.title} onClick={seg.act}>{seg.text}</button>
      :<span key={seg.id} className="tui-seg" data-tone={seg.tone} title={seg.title}>{seg.text}</span>)}
    <span className="tui-status-end tui-dim">{m.nativeActive&&!m.isAi?'keys go to the running program · exit it to return':m.help}</span>
    {/* Kept for mouse and screen-reader users; the keyboard path is ⏎. */}
    <button className="tui-run" onClick={m.run} disabled={m.runDisabled}>{m.busy?(m.isAi?'thinking…':'running…'):'⏎ '+(m.isAi?'ask':'run')}</button>
   </div>
  </div>
 </section>;
}
