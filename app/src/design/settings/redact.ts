const MASK = '••• redacted •••';
export function redact(text: string): string {
    return text.replace(/-----BEGIN [^-]*PRIVATE KEY-----[\s\S]*?-----END [^-]*PRIVATE KEY-----/g, MASK)
        .replace(/\b(?:AKIA|ASIA)[A-Z0-9]{12,}|\b(?:ghp_|gho_|ghs_|glpat-|sk_live_|xoxb-|xoxp-)[A-Za-z0-9_./+=:-]+/gi, MASK)
        .replace(/\b(?:[A-Z0-9_]*(?:SECRET|TOKEN|PASSWORD|PASSWD|API_KEY|CREDENTIAL)[A-Z0-9_]*|Authorization|Proxy-Authorization|Cookie|Set-Cookie|X-Api-Key|X-Auth-Token)\s*[:=]\s*(?:"[^"]*"|'[^']*'|[^\s,;}]+(?: [^\s,;}]+)?)/gi, match => match.replace(/([:=]\s*)[\s\S]*/, '$1' + MASK));
}
