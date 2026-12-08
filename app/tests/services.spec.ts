import {test, expect} from '@playwright/test';
import {backend, nav} from './backend';

test('populated service pages render Agent records and retain guarded writes', async ({page}) => {
    const errors: string[] = [];
    page.on('pageerror', e => errors.push(e.message));
    const b = await backend(page, {
        'privacy.list': {items: [{id: 'strip-referrer', title: 'Remove referrer', description: 'Remove the Referrer header', enabled: true}]},
        'traffic.status': {running: true, address: '127.0.0.1:12345'},
        'traffic.requests': {items: [{id: 'request-1', time: '2026-10-15T12:00:00Z', method: 'GET', host: 'example.test', path: '/health', status: 200, duration_ms: 4, headers: [{name: 'Authorization', value: '[REDACTED]'}], changes: [{policy: 'strip-referrer', header: 'Referer', before: 'https://example.test/', after: null}]}]},
        'terminal.history': {cwd: 'Workspace', items: [{id: 'command-1', command: 'printf ready', state: 'completed', exit_code: 0, started: '2026-10-15T12:00:00Z', output: 'Command finished ready'}]},
        'checkpoints.list': {items: [{id: 'checkpoint-1', title: 'Saved configuration', actor: 'human:local', created: '2026-10-15T12:00:00Z', config: {policies: []}, current: true}]},
        'ml.dataset_health': {count: 1000, normal: 1000, suspicious: 0, ready: true, models: [{id: 'model-1', created: '2026-10-15T12:00:00Z', anomaly_rate: 0.03, trained_on: 1000}], active_model: null},
        'canvas.get': {graph: {nodes: [{id: 'source.network', name: 'Network', x: 80, y: 60}, {id: 'review', name: 'Review stream', x: 650, y: 170}], edges: [['source.network', 'review']]}, items: []},
    });
    await page.goto('/');
    for (const [screen, content] of [['Deep inspection', 'example.test'], ['Privacy policies', 'Referer: https://example.test/'], ['Terminal', 'Command finished ready'], ['Diff & checkpoints', 'Saved configuration'], ['Training', 'model-1'], ['Canvas', 'Review stream']]) {
        await nav(page, screen);
        await expect(page.locator('main')).toContainText(content);
    }
    await nav(page, 'Privacy policies');
    await page.getByRole('button', {name: 'Toggle policy', exact: true}).click();
    await expect.poll(() => b.requests.some(r => r.method === 'actions.plan' && r.params.steps[0].tool === 'privacy.set_enabled')).toBe(true);
    expect(b.requests.some(r => r.method === 'actions.confirm')).toBe(false);
    expect(errors).toEqual([]);
});


test('device observations reach River, Event stream, and readable monitoring coverage',async({page})=>{
    const now=new Date().toISOString();
    const observed={schema:{version:'1'},'@timestamp':now,event:{id:'usb-observed',sequence:10,ingested:now,kind:'state',category:'device',type:'connection',action:'inventory',outcome:'success',module:'capture.device'},agent:{id:'machine',version:'1'},host:{hostname:'backend-host'},symbiot:{redactions:[]},device:{type:'usb',name:'Observed keyboard',vendor_id:'1234',product_id:'abcd',interface_classes:['hid']}};
    const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
    await backend(page,{'events.query':{items:[observed],cursor:null}},{modules:[{id:'capture.device',enabled:true,health:'ok',note:'Kernel USB/disk notifications. Camera/microphone opens are not captured.'}],capabilities:{sources:[{id:'device',compiled:true},{id:'dns',compiled:false,note:'No DNS payload source is connected.'}]}});
    await page.goto('/');await nav(page,'River');await page.getByRole('button',{name:/Devices/}).click();
    await expect(page.locator('main')).toContainText('Observed keyboard');await expect(page.locator('main')).toContainText('Top devices');
    await nav(page,'Event stream');await page.getByPlaceholder('Filter rows').fill('Observed keyboard');
    await expect(page.locator('main')).toContainText('USB device · Present when monitoring started · hid');
    await page.getByRole('button',{name:'Settings',exact:true}).click();await page.getByText('Capture sources and prerequisites',{exact:true}).click();
    const report=page.getByRole('region',{name:'Monitoring coverage'});
    await expect(report).toContainText('USB, disks and network interfaces');await expect(report.getByText('Monitoring',{exact:true})).toBeVisible();
    await expect(report).toContainText('Camera and microphone access is not monitored.');await expect(report.getByText('Not available yet',{exact:true})).toBeVisible();
    expect(errors).toEqual([]);
});
