// Settings → Machines: the fleet, and what each connection can and cannot do.
//
// The honesty this screen owes is the whole point of it. Over an SSH tunnel
// the far Agent sees a local login by your own uid and cannot tell it apart
// from one — so it grants owner rights and CANNOT limit this App to
// read-only. Saying that plainly is the difference between a product that is
// local-first and one that says it is.

import React, { useState } from 'react';
import type { Fleet } from '../fleet';
import type { Machine } from '../machines';

interface Props {
  fleet?: Fleet;
  /** Redraw after a change; the fleet is not React state. */
  onChanged(): void;
}

const TUNNEL_NOTE =
  'Symbiot reaches this machine through your own SSH session. The Agent there '
  + 'sees your login as a local user, so it grants full owner rights and cannot '
  + 'limit this App to read-only. Anyone with that SSH login already has this '
  + 'access. Role limits and remote-operator rules begin working when the two '
  + 'machines pair over mTLS.';

export default function MachinesTab({ fleet, onChanged }: Props) {
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState('');
  const [socket, setSocket] = useState('');
  const [note, setNote] = useState('');
  const [error, setError] = useState('');
  const [removing, setRemoving] = useState('');

  if (!fleet) {
    return (
      <div className="settings-empty">
        Machines need the desktop app: a browser cannot open a socket.
      </div>
    );
  }

  const machines = fleet.list();

  const add = async (event: React.FormEvent) => {
    event.preventDefault();
    setError('');
    try {
      const id = name.trim().toLowerCase().replace(/[^a-z0-9-]+/g, '-').replace(/^-|-$/g, '');
      if (!id) throw new Error('Give the machine a name.');
      await fleet.add({
        id, name: name.trim(), reach: 'tunnel',
        socket: socket.trim(), note: note.trim() || undefined,
        aiActions: false,
      });
      setAdding(false); setName(''); setSocket(''); setNote('');
      onChanged();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    }
  };

  const remove = async (m: Machine) => {
    try { await fleet.remove(m.id); setRemoving(''); onChanged(); }
    catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
  };

  return <>
    <div className="settings-section-heading">
      <div>
        <h2>Machines</h2>
        <p>Each machine runs its own Agent and keeps its own data. Nothing is sent between them.</p>
      </div>
      <button className="ek-btn" data-variant="primary" onClick={() => { setAdding(true); setError(''); }}>Add machine</button>
    </div>

    {error && <div className="settings-notice error" role="alert">{error}</div>}

    {adding && <form className="settings-editor" onSubmit={add} aria-label="Add a machine">
      <h3>Add a machine</h3>
      <p>
        On the other machine, make sure your SSH user is in the <code>symbiot</code> group,
        then forward its socket to this one:
      </p>
      {/* P5: a command to copy, never assembled from anything the far machine said. */}
      <pre className="settings-command">ssh -nNT -L /tmp/symbiot-vps.sock:/run/symbiot/symbiotd.sock you@your-vps</pre>
      <p>Check it works before adding it here: <code>symbiot status --socket /tmp/symbiot-vps.sock</code></p>
      <label className="settings-field"><span><strong>Name</strong></span>
        <input autoFocus required maxLength={60} value={name} onChange={e => setName(e.target.value)} placeholder="vps" /></label>
      <label className="settings-field"><span><strong>Forwarded socket</strong><small>The path on THIS machine that the tunnel created.</small></span>
        <input required value={socket} onChange={e => setSocket(e.target.value)} placeholder="/tmp/symbiot-vps.sock" spellCheck={false} /></label>
      <label className="settings-field"><span><strong>Note</strong><small>Optional. Usually the ssh command, so you can find it again.</small></span>
        <input value={note} onChange={e => setNote(e.target.value)} /></label>
      <div className="settings-actions">
        <button className="ek-btn" data-variant="primary" type="submit">Add machine</button>
        <button className="ek-btn" data-variant="secondary" type="button" onClick={() => setAdding(false)}>Cancel</button>
      </div>
    </form>}

    <div className="settings-endpoint-list">
      {machines.map(m => <article key={m.id} className="settings-endpoint">
        <div className="settings-endpoint-top">
          <div>
            <h3>{m.name}{m.id === fleet.activeId() ? ' · on screen' : ''}</h3>
            <code>{m.socket ?? 'found automatically'}</code>
          </div>
          <span className="settings-pill">{m.reach === 'local' ? 'This machine' : 'SSH tunnel'}</span>
        </div>
        <div className="settings-endpoint-meta">
          <span>{fleet.subFor(m.id)}</span>
          {m.note && <span>{m.note}</span>}
        </div>

        {m.reach !== 'local' && <>
          <p className="settings-check" role="note">{TUNNEL_NOTE}</p>
          <label className="settings-field">
            <span>
              <strong>Let this App send AI actions here</strong>
              <small>
                A preference, not a permission: this App will not send them.
                The Agent on that machine cannot refuse them over a tunnel.
              </small>
            </span>
            <input type="checkbox" checked={m.aiActions === true}
                   onChange={async e => { await fleet.setAiActions(m.id, e.target.checked); onChanged(); }} />
          </label>
        </>}

        <div className="settings-actions">
          {m.id !== fleet.activeId() &&
            <button className="ek-btn" data-variant="secondary" onClick={() => { fleet.setActive(m.id); onChanged(); }}>Show this machine</button>}
          {m.reach !== 'local' &&
            <button className="ek-btn" data-variant="ghost" onClick={() => setRemoving(m.id)}>Remove</button>}
        </div>

        {removing === m.id && <div className="settings-notice">
          <p>Remove {m.name}? The connection closes now. Nothing on that machine changes, and its Agent keeps running and keeps its own data.</p>
          <div className="settings-actions">
            <button className="ek-btn" data-variant="danger" onClick={() => void remove(m)}>Remove machine</button>
            <button className="ek-btn" data-variant="secondary" onClick={() => setRemoving('')}>Keep it</button>
          </div>
        </div>}
      </article>)}
    </div>

    <p className="settings-footnote">
      Pairing over mTLS — a one-time code, a pinned certificate, and roles the
      Agent itself enforces — is specified and not built. Until then a tunnel is
      the honest way to watch another machine, and it grants whatever your SSH
      login grants.
    </p>
  </>;
}
