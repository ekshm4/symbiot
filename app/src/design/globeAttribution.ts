/** Labels only evidence attached to an observed destination; an IP can host many sites. */
export function globeAttribution(record: {programs?: {executable?: string}[]; domains?: string[]}) {
  const apps=[...new Set((record.programs??[]).map(p=>p.executable?.split('/').filter(Boolean).at(-1)?.trim()).filter((v):v is string=>!!v))].slice(0,8);
  const domains=[...new Set((record.domains??[]).map(d=>d.trim()).filter(Boolean))].slice(0,8);
  return {
    apps: apps.length?apps.join(', '):'App not identified',
    domains: domains.length?domains.join(', '):'Domain not observed',
    appCount:apps.length,domainCount:domains.length,
  };
}
