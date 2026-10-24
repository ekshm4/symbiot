import {expect,it} from 'vitest';
import {observeActNowAlerts} from './desktopNoticeTracker';
const row=(id:string,status='open',severity: number | string=4)=>({alert:{id,status,severity}});
it('suppresses startup and Agent-switch replay, then notices only new open act-now alerts',()=>{let state={agentId:'',ids:null as Set<string>|null};let first=observeActNowAlerts(state,'agent-a',[row('old')],true);expect(first.newCount).toBe(0);state=first.tracker;let another=observeActNowAlerts(state,'agent-b',[row('other-old')],true);expect(another.newCount).toBe(0);state=another.tracker;let fresh=observeActNowAlerts(state,'agent-b',[row('other-old'),row('new'),row('resolved','resolved'),row('watch','open',3),row('invalid','open','act_now')],true);expect(fresh.newCount).toBe(1);});
it('does not advance its baseline when retained history is unavailable',()=>{const before={agentId:'agent-a',ids:new Set(['known'])};const next=observeActNowAlerts(before,'agent-a',[row('new')],false);expect(next.newCount).toBe(0);expect(next.tracker).toBe(before);});

it('uses numeric Agent severities 4 and 5 only',()=>{let state={agentId:'agent-a',ids:new Set(['seen'])};const next=observeActNowAlerts(state,'agent-a',[row('seen'),row('high','open',4),row('critical','open',5),row('low','open',3),row('malformed','open','act_now')],true);expect(next.newCount).toBe(2);});
