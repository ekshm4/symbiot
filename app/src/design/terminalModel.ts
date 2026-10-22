import { MODES, modeCaveat } from '../services/coding/permissions';
import type {Host} from './models';
import type {Row} from './runtime';
import {TONE} from './static';
import {hint, route} from './routing';
import {COMMANDS, KEYS, known, parse, suggest} from './slash';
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
    // Slash commands. Each one is something that used to be a button or a
    // dropdown in the composer; the menu is offered while the line is still
    // being typed, the way the command palette already works.
    const line=s.termQ??'';
    const slashOpen=line.startsWith('/')&&!line.includes('\n');
    const slashItems=suggest(line);
    const setLine=(v:string)=>h.setState({termQ:v,termError:'',termHistIdx:null});
    const runSlash=(raw:string=line)=>{
        const cmd=parse(raw);
        if(!cmd)return false;
        if(!known(raw)){h.setState({termError:'There is no /'+cmd.name+' command. Type / to see them.'});return true;}
        setLine('');
        switch(cmd.name){
            case 'help':h.setState({termHelpOpen:true});break;
            // Clearing is presentation only: the Agent keeps its history, and
            // saying so matters because a terminal that silently destroys a
            // record is a terminal nobody trusts.
            case 'clear':h.setState({termAi:[],termCleared:Date.now()});break;
            case 'work':h.openWorkspace?.(cmd.rest||nativeState?.session?.cwd||resource.value.cwd||'');break;
            case 'stop':h.closeWorkspace?.();break;
            case 'model':h.go('settings');break;
            case 'diff':h.setState({termDiffOpen:true});break;
            case 'mode':{
                const want=cmd.rest.toLowerCase();
                const picked=want?MODES.find(m=>m.id.toLowerCase()===want||m.id.toLowerCase().includes(want)):null;
                if(want&&!picked)h.setState({termError:'Modes are: '+MODES.map(m=>m.id).join(', ')});
                else if(picked)h.setState({codingMode:picked.id});
                else h.setState({termModeOpen:true});
                break;
            }
        }
        return true;
    };

    // History. `commands` is already newest-first, which is the order ↑ wants.
    const past=commands.map(c=>String(c.command??'')).filter(Boolean);
    const recall=(delta:number)=>{
        if(!past.length)return;
        const at=s.termHistIdx??-1;
        const next=Math.min(past.length-1,Math.max(-1,at+delta));
        h.setState({termHistIdx:next<0?null:next,termQ:next<0?'':past[next],termError:''});
    };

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
            :isAi?'⏎ ask  ·  ! runs it as a command instead  ·  / commands'
            :'⏎ run  ·  # asks the AI instead  ·  ⇧⏎ newline  ·  / commands',
        detail:isAi?(s.settings?.assistant?.model||'Choose an AI model in Settings'):native?'bash · live local session':'bash · local user · 20-second command limit',
        disabled:busy||(!isAi&&!!blocked),runDisabled:busy||(!isAi&&!!blocked)||!s.termQ?.trim(),busy,running,
        setQ:(e:any)=>h.setState({termQ:e.target.value,termError:''}),
        // Keyboard first. Enter still submits; the rest is what makes this
        // drive like a terminal rather than a web form.
        key:(e:any)=>{
            const composing=e.nativeEvent?.isComposing||e.isComposing;
            if(e.key==='Enter'&&!e.shiftKey&&!composing){
                e.preventDefault();
                // A slash command is neither a shell command nor a question,
                // so it never reaches runCommand and is not gated on `blocked`.
                if(line.startsWith('/')){runSlash();return;}
                if(!busy&&(isAi||!blocked))h.runCommand();
                return;
            }
            if(e.key==='Escape'){
                e.preventDefault();
                // Interrupting what is running beats clearing the line: if
                // something is running, that is what Esc is for.
                if(active)void native?.interrupt();
                else if(line)setLine('');
                else h.setState({termHelpOpen:false,termModeOpen:false,termDiffOpen:false});
                return;
            }
            // Only from the start of a single line, so ↑ inside a wrapped
            // paragraph still moves the caret like it should.
            if((e.key==='ArrowUp'||e.key==='ArrowDown')&&!composing&&!line.includes('\n')){
                const at=e.target?.selectionStart??0;
                if(e.key==='ArrowUp'&&at===0){e.preventDefault();recall(1);return;}
                if(e.key==='ArrowDown'&&at>=line.length&&s.termHistIdx!=null){e.preventDefault();recall(-1);return;}
            }
        },
        // What `/` offers while you type, and what Enter would pick.
        slashOpen,slashItems,runSlash,
        slashCommands:COMMANDS,keys:KEYS,
        helpOpen:!!s.termHelpOpen,modeOpen:!!s.termModeOpen,
        closePanels:()=>h.setState({termHelpOpen:false,termModeOpen:false,termDiffOpen:false}),
        run:()=>{if(!busy&&(isAi||!blocked))h.runCommand();},
        review:(command:string)=>h.reviewTerminalCommand?h.reviewTerminalCommand(command):h.propose('Review AI-suggested command',[{tool:'terminal.run',args:{command}}],undefined,'copilot_draft'),
        settings:()=>h.go('settings'),
        /**
         * The statusline, as segments.
         *
         * Built here rather than in the view so what the line SAYS is
         * testable without rendering, and so the blocked reason cannot be
         * dropped by a layout change — an offline Agent or a root Agent has
         * to stay visible, and it is the first segment when it applies.
         */
        segments:(()=>{
            const out:{id:string;text:string;tone?:string;title?:string;act?:()=>void}[]=[];
            // The reason nothing can run comes first and loudest.
            if(!isAi&&blocked)out.push({id:'blocked',text:blocked,tone:'bad'});
            if(s.workspace)out.push({
                id:'mode',
                text:(s.codingMode??'ask')==='ask'?'ask'
                    :(s.codingMode??'ask')==='acceptEdits'?'apply edits'
                    :'apply edits + run sandboxed',
                // The caveat still has to be reachable in every mode: it is
                // what stops "apply edits" reading as "do anything".
                title:modeCaveat(s.codingMode??'ask'),
                act:()=>h.setState({termModeOpen:true}),
            });
            if(s.workspace&&!s.workspace.sandboxReady)out.push({
                id:'nosandbox',text:'no sandbox',tone:'warn',title:s.workspace.sandboxNote,
            });
            out.push({id:'where',text:s.workspace?'in '+s.workspace.name:'no workspace',
                      act:s.workspace?()=>h.closeWorkspace?.():()=>h.openWorkspace?.(nativeState?.session?.cwd??resource.value.cwd??'')});
            if(isAi)out.push({id:'model',text:s.settings?.assistant?.model||'no model',
                              tone:s.settings?.assistant?.model?undefined:'warn',act:()=>h.go('settings')});
            return out;
        })()
    };
}
