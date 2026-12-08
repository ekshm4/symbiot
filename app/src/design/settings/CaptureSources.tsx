import type {AgentStatus, ModuleHealth} from '../../contracts/types';
const names:Record<string,string>={process:'Programs starting and stopping',network:'Network connections',dns:'DNS lookups',syscall:'Security system calls',file:'File activity',device:'USB, disks and network interfaces'};
type WindowsSource={status:string;reason?:string};
type Source={id:string;compiled?:boolean;note?:string};
type ReportedModule=ModuleHealth & {scan_error?:string;monitor_error?:string;notification_loss_incidents?:number;tcp_source?:string;udp_source?:string;lost_samples?:number;read_failures?:number};
function explanation(source:Source,module?:ReportedModule):string|undefined {
    if(module?.enabled===false||module?.health==='disabled')return 'Monitoring this activity is switched off.';
    if(!module&&source.compiled)return 'The Agent has not reported whether this source is running.';
    if(!module)return ({dns:'DNS lookup monitoring is not connected yet.',syscall:'Detailed system activity monitoring is not connected yet.',file:'File activity monitoring is not connected yet.'} as Record<string,string>)[source.id]??source.note;
    if(module.health==='failed')return 'This source could not start. Open the technical report for details.';
    if(source.id==='process')return module.health==='degraded'?'Programs that open and close very quickly may be missed because kernel monitoring could not start.':'Program starts and stops are being recorded.';
    if(source.id==='network')return module.tcp_source==='ebpf_tcp'?'TCP connections are recorded as they happen. UDP is checked regularly; brief or unconnected UDP traffic may be missed.':'Connections are checked regularly. Brief connections and some UDP destinations may be missed.';
    if(source.id==='device')return (module.monitor_error?'Device lists are checked every 30 seconds; brief connections may be missed.':'USB and disk connections are being recorded.')+' Network interface changes are checked once a second. Camera and microphone access is not monitored.';
    return module.note||source.note;
}
export default function CaptureSources({status,connected}:{status:AgentStatus|null;connected:boolean}) {
    const caps=(status as (AgentStatus & {capabilities?:{sources?:Source[]}})|null)?.capabilities;
    const sources=Array.isArray(caps?.sources)?caps.sources:[];
    const modules=status?.modules??[];
    const windowsCaps=caps as (typeof caps & {process?:WindowsSource;tcp?:WindowsSource});
    const windowsSources = windowsCaps?.process || windowsCaps?.tcp ? [
        {id:'process', label:'Process snapshots', report:windowsCaps?.process},
        {id:'tcp', label:'IPv4 TCP connections', report:windowsCaps?.tcp},
        ...['UDP connections','DNS lookups','File activity','Device events','Windows Event Log'].map(label=>({id:label,label,report:undefined})),
    ] : [];

    return <section aria-label="Monitoring coverage">
        <p>What Symbiot can currently observe on this computer.</p>
        {!connected&&<p role="status">Agent disconnected. The information below is the last received report.</p>}
        {!sources.length&&!windowsSources.length&&<p>Waiting for the Agent’s capture report.</p>}
        {windowsSources.length>0&&<ul>{windowsSources.map(({id,label,report})=><li key={id}>
            <strong>{label}</strong> · {report && report.status!=='unavailable' ? 'Limited coverage' : 'Unavailable'}
            <p>{report?.reason ?? 'This source is unavailable in the current Windows Agent.'}</p>
        </li>)}</ul>}
        <ul style={{listStyle:'none',padding:0,display:'grid',gap:14}}>{sources.map(source=>{
            const module=modules.find((m:ModuleHealth)=>m.id==='capture.'+source.id||(source.id==='process'&&/^capture\.(ebpf_process|process_poll)$/.test(m.id))) as ReportedModule|undefined;
            const state=!module?(!source.compiled?'Not available yet':'Status not reported'):module.enabled===false||module.health==='disabled'?'Off':module.health==='ok'?'Monitoring':module.health==='degraded'?'Limited coverage':'Source unavailable';
            return <li key={source.id} style={{borderBottom:'1px solid var(--gray-4)',paddingBottom:12}}>
                <div style={{display:'flex',justifyContent:'space-between',gap:12}}><strong>{names[source.id]??source.id}</strong><span>{state}</span></div>
                <p style={{margin:'5px 0',color:'var(--text-secondary)'}}>{explanation(source,module)}</p>
                {(module?.scan_error||module?.monitor_error)&&<p role="status">Some device information is unavailable. Open the technical report for the source error.</p>}
                {!!module?.notification_loss_incidents&&<p>Notification loss detected {module.notification_loss_incidents} time(s). Inventory is refreshed to recover current devices; brief connections may be missing.</p>}
            </li>;
        })}</ul>
        <details><summary>Technical capture report</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify({capabilities:caps,modules},null,2)}</pre></details>
    </section>;
}
