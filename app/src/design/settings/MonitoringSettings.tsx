import type { Snapshot, Row, Rpc } from '../runtime';
import type { MachineTarget, SavedMachine } from '../machines';
import type {ListenState} from '../listening';
import MachinesPanel from '../MachinesPanel';
import CaptureSources from './CaptureSources';
import ConfigPreview from './ConfigPreview';
import EvidenceExport from './EvidenceExportPanel';
import NoticePreferences from './NoticePreferences';
import PortableBackup from './PortableBackupPanel';

interface Props {
  snapshot: Snapshot;
  target: MachineTarget;
  machines: SavedMachine[];
  native: boolean;
  rpc: Rpc;
  geoDirectory: string;
  onGeoDirectory(value: string): void;
  onSaveMachines(rows: SavedMachine[]): void;
  onConnect(target: MachineTarget): Promise<void>;
  onListen(target:MachineTarget):void;
  listenState(target:MachineTarget):ListenState;
  onRetry(): void;
  onPickHome(): void;
  onPropose(title: string, steps: { tool: string; args: Record<string, unknown> }[]): void;
}

function Detail({ title, summary, children }: { title: string; summary: string; children: React.ReactNode }) {
  return <details className="monitor-detail">
    <summary><span className="monitor-detail-copy"><strong>{title}</strong><small>{summary}</small></span><span className="monitor-chevron" aria-hidden="true">⌄</span></summary>
    <div className="monitor-detail-body">{children}</div>
  </details>;
}

