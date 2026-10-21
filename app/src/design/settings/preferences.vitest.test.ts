import {afterEach,describe,expect,it} from 'vitest';
import {clearCredentials,defaults,exportSettings,normalizeUrl,saveSettings,setCredential,validateSettings} from './config';
import {redact} from './redact';
afterEach(()=>{clearCredentials();localStorage.clear()});
describe('replacement preferences and privacy',()=>{
 it('keeps credentials out of saved and exported preferences',()=>{const settings=defaults();setCredential('ollama-local','test-only-api-key');saveSettings(settings);expect(exportSettings(settings)).not.toContain('test-only-api-key');expect(JSON.stringify(localStorage)).not.toContain('test-only-api-key')});
 it('drops imported credential fields',()=>{const settings=defaults();const imported=validateSettings({...settings,apiKey:'discard-me',endpoints:settings.endpoints.map(e=>({...e,token:'discard-me'}))});expect(JSON.stringify(imported)).not.toContain('discard-me')});
 it('accepts the supplied LAN example and requires HTTPS for hosted services',()=>{expect(normalizeUrl('192.168.1.23:14234')).toBe('http://192.168.1.23:14234');expect(()=>normalizeUrl('http://public.example')).toThrow(/HTTPS/);expect(()=>normalizeUrl('https://user:secret@example.com')).toThrow(/credentials/)});
 it('routes OpenRouter site and docs URLs to its API base without altering other providers',()=>{for(const url of ['https://openrouter.ai','https://openrouter.ai/v1','https://openrouter.ai/api/v1/models','https://openrouter.ai/api/v1/chat/completions'])expect(normalizeUrl(url)).toBe('https://openrouter.ai/api/v1');expect(normalizeUrl('https://api.openai.com/v1')).toBe('https://api.openai.com/v1')});
 it('redacts named secrets, headers and recognized token prefixes before use',()=>{for(const value of ['password=sentinel','Authorization: Bearer sentinel','TOKEN: sentinel','ghp_sentinel','-----BEGIN PRIVATE KEY-----secret-----END PRIVATE KEY-----']){const result=redact(value);expect(result).not.toContain('sentinel');expect(result).not.toContain('-----BEGIN');expect(result).toContain('redacted')}});
 it('preserves ordinary observations',()=>{expect(redact('worker connected to 192.0.2.45:443')).toBe('worker connected to 192.0.2.45:443')});
});
