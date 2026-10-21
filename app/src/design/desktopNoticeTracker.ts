type AlertRow = { alert?: { id?: string; status?: unknown; severity?: unknown } };
export type NoticeTracker = { agentId: string; ids: Set<string> | null };
export function observeActNowAlerts(tracker: NoticeTracker, agentId: string, rows: AlertRow[], historyReady: boolean) {
  if (!historyReady) return { tracker, newCount: 0 };
  const ids = new Set(rows.map(row => row.alert?.id).filter((id): id is string => !!id));
  if (tracker.agentId !== agentId || tracker.ids === null) return { tracker: { agentId, ids }, newCount: 0 };
  const newCount = rows.filter(row => row.alert?.id && !tracker.ids!.has(row.alert.id) && row.alert.status === 'open' && row.alert.severity === 'act_now').length;
  return { tracker: { agentId, ids }, newCount };
}
