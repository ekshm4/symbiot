import {afterEach,describe,expect,it} from 'vitest';
import {cleanup,render,screen} from '@testing-library/react';
import CaptureSources from './CaptureSources';
import type {AgentStatus} from '../../contracts/types';
afterEach(cleanup);
const status=(modules:unknown[],sources:unknown[]):AgentStatus=>({modules,capabilities:{sources}} as unknown as AgentStatus);
describe('monitoring coverage',()=>{
 it('shows the actual module result even when eBPF is not compiled',()=>{render(<CaptureSources connected status={status([{id:'capture.process_poll',enabled:true,health:'degraded',note:'Polling misses brief programs.'}],[{id:'process',compiled:false}])}/>);expect(screen.getByText('Limited coverage')).toBeTruthy();expect(screen.getByText(/Programs that open and close very quickly may be missed/)).toBeTruthy();expect(screen.queryByText('Not available yet')).toBeNull();});
 it('explains device limits, errors, and loss without hiding them in JSON',()=>{render(<CaptureSources connected status={status([{id:'capture.device',enabled:true,health:'degraded',note:'USB inventory fallback; no camera opens.',monitor_error:'Permission denied',notification_loss_incidents:2}],[{id:'device',compiled:true}])}/>);expect(screen.getByText('Limited coverage')).toBeTruthy();expect(screen.getByText(/Some device information is unavailable/)).toBeTruthy();expect(screen.getByText(/Permission denied/,{selector:'pre'})).toBeTruthy();expect(screen.getByText(/Notification loss detected 2 time/)).toBeTruthy();expect(screen.getByText(/Device lists are checked every 30 seconds/)).toBeTruthy();});
 it('shows disabled, missing, and unavailable sources honestly',()=>{render(<CaptureSources connected status={status([{id:'capture.device',enabled:false,health:'disabled'}],[{id:'device',compiled:true},{id:'dns',compiled:false,note:'No payload capture'},{id:'network',compiled:true}])}/>);expect(screen.getByText('Off')).toBeTruthy();expect(screen.getByText('Not available yet')).toBeTruthy();expect(screen.getByText('Status not reported')).toBeTruthy();});
 it('marks disconnected reports as stale and handles an older Agent',()=>{render(<CaptureSources connected={false} status={null}/>);expect(screen.getByRole('status').textContent).toContain('last received report');expect(screen.getByText('Waiting for the Agent’s capture report.')).toBeTruthy();});
});
