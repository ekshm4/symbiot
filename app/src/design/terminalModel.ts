import { MODES, modeCaveat } from '../services/coding/permissions';
import type {Host} from './models';
import type {Row} from './runtime';
import {TONE} from './static';
import {hint, route} from './routing';
export function terminalModel(h:Host) {
    const s=h.state,snap=s.snapshot,resource=snap.terminal;
    // One input. Where this line WOULD go, decided locally as it is typed,
    // so the chip can say so before Enter (behaviour 2).
    const decided=route(s.termQ??'',h.routingWorld?.()??{commands:new Set(),aliases:new Set()});
    const isAi=decided.route==='ai'&&!!(s.termQ??'').trim();
    const commands:Row[]=[...(resource.value.items??[])].reverse();
    const native=h.terminal,nativeState=s.termNative,active=nativeState?.session?.active;
    const nativeStarting=!!nativeState?.session?.alive&&!nativeState.session.ready&&!active;
    const running=!!active||commands.some(c=>c.state==='running'||c.state==='authorized');
    // Not "Connect to the Agent" when the App is pointed at ANOTHER machine:
    // there may be a perfectly healthy Agent here, and the reason the terminal
    // is dead is the machine selector, not the daemon. The runtime's own error
    // already names the machine and the socket, so it is shown rather than
    // replaced.
    const elsewhere=snap.connection!=='connected'&&!!snap.error&&/machine `/.test(snap.error);
    const blocked=elsewhere?snap.error:snap.connection!=='connected'?(snap.error||'Connect to the Agent to run a command.'):resource.state==='loading'?'Loading command history…':resource.state!=='ready'?resource.error||'The connected Agent does not provide the command service.':resource.value.uid===0?'This Agent runs as root and cannot run ordinary terminal commands. Connect to the unprivileged GPT development Agent.':snap.status?.active_profile==='read-only'?'Commands are disabled by the read-only profile. You can change the execution profile in Settings.':'';
    const busy=isAi?!!s.termAiBusy:!!s.termBusy||!!s.planBusy||!!s.confirm||running||nativeStarting;
    const commandBlocks=commands.map(c=>({id:c.id,kind:'command',cmd:c.command,output:String(c.output??''),state:c.state,started:c.started,cwd:c.cwd,exit_code:c.exit_code,
        duration:c.started&&c.finished?Math.max(0,Date.parse(c.finished)-Date.parse(c.started)):null,
        header:(c.started?new Date(c.started).toLocaleTimeString():'—'),hasExit:c.state!=='running',exitText:c.state==='running'?'Running':c.exit_code==null?c.state:c.exit_code===0?'Completed':'exit '+c.exit_code,
        exitC:c.exit_code===0?TONE.success:TONE.warning,lines:String(c.output||(c.state==='running'?'Running… Output appears when the command finishes.':'No output.')).split('\n').map((v:string,i:number)=>({id:i,k:'',v,plain:true,masked:false})),
        copy:()=>void navigator.clipboard.writeText(c.command).catch(()=>{}),rerun:()=>h.runCommand(c.command,'command'),explain:()=>h.runCommand('Explain this command and its redacted output:\n'+c.command+'\n'+c.output,'ai')}));
    const aiBlocks=(s.termAi??[]).map((b:Row)=>({...b,kind:b.kind==='task'?'task':'ai',cmd:b.prompt,
        approve:b.changeSet?()=>h.applyChangeSet?.(b.id,b.changeSet.id):undefined,
        undoChange:b.changeSet?()=>h.undoChangeSet?.(b.id,b.changeSet.id):undefined,header:new Date(b.started).toLocaleTimeString(),exitText:b.state==='running'?'Thinking':b.state==='completed'?'Answered':b.state,
        duration:b.finished?Date.parse(b.finished)-Date.parse(b.started):null,copy:()=>void navigator.clipboard.writeText(b.output).catch(()=>{})}));
    const blocks=[...commandBlocks,...aiBlocks].sort((a,b)=>(Date.parse(a.started)||0)-(Date.parse(b.started)||0));
    return {native,nativeStarting,nativeConnected:snap.connection==='connected',nativeActive:!!active,nativeFullScreen:!!active&&!!nativeState?.alternate&&!isAi,nativeCommand:active?.command,nativeTheme:s.theme,nativeError:nativeState?.error??'',cwd:nativeState?.session?.cwd??resource.value.cwd??'Workspace',shell:resource.value.shell??'bash',blocks,isAi,mode:isAi?'ai':'command',q:s.termQ,
        // The routing chip: "→ shell" or "→ AI", and nothing at all on an
        // empty line, where there is no decision to report yet.
        routeHint:(s.termQ??'').trim()?hint(decided):'',
        routeForced:decided.forced,
        // From the full-screen menu, where there is no composer to type in:
        // put the AI override in the box so the next line goes to the model.
        askInstead:()=>h.setState({termQ:'#',termError:''}),
        // The workspace: what turns a question into a task. Explicit, because
        // opening one is what decides where an agent may write.
        workspace:s.workspace??null,
        workspaceCwd:nativeState?.session?.cwd??resource.value.cwd??'',
        openWorkspace:()=>h.openWorkspace?.(nativeState?.session?.cwd??resource.value.cwd??''),
        closeWorkspace:()=>h.closeWorkspace?.(),
        // Permission modes reach workspace changes only. The caveat under the
        // row says so in every mode, because a selector called "apply
        // automatically" invites the belief that it covers everything.
        codingMode:s.codingMode??'ask',
        codingModes:MODES,
        codingModeNote:MODES.find(o=>o.id===(s.codingMode??'ask'))?.note??'',
        codingCaveat:modeCaveat(s.codingMode??'ask'),
        setCodingMode:(e:any)=>h.setState({codingMode:e.target.value}),
        placeholder:'run a command — or just say what you want',
        error:s.termError||'',notice:isAi?'':blocked||(nativeStarting?'Loading your shell configuration…':''),empty:!blocks.length,emptyText:'Your commands and AI answers, one block at a time.',
        help:running?'Command is running · output appears when it finishes'
            :isAi?'Enter asks the AI · ! runs it as a command instead'
            :'Enter runs it · # asks the AI instead · Shift + Enter adds a line',
        detail:isAi?(s.settings?.assistant?.model||'Choose an AI model in Settings'):native?'bash · live local session':'bash · local user · 20-second command limit',
        disabled:busy||(!isAi&&!!blocked),runDisabled:busy||(!isAi&&!!blocked)||!s.termQ?.trim(),busy,running,
        setQ:(e:any)=>h.setState({termQ:e.target.value,termError:''}),
        key:(e:any)=>{if(e.key==='Enter'&&!e.shiftKey&&!e.nativeEvent?.isComposing&&!e.isComposing){e.preventDefault();if(!busy&&(isAi||!blocked))h.runCommand();}},
        run:()=>{if(!busy&&(isAi||!blocked))h.runCommand();},
        review:(command:string)=>h.reviewTerminalCommand?h.reviewTerminalCommand(command):h.propose('Review AI-suggested command',[{tool:'terminal.run',args:{command}}],undefined,'copilot_draft'),
        settings:()=>h.go('settings')
    };
}
