import type {SymbiotEvent} from '../contracts/types';
export function devicePresentation(e:SymbiotEvent):{name:string;summary:string}|null {
    if(e.event.category!=='device')return null;
    const d=e.device;
    if(!d)return {name:'Device',summary:e.event.action};
    const name=d.name || (d.vendor_id&&d.product_id?'USB '+d.vendor_id+':'+d.product_id:d.path || 'Device');
    const type=d.type==='block'?(d.subtype==='partition'?'Disk partition':'Disk'):d.type==='nic'?'Network interface':d.type==='usb'?'USB device':d.type==='camera'?'Camera':d.type==='microphone'?'Microphone':'Device';
    let action=e.event.kind==='state'?'Present when monitoring started':e.event.type==='end'?'Disconnected':e.event.type==='connection'?'Connected':e.event.action;
    if(e.event.action==='promiscuous_mode')action=d.promiscuous?'Receiving all network packets (promiscuous mode on)':'Promiscuous mode off';
    else if(e.event.action==='interface_changed')action=d.state?'Connection state: '+d.state:'Interface changed';
    return {name,summary:[type,action,d.interface_classes?.length?d.interface_classes.join(', '):''].filter(Boolean).join(' · ')};
}
