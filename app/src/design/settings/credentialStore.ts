import { invoke, isTauri } from '@tauri-apps/api/core';
import { clearCredentials, getCredential, setCredential, type Endpoint } from './config';

export async function saveEndpointKey(endpoint: Endpoint, key: string): Promise<boolean> {
  if (!key.trim()) return false;
  if (isTauri()) {
    await invoke('credential_set', {
      endpointId: endpoint.id,
      baseUrl: endpoint.url,
      kind: endpoint.kind,
      key,
    });
    return true;
  }
  setCredential(endpoint.id, key);
  return false; // Browser preview keys remain in memory only.
}

export async function endpointKeyAvailable(endpoint: Endpoint): Promise<boolean> {
  if (!isTauri()) return !!getCredential(endpoint.id);
  return invoke<boolean>('credential_has', {
    endpointId: endpoint.id,
    baseUrl: endpoint.url,
    kind: endpoint.kind,
  });
}

export async function deleteEndpointKey(id: string): Promise<void> {
  if (isTauri()) await invoke('credential_delete', { endpointId: id });
  setCredential(id, '');
}

export async function deleteEndpointKeys(endpoints: Endpoint[]): Promise<void> {
  for (const endpoint of endpoints) {
    if (endpoint.credentialStored) await deleteEndpointKey(endpoint.id);
  }
  clearCredentials();
}
