import { useEffect, useState } from 'react';
import type { Snapshot } from '../runtime';
import { hasDesktopNoticePermission, requestDesktopNoticePermission } from '../desktopNotifications';
import { isUrgentAlert } from '../desktopNoticeTracker';
const KEY = 'symbiot.desktop-notices-enabled';

export default function NoticePreferences({ snapshot }: { snapshot: Snapshot }) {
  const [enabled, setEnabled] = useState(() => localStorage.getItem(KEY) === 'true');
  const [message, setMessage] = useState('');
  const [digest, setDigest] = useState<string | null>(null);
  useEffect(() => {
    if (!enabled) return;
    let active = true;
    void hasDesktopNoticePermission().then(granted => {
      if (active && !granted) {
        localStorage.setItem(KEY, 'false');
        setEnabled(false);
        setMessage('System notification permission was revoked. Notices are off.');
      }
    }).catch(() => {
      if (active) {
        localStorage.setItem(KEY, 'false');
        setEnabled(false);
        setMessage('System notification permission could not be checked. Notices are off.');
      }
    });
    return () => { active = false; };
  }, [enabled]);
  const enable = async () => {
    try {
      if (!(await requestDesktopNoticePermission())) {
        setMessage('Permission is unavailable or was not granted. Notices remain off.');
        return;
      }
      localStorage.setItem(KEY, 'true');
      setEnabled(true);
      setMessage('Notices enabled for new alerts. Lock-screen text stays generic.');
    } catch {
      setMessage('Desktop notification permission could not be checked. Notices remain off.');
    }
  };
  const disable = () => {
    localStorage.setItem(KEY, 'false');
    setEnabled(false);
    setMessage('Desktop notices are off.');
  };
  const build = () => {
    const rows = snapshot.alerts.state === 'ready' ? snapshot.alerts.value : [];
    const since = Date.now() - 86400000;
    const recent = rows.filter((row: any) => Date.parse(row.alert?.created ?? '') >= since);
    const open = recent.filter((row: any) => row.alert?.status === 'open').length;
    const urgent = recent.filter((row: any) => ['open', 'acknowledged'].includes(row.alert?.status) && isUrgentAlert(row)).length;
    setDigest(snapshot.alerts.state === 'ready'
      ? 'Last 24 hours · ' + recent.length + ' retained alerts · ' + open + ' still open · ' + urgent + ' need attention.'
      : 'Alert history is unavailable; no digest was generated.');
  };
  return <section aria-label="Desktop notices and digest">
    <h3>Desktop notices and digest</h3>
    <p>New alert notices are off by default. When enabled, notices use generic text that is safe to show on a locked screen.</p>
    {enabled ? <button type="button" onClick={disable}>Turn off desktop notices</button> : <button type="button" onClick={() => void enable()}>Enable desktop notices</button>}
    <button type="button" onClick={build}>Build 24-hour digest</button>
    {message && <p role="status">{message}</p>}
    {digest && <p role="status">{digest}</p>}
  </section>;
}
