import {test,expect} from '@playwright/test';
import {backend,nav} from './backend';
import {PNG} from 'pngjs';
import pixelmatch from 'pixelmatch';
test('the supplied shell is preserved across all 17 screens in both themes',async({page,browser},info)=>{
 test.setTimeout(120000);await backend(page);const reference=await browser.newPage({viewport:{width:1440,height:900}});
 await page.goto('/');await reference.goto('http://127.0.0.1:5185/');
 const screens=['Home','Globe','Services tree','Core','River','Event stream','Plans','Rules','Audit log','Deep inspection','Privacy policies','Modules','Review & label','Training','Terminal','Diff & checkpoints','Canvas'];
 const results:{theme:string;screen:string;changedPixels:number}[]=[];
 for(const p of [page,reference]){await p.addStyleTag({content:'*,*::before,*::after{animation:none!important;transition:none!important;caret-color:transparent!important}'});}
 for(const theme of ['light','dark']){
  for(const screen of screens){
   for(const p of [page,reference]){await nav(p,screen);await p.locator('nav button span').evaluateAll(els=>els.forEach(el=>{if(/^\d+$/.test(el.textContent||''))(el as HTMLElement).style.display='none';}));await p.locator('nav').evaluate(el=>el.scrollTop=0);await p.locator('main').evaluate(el=>el.scrollTop=0);}
   const a=PNG.sync.read(await page.screenshot({mask:[page.locator('main'),page.locator('header').first(),page.locator('footer')],animations:'disabled'}));
   const b=PNG.sync.read(await reference.screenshot({mask:[reference.locator('main'),reference.locator('header').first(),reference.locator('footer')],animations:'disabled'}));
   const difference = new PNG({width:a.width,height:a.height});
   const changedPixels = pixelmatch(a.data,b.data,difference.data,a.width,a.height,{threshold:0.15});
   results.push({theme,screen,changedPixels});
   if(screen==='Home' && changedPixels>50){await info.attach(theme+'-actual-masked',{body:PNG.sync.write(a),contentType:'image/png'});await info.attach(theme+'-reference-masked',{body:PNG.sync.write(b),contentType:'image/png'});await info.attach(theme+'-diff',{body:PNG.sync.write(difference),contentType:'image/png'});}
   if(screen==='Home'||screen==='Globe'||screen==='Services tree')await info.attach(theme+'-'+screen,{body:await page.screenshot({animations:'disabled'}),contentType:'image/png'});
   for(const selector of ['[data-sym]','header','aside','main']){
    const styles=async(p:typeof page)=>p.locator(selector).first().evaluate(el=>{const c=getComputedStyle(el);return{font:c.fontFamily,size:c.fontSize,background:c.backgroundColor,radius:c.borderRadius,shadow:c.boxShadow}});
    expect(await styles(page),screen+' '+selector+' styles').toEqual(await styles(reference));
   }
  }
  for(const p of [page,reference]){await p.getByRole('button',{name:'Settings',exact:true}).click();await p.getByLabel('Theme',{exact:true}).selectOption(theme==='light'?'dark':'light');}
 }
 await info.attach('shell-parity.json',{body:JSON.stringify(results,null,2),contentType:'application/json'});expect(results.filter(r=>r.changedPixels>50)).toEqual([]);await reference.close();
});