export default function MonitoringSettings({ snapshot, target, machines, native, rpc, geoDirectory, onGeoDirectory, onSaveMachines, onConnect, onListen, listenState, onRetry, onPickHome, onPropose }: Props) {
  const geo = (snapshot.status as (typeof snapshot.status & { geo?: { available?: boolean; provider?: string; home?: { label?: string }; directory?: string } }) | null)?.geo;
  const profile = snapshot.status?.active_profile ?? 'unknown';
  const unknown = snapshot.reconciliation.state === 'ready' ? snapshot.reconciliation.value.filter((row: Row) => row.state === 'unknown') : [];
  const address = snapshot.connectionIdentity?.address ?? (target.kind === 'local' ? 'Local Agent socket' : target.user + '@' + target.host + ':' + target.port);
  const statusLabel = snapshot.connection === 'connected' ? !snapshot.listening?'Connected · not listening':snapshot.status?.capture === 'paused' ? 'Capture paused' : 'Connected' : snapshot.connection === 'connecting' ? 'Connecting' : 'Disconnected';

  return <div className="monitor-settings">
    <div className="monitor-overview">
      <div className="monitor-overview-main">
        <span className="monitor-overline">Current computer</span>
        <div className="monitor-overview-title"><h3>{snapshot.hostname}</h3><span className="monitor-status" data-state={snapshot.connection}>{statusLabel}</span></div>
        <p>{target.kind === 'local' ? 'This PC' : target.user + '@' + target.host} · Agent {snapshot.status?.version ?? 'unavailable'}</p>
        {snapshot.connection !== 'connected' && snapshot.error && <p className="monitor-connection-error" role="status">{snapshot.error}</p>}
      </div>
      <button className="ek-btn" data-variant="secondary" type="button" onClick={onRetry}>Reconnect Agent</button>
    </div>
    <div className="monitor-profile">
      <div><strong>Execution profile</strong><small>Controls which actions the Agent can propose and run.</small></div>
      <select aria-label="Execution profile" value={profile === 'unknown' ? 'routine-maintenance' : profile} onChange={event => onPropose('Change execution profile', [{ tool: 'profiles.set_active', args: { name: event.target.value } }])}>
        {['read-only', 'routine-maintenance', 'full-control'].map(name => <option key={name} value={name}>{name}</option>)}
      </select>
    </div>
    <div className="monitor-sections">
      <Detail title="Computers & connection" summary={native ? machines.length + ' saved remote computer' + (machines.length === 1 ? '' : 's') : 'Agent identity and paired clients'}>
        {native ? <MachinesPanel machines={machines} target={target} snapshot={snapshot} onSave={onSaveMachines} onConnect={onConnect} onListen={onListen} listenState={listenState} /> : <div className="monitor-subsection"><h4>This PC</h4><button className="ek-btn" type="button" onClick={()=>onListen({kind:'local'})}>{listenState({kind:'local'}).enabled?'Stop listening':'Start listening'}</button><p>Stopping listening affects this browser only. The Agent keeps recording locally.</p></div>}
        <div className="monitor-subsection"><h4>Connection identity</h4>
          <dl className="monitor-facts"><div><dt>Agent ID</dt><dd><code>{snapshot.agentId || 'Unavailable'}</code></dd></div><div><dt>Endpoint</dt><dd>{address}</dd></div><div><dt>Transport</dt><dd>{snapshot.connectionIdentity?.kind ?? target.kind}</dd></div><div><dt>SSH host key</dt><dd>{snapshot.connectionIdentity?.host_key_verification === 'strict_openssh_verified' ? 'Verified by OpenSSH' : target.kind === 'ssh' ? 'Not confirmed by this connection' : 'Local socket'}</dd></div></dl>
          <p>{snapshot.connectionIdentity?.verification_detail ?? (target.kind === 'ssh' ? 'Review OpenSSH known_hosts and reconnect if identity is uncertain. Changed keys are never accepted automatically.' : 'The Agent is reached through a local Unix socket.')}</p>
        </div>
        <div className="monitor-subsection"><h4>Paired clients <span className="monitor-count">{snapshot.clients.state === 'ready' ? snapshot.clients.value.length : snapshot.clients.state}</span></h4>
          {snapshot.clients.state === 'ready' && snapshot.clients.value.length === 0 && <p>No paired clients.</p>}
          {snapshot.clients.value.map(client => <div className="monitor-client" key={client.id}><span>{client.name} · {client.role}</span><button className="ek-btn" data-variant="secondary" onClick={() => onPropose('Revoke ' + client.name, [{ tool: 'pairing.revoke_client', args: { client_id: client.id } }])}>Revoke via plan</button></div>)}
        </div>
      </Detail>
      <Detail title="Capture & map" summary={snapshot.connection === 'connected' ? snapshot.status?.capture === 'paused' ? 'Capture paused' : 'Capture status and location' : 'Capture unavailable while disconnected'}>
        <CaptureSources status={snapshot.status} connected={snapshot.connection === 'connected'} />
        <div className="monitor-subsection"><h4>Globe location database</h4>
          <p>{geo?.available ? 'Local database available · ' + (geo.provider ?? 'MMDB') : 'No local City database configured'}. IP locations are approximate; lookups stay on this computer.</p>
          {snapshot.platform === 'windows' ? <p>For map pins, place a supported City MMDB in <code>{geo?.directory ?? '%PROGRAMDATA%\Symbiot\data\geo'}</code> using an administrator account. Endpoints without a location still appear in the list.</p> : <>
          <p>This computer: {geo?.home?.label ?? 'Map location not set'}. A saved location stays fixed until you change it.</p>
          <div className="settings-actions"><button className="ek-btn" data-variant="secondary" onClick={onPickHome}>Choose location on map</button>{geo?.home && <button className="ek-btn" data-variant="secondary" onClick={() => onPropose('Clear map location', [{ tool: 'geo.clear_home', args: {} }])}>Clear map location</button>}</div>
          <label className="monitor-geo-field">GeoIP folder<input aria-label="GeoIP folder" placeholder={geo?.directory ?? '/var/lib/symbiot/geo'} value={geoDirectory} onChange={event => onGeoDirectory(event.target.value)} /></label>
          <button className="ek-btn" data-variant="secondary" disabled={!geoDirectory} onClick={() => onPropose('Use local GeoIP database', [{ tool: 'geo.configure', args: { directory: geoDirectory } }])}>Use this folder via plan</button>
          <p>Folder must contain GeoLite2-City.mmdb, GeoIP2-City.mmdb or dbip-city-lite.mmdb; an ASN database is optional.</p></>}
        </div>
      </Detail>
      <Detail title="Configuration & recovery" summary={unknown.length ? unknown.length + ' action outcome' + (unknown.length === 1 ? '' : 's') + ' to review' : 'Preview changes and inspect outcomes'}>
        <ConfigPreview config={snapshot.config} rpc={rpc} />
        <div className="monitor-subsection"><h4>Action outcome recovery</h4>
          {snapshot.reconciliation.state === 'ready' ? unknown.length ? unknown.map(row => <p key={row.plan_id + String(row.step_id)}>Outcome unknown · plan {row.plan_id} · step {row.step_id ?? 'next'}. Inspect the plan and audit history on this Agent before taking action. Symbiot will not repeat it automatically.</p>) : <p>No unresolved action outcomes are recorded.</p> : <p>{snapshot.reconciliation.error || snapshot.reconciliation.state}</p>}
        </div>
      </Detail>
      <Detail title="Notices & data" summary="Alerts, evidence exports, and encrypted backup">
        <NoticePreferences snapshot={snapshot} />
        <EvidenceExport snapshot={snapshot} />
        <PortableBackup snapshot={snapshot} />
      </Detail>
    </div>
  </div>;
}
