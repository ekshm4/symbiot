import {describe,expect,it} from 'vitest';
import {devicePresentation} from './devicePresentation';
import {dataModel} from './models';
import {initialSnapshot} from './runtime';
import type {SymbiotEvent} from '../contracts/types';
const event=(changes:Record<string,unknown>={}):SymbiotEvent=>({schema:{version:'1'},'@timestamp':'2026-10-16T00:00:00Z',event:{id:'device-1',sequence:1,ingested:'',kind:'event',category:'device',type:'connection',action:'plug_in',outcome:'success',module:'capture.device'},agent:{id:'agent',version:'1'},host:{hostname:'host'},symbiot:{redactions:[]},device:{type:'usb',name:'Observed keyboard',vendor_id:'1234',product_id:'abcd',interface_classes:['hid']},...changes});
describe('observed device presentation',()=>{
 it('shows the backend name and connection in event and River models',()=>{const snap=initialSnapshot();snap.events.value=[event()];const row=dataModel(snap).EVENTS[0];expect(row.prog).toBe('Observed keyboard');expect(row.what).toBe('USB device · Connected · hid');expect(row.raw.device?.vendor_id).toBe('1234');});
 it('distinguishes startup state from a new plug and preserves unplug names',()=>{const baseline=event();baseline.event.kind='state';expect(devicePresentation(baseline)?.summary).toContain('Present when monitoring started');const unplug=event();unplug.event.type='end';expect(devicePresentation(unplug)?.summary).toContain('Disconnected');});
 it('explains NIC promiscuous mode without presenting it as a threat finding',()=>{const e=event({device:{type:'nic',name:'eth0',promiscuous:true}});e.event.action='promiscuous_mode';e.event.type='access';expect(devicePresentation(e)).toEqual({name:'eth0',summary:'Network interface · Receiving all network packets (promiscuous mode on)'});e.device!.promiscuous=false;expect(devicePresentation(e)?.summary).toContain('Promiscuous mode off');});
 it('handles missing names without inventing a vendor and leaves other events alone',()=>{expect(devicePresentation(event({device:{type:'usb',vendor_id:'1234',product_id:'abcd'}}))?.name).toBe('USB 1234:abcd');const other=event();other.event.category='process';expect(devicePresentation(other)).toBeNull();});
});
