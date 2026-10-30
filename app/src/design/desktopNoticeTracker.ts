type AlertRow = { alert?: { id?: string; status?: unknown; severity?: unknown } };
export function isUrgentAlert(row: AlertRow): boolean {
  const severity = row.alert?.severity;
  return typeof severity === 'number' && Number.isInteger(severity) && severity >= 4 && severity <= 5;
}
export type NoticeTracker = { agentId: string; ids: Set<string> | null };
export function observeActNowAlerts(tracker: NoticeTracker, agentId: string, rows: AlertRow[], historyReady: boolean) {
  if (!historyReady) return { tracker, newCount: 0 };
  const ids = new Set(rows.map(row => row.alert?.id).filter((id): id is string => !!id));
  if (tracker.agentId !== agentId || tracker.ids === null) return { tracker: { agentId, ids }, newCount: 0 };
  const newCount = rows.filter(row => row.alert?.id && !tracker.ids!.has(row.alert.id) && row.alert.status === 'open' && isUrgentAlert(row)).length;
  return { tracker: { agentId, ids }, newCount };
}
