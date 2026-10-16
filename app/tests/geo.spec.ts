import {test, expect} from '@playwright/test';
import {backend, nav} from './backend';

test('local DB-IP data maps destinations and keeps attribution visible across screens', async ({page}) => {
    const errors: string[] = [];
    page.on('pageerror', e => errors.push(e.message));
    let externalLookups = 0;
    await page.route('https://db-ip.com/**', route => {externalLookups++; return route.abort();});
    await backend(page, {'destinations.list': {items: [{ip: '192.0.2.45', verdict: 'watch', times_seen: 2, programs: [{executable: 'observed-worker'}], location_kind: 'approximate', geo: {city: 'Example city', country: 'ZZ', latitude: 12.25, longitude: 45.5}}]}}, {geo: {available: true, provider: 'DB-IP', database_type: 'DBIP-City-Lite', attribution: {text: 'IP Geolocation by DB-IP', url: 'https://db-ip.com/'}}});
    await page.goto('/');
    await nav(page, 'Globe');
    await expect(page.getByRole('link', {name: 'IP Geolocation by DB-IP'})).toHaveAttribute('href', 'https://db-ip.com/');
    await expect(page.locator('main')).toContainText('Example city');
    await expect(page.getByText('Map locations need a local GeoIP database.', {exact: false})).toHaveCount(0);
    await page.getByLabel('Destinations to show').selectOption('approximate');
    await expect(page.locator('main')).toContainText('192.0.2.45');
    await page.getByLabel('Destinations to show').selectOption('local');
    await expect(page.locator('main')).not.toContainText('192.0.2.45');
    await nav(page, 'Services tree');
    await expect(page.getByRole('link', {name: 'IP Geolocation by DB-IP'})).toBeVisible();
    await page.getByRole('button', {name: 'Settings', exact: true}).click();
    await page.getByText('Globe location database', {exact: true}).click();
    await expect(page.getByText('Local database available · DB-IP', {exact: true})).toBeVisible();
    expect(externalLookups).toBe(0);
    expect(errors).toEqual([]);
});


test('draws lines from the saved origin and shows real From/To evidence with reduced motion', async ({page}) => {
    await page.emulateMedia({reducedMotion:'reduce'});
    await backend(page, {
        'events.query': {items:[{'@timestamp':'2026-10-15T12:00:00Z',event:{id:'flow-1',category:'network',type:'connection',module:'capture.network',sequence:1},process:{pid:42,start_ms:100,name:'observed-worker'},source:{ip:'192.168.1.4',port:50000},destination:{ip:'192.0.2.45',port:443},network:{direction:'outbound',direction_confidence:'inferred_from_ports'},symbiot:{redactions:[]}}]},
        'destinations.list': {items:[{ip:'192.0.2.45',verdict:'watch',programs:[],location_kind:'approximate',geo:{city:'Remote city',country:'ZZ',latitude:51.5,longitude:-0.1}}]},
    }, {geo:{available:true,provider:'DB-IP',home:{latitude:-1.94,longitude:30.06,label:'Test origin',source:'manual'}}});
    await page.goto('/');await nav(page,'Globe');
    const map=page.getByRole('img',{name:/mapped endpoint connections/});
    await expect(map).toHaveAttribute('data-connection-lines','1');
    const details=page.getByLabel('Connection endpoints');
    await expect(details).toContainText('From');await expect(details).toContainText('This computer · Test origin');await expect(details).toContainText('To');await expect(details).toContainText('Remote city');await expect(details).toContainText('Outgoing · inferred from ports');
    await details.getByText('Observed addresses and ports',{exact:true}).click();await expect(details).toContainText('192.168.1.4');await expect(details).toContainText('443');
    await page.getByRole('tab',{name:'3D globe',exact:true}).click();await expect(map).toHaveAttribute('data-connection-lines','1');
    await page.getByLabel('Destinations to show').selectOption('local');await expect(map).toHaveAttribute('data-connection-lines','0');await expect(page.getByLabel('Connection endpoints')).toHaveCount(0);
});

test('choosing an origin on the map creates a reviewable plan and waits for confirmation',async({page})=>{
    const b=await backend(page);await page.goto('/');await nav(page,'Globe');await page.getByRole('button',{name:'Choose on map',exact:true}).click();
    const map=page.getByRole('img',{name:/Destination map/});const rect=await map.boundingBox();if(!rect)throw Error('Map is missing');await map.click({position:{x:rect.width*0.72,y:rect.height*0.6}});
    await expect.poll(()=>b.requests.some(r=>r.method==='actions.plan'&&r.params.steps[0].tool==='geo.set_home')).toBe(true);expect(b.requests.some(r=>r.method==='actions.confirm')).toBe(false);
    const args=b.requests.find(r=>r.method==='actions.plan')!.params.steps[0].args;expect(Number.isFinite(args.latitude)).toBe(true);expect(Math.abs(args.latitude)).toBeLessThanOrEqual(90);expect(Math.abs(args.longitude)).toBeLessThanOrEqual(180);
});
