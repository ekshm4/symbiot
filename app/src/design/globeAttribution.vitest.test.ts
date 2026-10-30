import {expect,it} from 'vitest';
import {globeAttribution} from './globeAttribution';
it('labels observed apps and domains without inventing a browser tab',()=>{
 const result=globeAttribution({programs:[{executable:'/usr/bin/firefox'},{executable:'/usr/bin/curl'},{executable:'/usr/bin/firefox'}],domains:['example.test','cdn.example.test','example.test']});
 expect(result.apps).toBe('firefox, curl');
 expect(result.domains).toBe('example.test, cdn.example.test');
 expect(result.appCount).toBe(2);
});
it('keeps missing attribution explicit',()=>{
 expect(globeAttribution({})).toMatchObject({apps:'App not identified',domains:'Domain not observed'});
});
