import { describe, expect, it } from 'vitest';
import { encryptBackup, rehearseBackup, type BackupPayload } from './portableBackup';
const pass='correct horse battery staple';
const payload: BackupPayload={schema:'symbiot-portable-backup-v1',created_at:'2026-10-20T00:00:00Z',agent_id:'agent-test',identity_policy:'Agent identity is informational and will not be restored or cloned.',manifest:{retained_counts:{events:1,alerts:0,audit:0,rules:0}},retained:{events:[{id:'event-1'}],alerts:[],audit:[],rules:[]}};
describe('portable encrypted backup',()=>{
 it('round trips encrypted evidence and preserves identity as informational only',async()=>{const env=await encryptBackup(payload,pass);expect(env.cipher).toBe('AES-256-GCM');expect(env.kdf).toBe('PBKDF2-SHA256-310000');expect(env.salt).not.toBe(env.iv);await expect(rehearseBackup(env,pass)).resolves.toEqual(payload);});
 it('rejects a wrong passphrase and modified authenticated ciphertext',async()=>{const env=await encryptBackup(payload,pass);await expect(rehearseBackup(env,'wrong passphrase here')).rejects.toThrow();const damaged={...env,ciphertext:env.ciphertext.slice(0,-4)+'AAAA'};await expect(rehearseBackup(damaged,pass)).rejects.toThrow();});
 it('rejects unsupported envelopes, malformed manifests and invalid passphrases',async()=>{await expect(encryptBackup(payload,'short')).rejects.toThrow(/12 characters/);const env=await encryptBackup(payload,pass);await expect(rehearseBackup({...env,format:'other'} as any,pass)).rejects.toThrow(/Unsupported/);const bad=await encryptBackup({...payload,retained:{...payload.retained,events:Array(501).fill({})}},pass);await expect(rehearseBackup(bad,pass)).rejects.toThrow(/manifest/);});
 it('refuses plaintext payloads above the configured cap',async()=>{const huge={...payload,retained:{...payload.retained,events:['x'.repeat(5*1024*1024)]}};await expect(encryptBackup(huge as any,pass)).rejects.toThrow(/5 MiB/);});
});
