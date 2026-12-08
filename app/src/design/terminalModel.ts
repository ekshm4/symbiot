import type {Host} from './models';
import type {Row} from './runtime';
import {isWindowsDesktop} from './desktop';
import {TONE} from './static';
import {MODES,type Mode as CodingMode} from '../services/coding/permissions';
export function terminalModel(h:Host) {
    const s=h.state,snap=s.snapshot,resource=snap.terminal;
    const codingView=s.screen==='coding';
    const mode=codingView && s.termMode!=='build' ? 'plan' : s.termMode??'command';
    const isAi=mode!=='command',isCoding=mode==='plan'||mode==='build';
    const windowsDesktop=isWindowsDesktop();
    const machine=snap.target?.kind==='ssh' ? snap.target.host : snap.hostname;
    const commands:Row[]=[...(resource.value.items??[])].reverse();
    const remote=snap.target?.kind==='ssh';
    const native=h.terminal,nativeState=s.termNative,active=nativeState?.session?.active;
    const nativeStarting=!!nativeState?.session?.alive&&!nativeState.session.ready&&!active;
    const running=!!active||commands.some(c=>c.state==='running'||c.state==='authorized');
    const blocked=windowsDesktop?'Native Terminal is unavailable in this Windows build.':snap.connection!=='connected'?'Connect to the Agent to run a command.':remote?(native?'':'Remote SSH shell requires the desktop app.'):resource.state==='loading'?'Loading command history…':resource.state!=='ready'?'The connected Agent does not provide the command service.':resource.value.uid===0&&!native?'This Agent runs as root and cannot run ordinary terminal commands. Connect to the unprivileged GPT development Agent.':snap.status?.active_profile==='read-only'?'Commands are disabled by the read-only profile. You can change the execution profile in Settings.':'';
    const codingBlocked=isCoding?(!h.terminal?(windowsDesktop?'Coding Agent is unavailable in this Windows build.':'Plan and Build require the desktop app.'):!s.workspace?'Open a project folder as a coding workspace first.':''):'';
    const busy=isAi?!!s.termAiBusy:!!s.termBusy||!!s.planBusy||!!s.confirm||running||nativeStarting;
    const commandBlocks=commands.map(c=>({id:c.id,kind:'command',cmd:c.command,output:String(c.output??''),state:c.state,started:c.started,cwd:c.cwd,exit_code:c.exit_code,
        duration:c.started&&c.finished?Math.max(0,Date.parse(c.finished)-Date.parse(c.started)):null,
        header:(c.started?new Date(c.started).toLocaleTimeString():'—'),hasExit:c.state!=='running',exitText:c.state==='running'?'Running':c.exit_code==null?c.state:c.exit_code===0?'Completed':'exit '+c.exit_code,
        exitC:c.exit_code===0?TONE.success:TONE.warning,lines:String(c.output||(c.state==='running'?'Running… Output appears when the command finishes.':'No output.')).split('\n').map((v:string,i:number)=>({id:i,k:'',v,plain:true,masked:false})),
        copy:()=>void navigator.clipboard.writeText(c.command).catch(()=>{}),rerun:()=>h.runCommand(c.command,'command'),explain:()=>h.runCommand('Explain this command and its redacted output:\n'+c.command+'\n'+c.output,'ai')}));
    const aiBlocks=(s.termAi??[]).map((b:Row)=>({...b,kind:b.kind==='task'?'task':'ai',cmd:b.prompt,
        approve:b.changeSet?()=>h.applyChangeSet?.(b.id,b.changeSet.id):undefined,
        undoChange:b.changeSet?()=>h.undoChangeSet?.(b.id,b.changeSet.id):undefined,
        reject:b.changeSet?()=>h.rejectChangeSet?.(b.id):undefined,header:new Date(b.started).toLocaleTimeString(),exitText:b.state==='running'?'Thinking':b.state==='completed'?'Answered':b.state,
        duration:b.finished?Date.parse(b.finished)-Date.parse(b.started):null,copy:()=>void navigator.clipboard.writeText(b.output).catch(()=>{})}));
    const blocks=[...commandBlocks,...aiBlocks].sort((a,b)=>(Date.parse(a.started)||0)-(Date.parse(b.started)||0));
    return {codingView,machine,windowsDesktop,native,nativeStarting,nativeConnected:snap.connection==='connected',nativeActive:!!active,nativeFullScreen:!!active&&!!nativeState?.alternate&&!isAi,nativeCommand:active?.command,nativeTheme:s.theme,nativeError:nativeState?.error??'',cwd:nativeState?.session?.cwd??resource.value.cwd??'',shell:resource.value.shell??'',blocks,isAi,mode,q:s.termQ,
        setMode:(mode:'command'|'ai'|'plan'|'build')=>h.setState({termMode:mode,termError:''}),
        workspace:s.workspace??null,remoteWorkspacePath:s.remoteWorkspacePath??'',remote,
        codingModes:MODES,codingPermissionMode:s.codingPermissionMode??'ask',
        setCodingPermissionMode:(e:any)=>h.setState({codingPermissionMode:e.target.value as CodingMode}),
        setRemoteWorkspacePath:(e:any)=>h.setState({remoteWorkspacePath:e.target.value,termError:''}),
        canOpenWorkspace:!!h.terminal&&(!remote||snap.connection==='connected'),
        openWorkspace:()=>h.openWorkspace?.(remote?s.remoteWorkspacePath??'':nativeState?.session?.cwd??resource.value.cwd??''),
        closeWorkspace:()=>h.closeWorkspace?.(),codingBlocked,
        error:s.termError||'',notice:isCoding?codingBlocked:isAi?'':blocked||(nativeStarting?'Loading your shell configuration…':''),empty:!blocks.length,emptyText:'Your commands and AI answers, one block at a time.',
        help:isCoding?s.termMode==='plan'?'Plan reads this folder and proposes steps; it changes nothing.':'Build proposes file changes for your review.':isAi?'Ask a question. AI suggestions never run by themselves.':running?'Command is running · output appears when it finishes':'Enter runs your command · Shift + Enter adds a line',
        detail:windowsDesktop&&!isAi?'':isAi?(s.settings?.assistant?.model||'Choose an AI model in Settings'):remote?'SSH shell · '+(snap.connectionIdentity?.address??'remote machine'):native?'Live local session':'Local user · 20-second command limit',
        disabled:busy||(isCoding?!!codingBlocked:!isAi&&!!blocked),runDisabled:busy||(isCoding?!!codingBlocked:!isAi&&!!blocked)||!s.termQ?.trim(),busy,running,
        setQ:(e:any)=>h.setState({termQ:e.target.value,termError:''}),
        key:(e:any)=>{if(e.key==='Enter'&&!e.shiftKey&&!e.nativeEvent?.isComposing&&!e.isComposing){e.preventDefault();if(!busy&&(isCoding?!codingBlocked:isAi||!blocked))h.runCommand();}},
        run:()=>{if(!busy&&(isCoding?!codingBlocked:isAi||!blocked))h.runCommand();},
        review:(command:string)=>h.reviewTerminalCommand?h.reviewTerminalCommand(command):h.propose('Review AI-suggested command',[{tool:'terminal.run',args:{command}}],undefined,'copilot_draft'),
        settings:()=>h.go('settings')
    };
}
