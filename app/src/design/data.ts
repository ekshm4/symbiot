// Demo fixtures preserved from the prototype; no daemon or live system access.
export const IC: any = (n: any) => 'url(/icons/' + n + '.svg)';
export const TONE: any = {
    error: { fg: 'var(--error-text)', bg: 'var(--error-bg)', ring: 'var(--error-border)' },
    warning: { fg: 'var(--warning-text)', bg: 'var(--warning-bg)', ring: 'var(--warning-border)' },
    success: { fg: 'var(--success-text)', bg: 'var(--success-bg)', ring: 'var(--success-border)' },
    info: { fg: 'var(--info-text)', bg: 'var(--info-bg)', ring: 'var(--info-border)' },
    neutral: { fg: 'var(--text-secondary)', bg: 'var(--gray-3)', ring: 'var(--black-a8)' },
    none: { fg: 'var(--text-tertiary)', bg: 'transparent', ring: 'transparent' },
};
export const ST: any = { flagged: 'error', watch: 'warning', ok: 'neutral' };
export const STL: any = { flagged: 'Flagged', watch: 'Watch', ok: 'OK' };
export const DIRS: any = ['Quiet', 'Instrument', 'Glass'];
export const SCREENS: any = { home: 'Home', globe: 'Globe', tree: 'Services tree', core: 'Core', river: 'River', events: 'Event stream', plans: 'Plans', rules: 'Rules', audit: 'Audit log', inspect: 'Deep inspection', privacy: 'Privacy policies', modules: 'Modules', review: 'Review & label', training: 'Training', terminal: 'Terminal', diff: 'Diff & checkpoints', canvas: 'Canvas', settings: 'Settings' };
export const NAV: any = [
    { h: 'Overview' }, { id: 'home', icon: 'house' },
    { h: 'See' }, { id: 'globe', icon: 'globe' }, { id: 'tree', icon: 'list-tree' }, { id: 'core', icon: 'cpu' }, { id: 'river', icon: 'waves' }, { id: 'events', icon: 'activity' },
    { h: 'Act' }, { id: 'plans', icon: 'list-checks' }, { id: 'rules', icon: 'shield-check' }, { id: 'audit', icon: 'scroll-text' },
    { h: 'Traffic' }, { id: 'inspect', icon: 'radar' }, { id: 'privacy', icon: 'lock' },
    { h: 'Protect' }, { id: 'modules', icon: 'blocks' },
    { h: 'Learn' }, { id: 'review', icon: 'tags' }, { id: 'training', icon: 'graduation-cap' },
    { h: 'Build' }, { id: 'terminal', icon: 'square-terminal' }, { id: 'diff', icon: 'git-compare' }, { id: 'canvas', icon: 'workflow' },
];
export const HOME: any = [30.06, -1.95];
export const EP: any = [
    ['moscow', 'Moscow', 'RU', 37.62, 55.75, 'raw IP · no domain', '.sysupd', 9987, '185.220.101.4:4444', 1, 'flagged'],
    ['sofia', 'Sofia', 'BG', 23.32, 42.7, 'raw IP · no domain', 'node', 7731, '91.207.4.18:4242', 1, 'flagged'],
    ['ashburn', 'Ashburn', 'US', -77.49, 39.04, 'ec2-54-85-22-141.compute-1', 'python3', 4412, '54.85.22.141:443', 2, 'watch'],
    ['frankfurt', 'Frankfurt', 'DE', 8.68, 50.11, 'github.com', 'git', 6120, '140.82.121.4:443', 3, 'ok'],
    ['amsterdam', 'Amsterdam', 'NL', 4.9, 52.37, 'registry.npmjs.org', 'node', 7731, '104.16.24.35:443', 1, 'ok'],
    ['dublin', 'Dublin', 'IE', -6.26, 53.35, 's3.eu-west-1.amazonaws.com', 'aws-cli', 5520, '52.218.48.1:443', 1, 'ok'],
    ['paris', 'Paris', 'FR', 2.35, 48.86, 'fonts.gstatic.com', 'chrome', 2210, '142.250.75.3:443', 2, 'ok'],
    ['sanjose', 'San Jose', 'US', -121.89, 37.34, 'zoom.us', 'zoom', 3301, '170.114.52.2:443', 1, 'ok'],
    ['singapore', 'Singapore', 'SG', 103.82, 1.35, 'ntp.ubuntu.com', 'timesyncd', 402, '91.189.91.157:123', 1, 'ok'],
    ['joburg', 'Johannesburg', 'ZA', 28.05, -26.2, 'mirror.ac.za', 'apt', 6630, '196.21.0.8:443', 1, 'ok'],
    ['nairobi', 'Nairobi', 'KE', 36.82, -1.29, 'dns.kenet.or.ke', 'resolved', 398, '196.200.16.2:53', 2, 'ok'],
].map((a: any) => ({ id: a[0], city: a[1], cc: a[2], lon: a[3], lat: a[4], host: a[5], proc: a[6], pid: a[7], ip: a[8], conns: a[9], status: a[10] }));
export const TREE: any = [
    ['systemd', 'systemd', '0.1%', 0, 0, null, 1, true, '/sbin/init splash'],
    ['nm', 'NetworkManager', '0.4%', 1, 1, 'systemd', 612, true, '/usr/sbin/NetworkManager --no-daemon'],
    ['symbiotd', 'symbiotd', '2.1%', 1, 2, 'systemd', 812, true, '/opt/symbiot/symbiotd --bind 127.0.0.1'],
    ['chrome', 'chrome', '11.6%', 1, 3, 'systemd', 2210, true, '/opt/google/chrome/chrome'],
    ['renderer', 'chrome — renderer meet', '4.2%', 2, 4, 'chrome', 2288, true, 'chrome --type=renderer --lang=en-US'],
    ['zoom', 'zoom', '3.0%', 1, 5, 'systemd', 3301, true, '/opt/zoom/zoom'],
    ['cron', 'cron', '0.0%', 1, 6, 'systemd', 501, true, '/usr/sbin/cron -f'],
    ['sysupd', '.sysupd (masquerading)', '18.4%', 2, 7, 'cron', 9987, false, '/tmp/.cache/.sysupd -c 185.220.101.4:4444', 'flagged', 'unsigned · outbound :4444 · child of cron'],
    ['bash', 'bash', '0.1%', 1, 8, 'systemd', 6980, true, '-bash'],
    ['python', 'python3 rec.py', '6.3%', 2, 9, 'bash', 4412, true, 'python3 ~/scripts/rec.py --device default', 'watch', 'holding the mic open 6 min · no call app'],
    ['node', 'node server.js', '1.8%', 2, 10, 'bash', 7731, true, 'node ~/dev/api/server.js'],
].map((a: any) => ({ id: a[0], name: a[1], cpu: a[2], col: a[3], row: a[4], parent: a[5], pid: a[6], signed: a[7], cmd: a[8], status: a[9] || 'ok', note: a[10] || '' }));
export const CORE: any = [
    ['net', 'Network', '266/min', 40, 30], ['cam', 'Camera', 'off', 40, 100], ['mic', 'Mic', 'watch · 1 open', 40, 170, 'warning'], ['cmd', 'Commands', '32/min', 40, 240], ['agent', 'Agent runs', '3/min', 40, 310], ['audit', 'Self-audit', '87/min', 40, 380],
    ['red', 'Redaction', '314/min', 270, 214], ['sql', 'Sqlite', '347/min', 660, 100], ['feat', 'Features', '37 win/min', 840, 100], ['anom', 'Anomalies', 'flagged · 3', 660, 330, 'error'], ['iso', 'Isolation forest', '58 scored', 840, 330],
].map((a: any, i: any) => ({ id: a[0], name: a[1], sub: a[2], x: a[3] + 70, y: a[4], tone: a[5], i }));
export const LANES: any = [
    ['net', 'Network', 273, 10, 'chrome 41% · git 22% · node 18%', '1s ago', [{ x: 62, label: 'node → 91.207.4.18:4242', t: 'error' }]],
    ['cam', 'Camera', 0, 0, '—', '32 min ago', []],
    ['mic', 'Mic', 16, 3, 'python3 100%', '2s ago', [{ x: 48, label: 'python3 holding mic · 6 min', t: 'warning' }]],
    ['cmd', 'Commands', 33, 4, 'bash 61% · zsh 39%', '4s ago', []],
    ['agent', 'Agent runs', 20, 3, 'symbiot-agent 100%', '9s ago', []],
    ['audit', 'Self-audit', 126, 6, 'symbiotd 100%', '1s ago', []],
    ['redact', 'Redaction', 38, 3, 'env 54% · .env files 46%', '3s ago', []],
].map((a: any) => ({ id: a[0], name: a[1], rate: a[2], n: a[3], top: a[4], last: a[5], pins: a[6] }));
export const EVENTS: any = [
    ['20:05:02', 'Network', '.sysupd', 9987, 'outbound 4444 → 185.220.101.4 (Moscow)', 'Flagged'],
    ['20:04:51', 'Mic', 'python3', 4412, 'mic held open 6 min, no call app running', 'Watch'],
    ['20:03:40', 'Agent run', 'symbiot-agent', 3990, 'explain pid 3990 → 91.207.4.18', ''],
    ['20:01:40', 'Command', 'bash', 6980, 'env | grep AWS — 3 values redacted', 'Redacted'],
    ['20:00:12', 'Network', 'node', 7731, 'outbound 4242 → 91.207.4.18 (Sofia)', 'Flagged'],
    ['19:58:30', 'Network', 'python3', 4412, 'HTTPS → ec2-54-85-22-141 (Ashburn)', 'Watch'],
    ['19:57:02', 'Self-audit', 'symbiotd', 812, 'hash chain verified · 1,284 entries', ''],
    ['19:55:41', 'Command', 'git', 6120, 'git fetch origin', ''],
    ['19:54:10', 'Network', 'git', 6120, 'HTTPS → github.com (Frankfurt)', ''],
    ['19:52:08', 'Agent run', 'symbiot-agent', 3990, 'summarize last hour (local model)', ''],
    ['19:50:33', 'Camera', 'uvcvideo', 211, 'camera off · no access requests', ''],
    ['19:49:02', 'Command', 'bash', 6980, 'export API_KEY=•••• — 1 value redacted', 'Redacted'],
    ['19:47:44', 'Self-audit', 'symbiotd', 812, 'rules reloaded · 5 active', ''],
    ['19:45:10', 'Network', 'node', 7731, 'HTTPS → registry.npmjs.org (Amsterdam)', ''],
].map((a: any, i: any) => ({ id: 'e' + i, time: a[0], type: a[1], prog: a[2], pid: a[3], what: a[4], verdict: a[5] }));
export const LIVE_EV: any = [['Network', 'git', 6120, 'HTTPS → github.com (Frankfurt)'], ['Command', 'zsh', 7012, 'ls ~/projects'], ['Self-audit', 'symbiotd', 812, 'hash chain verified'], ['Network', 'chrome', 2210, 'HTTPS → fonts.gstatic.com (Paris)']];
export const EV_TYPE_ICON: any = { Network: 'globe', Command: 'terminal', 'Agent run': 'bot', Mic: 'mic', Camera: 'camera', 'Self-audit': 'shield-check' };
export const EV_TABS: any = [['all', 'All', null], ['net', 'Network', ['Network']], ['cmd', 'Commands', ['Command']], ['mc', 'Mic & camera', ['Mic', 'Camera']], ['agent', 'Agent runs', ['Agent run']], ['audit', 'Self-audit', ['Self-audit']]];
export const RULES: any = [
    ['R-001', 'Known git hosts', 'Pre-label', "network_dest contains 'github.com'", 'Built-in', 42],
    ['R-002', 'Odd ports', 'Detect', "network_dest regex ':(4444|1337|31337)$'", 'Built-in', 2],
    ['R-003', 'Package managers', 'Pre-label', "command contains 'apt' | 'npm' | 'pip'", 'Built-in', 17],
    ['R-102', 'Unsigned child of cron', 'Respond', "proc.parent == 'cron' and not proc.signed", 'Copilot', 1],
    ['R-104', 'Mic without a call app', 'Detect', "device == 'mic' and not app.is_call", 'Copilot', 1],
].map((a: any) => ({ id: a[0], name: a[1], mode: a[2], rule: a[3], src: a[4], hits: a[5] }));
export const AUDIT: any = [
    ['20:03:40', 'Operator', 'AI call', 'explain pid 3990 → 91.207.4.18', 'a91f…3c07'],
    ['20:03:12', 'You', 'Confirmation', 'deny · plan “quarantine unsigned binaries”', '5d20…e1b4'],
    ['20:01:40', 'Symbiot', 'Action', 'redact 3 values in bash env output', 'c7e3…0a92'],
    ['19:52:08', 'Operator', 'Remote call', 'POST hooks.slack.com — blocked, 127.0.0.1 only', '18bb…77f0'],
    ['19:50:00', 'Rules', 'Blocked', 'R-102 held .sysupd spawn for review', 'f04a…b3d1'],
    ['19:48:22', 'You', 'Confirmation', 'approve · plan “rotate leaked key reference”', '9e61…24ac'],
    ['19:47:44', 'Rules', 'Action', 'reload 5 rules', '3a0c…d5e8'],
    ['19:40:05', 'Symbiot', 'Denied', 'outbound :4444 from .sysupd held for review', '77d2…91fe'],
].map((a: any, i: any) => ({ id: 'a' + i, time: a[0], actor: a[1], kind: a[2], input: a[3], hash: a[4] }));
export const ACTOR: any = { You: ['user', 'You'], Symbiot: ['shield-check', 'Symbiot'], Operator: ['bot', 'Operator · llama-3.1-8b'], Rules: ['scroll-text', 'Rules'] };
export const AUD_TABS: any = [['all', 'All', null], ['conf', 'Confirmations', ['Confirmation']], ['ai', 'AI & remote calls', ['AI call', 'Remote call']], ['blk', 'Blocked & denied', ['Blocked', 'Denied']]];
export const PLANS: any = [
    { id: 'docker', kind: 'Standard', status: 'Awaiting you', tone: 'info', title: 'Clean up docker images older than 30 days', by: 'AI proposed this · Operator · llama-3.1-8b (local)',
        steps: [['Scan local docker images', 'docker image ls --format json'], ['Select images older than 30 days', "jq '.[] | select(.CreatedSince > \"30 days\")'", '6 images · 2.4 GB'], ['Remove 6 images', 'docker image rm 3f2a 9c1d 77ab e012 5b6c a4d9'], ['Prune dangling layers', 'docker image prune -f']] },
    { id: 'block', kind: 'Respond', status: 'Failed step', tone: 'warning', title: 'Block 91.207.4.18 and keep node running', by: 'AI proposed this · Operator · llama-3.1-8b (local)', done: 1, failed: 1, failNote: 'nft needs root — approve the elevated step or run it yourself', outcome: 'Step 2 failed at 20:00:40. Nothing else ran. Retry with elevated permission or edit the plan.',
        steps: [['Snapshot connections for node', 'ss -tnp | grep 7731'], ['Add firewall rule', 'nft add rule inet filter output ip daddr 91.207.4.18 drop'], ['Verify node still serves', 'curl -s 127.0.0.1:3000/health']] },
    { id: 'quar', kind: 'Respond', status: 'Denied', tone: 'neutral', title: 'Quarantine unsigned binaries in ~/.local/bin', by: 'Rule R-102 proposed this', done: 0, outcome: 'You denied this at 20:03:12. Logged to the audit log.',
        steps: [['List unsigned binaries', 'find ~/.local/bin -type f -perm -u+x'], ['Move to quarantine', 'mv ~/.local/bin/{tool,sync} ~/.symbiot/quarantine/']] },
    { id: 'rotate', kind: 'Standard', status: 'Done', tone: 'success', title: 'Rotate leaked key reference in .env', by: 'AI proposed this · Operator · llama-3.1-8b (local)', done: 2, outcome: 'Completed at 19:48:40 after your approval. 2 steps, 0 errors.',
        steps: [['Redact key in shell history', 'sed -i "/API_KEY=/d" ~/.bash_history'], ['Replace .env value with placeholder', 'sed -i "s/^API_KEY=.*/API_KEY=<rotate-me>/" .env']] },
];
export const SUGG: any = {
    home: ['What needs me today?', 'Is anything leaving this machine?', 'Summarize the last hour'],
    globe: ['Why is Moscow flagged?', 'Which endpoints are new today?', 'Is Ashburn safe?'],
    tree: ['What started .sysupd?', 'Which processes are unsigned?', 'Why is python3 on watch?'],
    core: ['What am I looking at?', 'Where do anomalies come from?', 'Is anything sent off-device?'],
    river: ['Anything unusual here?', "What's holding the mic?", 'Explain the flagged dot'],
    events: ['What am I looking at?', 'Anything unusual here?', 'What should I do next?'],
    plans: ['What does this plan do?', 'Why did the block step fail?', 'Is it safe to run?'],
    rules: ['Which rule caught .sysupd?', 'Suggest a rule for odd ports', 'What does pre-label mean?'],
    inspect: ['Why is the :4242 connection flagged?', 'What did the WhatsApp policy change?', 'Should I turn on TLS interception?'],
    privacy: ['What does strip identity do?', 'Is TLS interception safe?', 'Suggest a policy for trackers'],
    modules: ['Which failing check matters most?', 'Why is Dependency Scan degraded?', 'What does File Watch record?'],
    review: ['Why is e4 suspicious?', 'How many labels until training?', 'What makes a good label?'],
    training: ['What does the gate mean?', 'How good is model v3?', 'When does it retrain?'],
    terminal: ['What did env | grep AWS leak?', 'Explain ls -la', 'How do plans from plain language work?'],
    diff: ['What changed in redact.toml?', 'Is restoring safe?', 'Who made these changes?'],
    canvas: ['What can My app reach?', 'Is Chrome using the camera?', 'Why is Shell idle?'],
    alert: ['What should I do next?', 'Is anything leaving this machine?', 'Summarize the last hour'],
    audit: ['What am I looking at?', 'Anything unusual here?', 'What should I do next?'],
};
export const ANSWERS: any = {
    'What needs me today?': 'Two things need a decision now:\n1. .sysupd — an unsigned child of cron — is trying to reach 185.220.101.4:4444 in Moscow. Outbound is held.\n2. node is talking to a raw IP in Sofia; the plan to block it failed on step 2 (needs root).\n\nTwo more are on watch: python3 rec.py holding the mic, and python3 calling an EC2 host in Ashburn.',
    'Is anything leaving this machine?': 'No. Sent off this machine: 0 B. One remote call (POST hooks.slack.com) was blocked at 19:52 because Symbiot is bound to 127.0.0.1 only.',
    'Why is Moscow flagged?': '.sysupd (pid 9987) opened an outbound connection on port 4444 — a common reverse-shell port — to a raw IP with no domain. It is unsigned and was started by cron. Rule R-002 (odd ports) flagged it.',
    'What started .sysupd?': 'cron (pid 501) started it. Its binary lives in /tmp/.cache, it is unsigned, and it is using 18.4% CPU. Its name imitates a system updater — that is why it is marked masquerading.',
    'Why did the block step fail?': 'nft needs root and Symbiot never escalates on its own. Approve the elevated step, or run the command yourself — it is shown in step 2.',
};
export const FALLBACK: any = (s: any) => 'Here is the short version for ' + s + ': 2 items need you (.sysupd → Moscow and node → Sofia), both flagged and held. Nothing has left 127.0.0.1. I can draft a plan to block them — you confirm before anything runs.';
export const SUBS: any = { net: [['chrome'], ['git'], ['node', 'error']], cam: [['uvcvideo']], mic: [['pipewire'], ['python3', 'warning']], cmd: [['bash'], ['zsh']], agent: [['symbiot-agent']], audit: [['symbiotd']] };
export const CTX: any = [['machine', 'machine · laptop', 'laptop', 'Machine'], ['sysupd', '.sysupd · pid 9987', 'cpu', 'Process'], ['node', 'node · pid 7731', 'cpu', 'Process'], ['python', 'python3 rec.py · pid 4412', 'cpu', 'Process'], ['moscow', 'Moscow · 185.220.101.4', 'globe', 'Endpoint'], ['sofia', 'Sofia · 91.207.4.18', 'globe', 'Endpoint'], ['ashburn', 'Ashburn · ec2-54-85-22-141', 'globe', 'Endpoint'], ['plan', 'Plan · block 91.207.4.18', 'list-checks', 'Plan'], ['r102', 'R-102 · unsigned child of cron', 'shield-check', 'Rule']];
export const TREE_DEF: any = (n: any) => ({ x: 20 + n.col * 150, y: 18 + n.row * 40 });
export const SITES: any = [
    ['s1', '20:05:10', 'GET', 'meet.google.com', '142.250.74.174', '1.8 MB', 'TLS 1.3', 200, 'ok', false, [['Host', 'meet.google.com'], ['User-Agent', 'Mozilla/5.0'], ['Cookie', '••• redacted •••'], ['Sec-Fetch-Site', 'same-origin']], [['content-type', 'text/html'], ['strict-transport-security', 'max-age=31536000'], ['set-cookie', '••• redacted •••']]],
    ['s2', '20:04:52', 'POST', 'api.whatsapp.com', '157.240.22.52', '4.2 KB', 'TLS 1.3', 200, 'ok', true, [['Host', 'api.whatsapp.com'], ['User-Agent', 'WhatsApp/2.24 → generic (policy)'], ['X-Forwarded-For', 'stripped by policy'], ['Authorization', '••• redacted •••']], [['content-type', 'application/json'], ['set-cookie', 'blocked by policy']]],
    ['s3', '19:59:30', 'CONNECT', 'unknown :4242', '91.207.4.18', '48.2 MB', 'none', 0, 'hot', false, [['(no http)', 'raw socket'], ['process', 'node (pid 7731)'], ['first seen', 'today 19:59']], [['flagged', 'isolation score −0.71'], ['action', 'awaiting your review']]],
    ['s4', '19:58:51', 'GET', 'github.com', '140.82.113.26', '340 KB', 'TLS 1.3', 200, 'ok', true, [['Host', 'github.com'], ['User-Agent', 'Mozilla/5.0'], ['Referer', 'stripped cross-site']], [['content-type', 'text/html']]],
    ['s5', '19:56:02', 'POST', 'metrics.telemetry.ubuntu.com', '185.125.188.58', '0 B', 'TLS 1.3', 0, 'off', true, [['Host', 'metrics.telemetry.ubuntu.com'], ['Client-ID', '7f3a-…-91c2 → null']], [['blocked', 'Block OS telemetry policy']]],
    ['s6', '19:51:40', 'GET', '128.199.75.12:8080', '128.199.75.12', '1.4 MB', 'plain HTTP', 200, 'warn', false, [['Host', '128.199.75.12:8080'], ['User-Agent', 'curl/8.5.0']], [['content-type', 'text/x-shellscript'], ['note', 'script downloaded over plain HTTP']]],
].map((a: any) => ({ id: a[0], time: a[1], method: a[2], host: a[3], ip: a[4], size: a[5], tls: a[6], status: a[7], tone: a[8], pol: a[9], req: a[10], res: a[11] }));
export const POLS: any = [['Messaging apps: strip identity', 'WhatsApp, Slack · 3 rules', 'POST /v2/messages', [['X-Forwarded-For: 82.14.9.3', 'strip'], ['User-Agent: WhatsApp/2.24 (Linux)', 'rewrite', 'User-Agent: Mozilla/5.0 (generic)'], ['Set-Cookie: presence=on', 'block']]], ['Search: no referrer, private DNS', 'all browsers · 3 rules', 'GET /search?q=…', [['Referer: https://mail.example.com/inbox', 'strip'], ['DNS: system resolver', 'rewrite', 'DNS: DoH 127.0.0.1:5053'], ['Cookie: _ga=GA1.2… (3rd-party)', 'block']]], ['Block OS telemetry', 'ubuntu-report, apport · 2 rules', 'POST /v1/telemetry', [['Host: metrics.telemetry.ubuntu.com', 'block'], ['Client-ID: 7f3a-…-91c2', 'rewrite', 'Client-ID: null']]]];
export const MODS: any = [
    ['config', 'Config Check', 'Checks this machine against a hardening baseline — SSH, firewall, updates, permissions.', 'running', '0 dropped events', 'shield-check', 24, 31, 'checks'],
    ['vuln', 'Vuln Check', 'Matches installed packages against known vulnerabilities.', 'running', '0 dropped events', 'bug', 1284, 1288, 'packages'],
    ['secret', 'Secret Scan', 'Finds exposed keys and passwords in files and shell history.', 'running', '0 dropped events', 'key-round', 2212, 2214, 'files'],
    ['deps', 'Dependency Scan', 'Flags vulnerable or fake packages in npm, pip and cargo projects.', 'degraded', '12 dropped events · cargo index stale', 'package', 388, 391, 'packages'],
    ['fim', 'File Watch', 'Records every change to watched files — what changed, and which process did it.', 'running', '0 dropped events', 'file-search', 143, 144, 'files'],
    ['threat', 'Threat Scan', 'Looks for malware by signature and by behavior.', 'running', '0 dropped events', 'radar', 2113, 2114, 'files'],
    ['sysmap', 'System Map', 'A live inventory of hardware, OS, packages, interfaces, ports and processes.', 'off', '—', 'map', 0, 0, 'items'],
    ['usb', 'USB Guard', 'Asks before a new USB device can talk to this machine.', 'off', '—', 'usb', 0, 0, 'devices'],
    ['kill', 'Kill Switch', 'Cuts the internet in one click, except for an allowlist you control.', 'off', '—', 'power', 0, 0, 'rules'],
    ['health', 'Health Probes', 'Watches disk, memory, load and temperature against thresholds.', 'off', '—', 'heart-pulse', 0, 0, 'probes'],
].map((a: any) => ({ id: a[0], name: a[1], desc: a[2], st: a[3], meta: a[4], icon: a[5], passed: a[6], total: a[7], unit: a[8] }));
export const MROWS: any = {
    config: [['CIS 5.2.11', 'SSH password authentication disabled', 'hot', "sudo sed -i 's/^PasswordAuthentication yes/PasswordAuthentication no/' /etc/ssh/sshd_config && sudo systemctl reload ssh"], ['CIS 3.5.1', 'Firewall (ufw) enabled', 'hot', 'sudo ufw default deny incoming && sudo ufw enable'], ['CIS 1.9', 'Automatic security updates on', 'warn', 'sudo apt install unattended-upgrades && sudo dpkg-reconfigure -plow unattended-upgrades'], ['CIS 6.1.10', 'No world-writable files in /etc', 'warn', 'sudo chmod o-w /etc/cron.d/updater'], ['CIS 1.5.3', 'Core dumps restricted', 'warn', "echo '* hard core 0' | sudo tee -a /etc/security/limits.conf"], ['CIS 3.3.2', 'ICMP redirects not accepted', 'warn', 'sudo sysctl -w net.ipv4.conf.all.accept_redirects=0'], ['CIS 1.6.1', 'AppArmor enabled', 'warn', 'sudo systemctl enable --now apparmor'], ['CIS 5.2.8', 'SSH root login disabled', 'ok'], ['CIS 4.1.1', 'auditd installed and running', 'ok'], ['SYM 1.2', 'Symbiot listens on 127.0.0.1 only', 'ok'], ['CIS 5.4.1', 'Password expiry ≤ 365 days', 'ok']],
    vuln: [['CVE-2024-6387', 'openssh-server · critical', 'hot', 'sudo apt install --only-upgrade openssh-server'], ['CVE-2024-45491', 'libexpat1 · high', 'hot', 'sudo apt install --only-upgrade libexpat1'], ['CVE-2024-1086', 'linux-image-6.8.0-31 · high', 'warn', 'sudo apt install linux-image-generic && sudo reboot'], ['CVE-2023-4911', 'libc6 · medium', 'warn', 'sudo apt install --only-upgrade libc6'], ['—', '1,284 other packages · no known issues', 'ok']],
    secret: [['bash_history:1182', 'AWS secret key printed in plain text', 'hot', 'sed -i 1182,1183d ~/.bash_history'], ['notes/todo.md:14', 'Password-like string', 'warn', 'symbiot redact --file ~/notes/todo.md --line 14'], ['dev/api/.env', 'API token · mode 600 (only you)', 'ok'], ['.ssh/id_ed25519', 'Private key · passphrase set', 'ok']],
    deps: [['node-ipc@10.1.1', 'Known protestware · npm', 'hot', 'npm install node-ipc@9.2.1'], ['requests 2.31.0', 'CVE-2024-35195 · pip', 'warn', 'pip install -U requests'], ['cargo index', 'Stale for 9 days · results may lag', 'warn', 'cargo update'], ['—', '388 other packages · clean', 'ok']],
    fim: [['/etc/cron.d/updater', 'Created by root via sh at 19:40', 'hot', 'sudo rm /etc/cron.d/updater'], ['~/.bashrc', 'Unchanged since baseline', 'ok'], ['/etc/hosts', 'Unchanged since baseline', 'ok'], ['/etc/ssh/sshd_config', 'Unchanged since baseline', 'ok']],
    threat: [['/tmp/.cache/.sysupd', 'Reverse-shell behavior · unsigned', 'hot', 'symbiot quarantine /tmp/.cache/.sysupd'], ['~/Downloads', '2,114 files scanned · clean', 'ok'], ['/usr/bin', 'Signatures clean', 'ok']],
};
export const LEV: any = [['e1', '20:04:12', 'Network', 'outbound 443 → 140.82.113.26 (chrome)'], ['e2', '20:03:58', 'Command', 'git status'], ['e3', '20:03:30', 'Camera', 'zoom opened /dev/video10'], ['e4', '20:00:12', 'Network', 'outbound 4242 → 91.207.4.18 (node)'], ['e5', '19:59:02', 'Mic', 'mic opened by chrome · meet tab active'], ['e6', '19:58:40', 'Agent run', 'proc.inspect pid 3990'], ['e7', '19:57:12', 'Command', 'env | grep AWS — 3 values redacted'], ['e8', '19:55:41', 'Command', 'apt list --upgradable']].map((a: any) => ({ id: a[0], time: a[1], type: a[2], what: a[3] }));
export const SUGS: any = { e1: ['Normal', 'github.com — seen 412× on this machine'], e4: ['Suspicious', 'port 4242 never seen before · rule R-002 hit'], e5: ['Normal', 'mic + active meet tab — matches routine'], e6: ['Normal', 'matches the agent plan you approved'] };
export const MODELS: any = [{ tag: 'v3', date: 'Sep 24', rate: '0.8%', prec: '0.91', on: '684 labeled events' }, { tag: 'v2', date: 'Sep 12', rate: '1.4%', prec: '0.86', on: '512 labeled events' }, { tag: 'v1', date: 'Aug 30', rate: '2.9%', prec: '0.78', on: '301 labeled events' }];
export const LS: any = [['permissions', 'links', 'owner', 'size', 'modified', 'name'], ['drwxr-xr-x', '7', 'atlas', '4096', 'Sep 29 20:01', '.'], ['drwxr-xr-x', '24', 'atlas', '4096', 'Sep 28 09:12', '..'], ['-rw-r--r--', '1', 'atlas', '1873', 'Sep 29 19:40', 'Cargo.toml'], ['drwxr-xr-x', '4', 'atlas', '4096', 'Sep 29 19:58', 'src'], ['-rw-------', '1', 'atlas', '212', 'Sep 27 11:03', '.env'], ['-rw-r--r--', '1', 'atlas', '5120', 'Sep 29 20:00', 'README.md']];
export const TBLOCKS: any = [
    { id: 'b1', cmd: 'ls -la', header: '20:01:12 · table · 88 ms', kind: 'table', rows: LS.slice(1).map((r: any) => ({ a: r[0], b: r[1], d: r[2], e: r[3], f: r[4], g: r[5], color: r[5] === '.env' ? 'var(--warning-text)' : 'var(--text-primary)' })), explainText: 'Lists the project folder. .env is readable only by you (mode 600) — good, since it holds a token.' },
    { id: 'b2', cmd: 'env | grep AWS', header: '20:01:40 · redacted · 12 ms', kind: 'lines', lines: [{ k: 'AWS_ACCESS_KEY_ID=', masked: true }, { k: 'AWS_SECRET_ACCESS_KEY=', masked: true }, { k: 'AWS_SESSION_TOKEN=', masked: true }, { k: 'AWS_REGION=', v: 'eu-central-1' }], explainText: 'Three secrets were masked before this block was written. Your shell history still has the raw line — Secret Scan flagged ~/.bash_history:1182.' },
    { id: 'b3', cmd: 'git status', header: '20:02:05 · lines · 31 ms', kind: 'lines', lines: [{ k: 'On branch main' }, { k: 'Changes not staged:' }, { k: '  modified:', v: '  src/capture/redact.rs' }, { k: '  modified:', v: '  README.md' }], explainText: 'Two files changed on main and are not staged yet: the redaction code and the README.' },
];
export const CPS: any = [
    { id: 'cp4', title: 'Full AWS masking', meta: '20:01 · redact.toml · You', file: '~/.config/symbiot/redact.toml', desc: 'Masks AWS keys completely instead of keeping the last 4 characters, and adds a rule for session tokens. Applies to new events only.', by: 'You · from the alert “An AWS key was printed…”', lines: [[' ', 12, 12, '[rules.aws_key]'], [' ', 13, 13, 'pattern = "AKIA[0-9A-Z]{16}"'], ['-', 14, '', 'mask = "partial"   # keeps last 4 chars'], ['+', '', 14, 'mask = "full"'], ['+', '', 15, ''], ['+', '', 16, '[rules.aws_session]'], ['+', '', 17, 'pattern = "(?i)aws_session_token=\\S+"'], ['+', '', 18, 'mask = "full"'], [' ', 15, 19, ''], [' ', 16, 20, '[rules.jwt]']] },
    { id: 'cp3', title: 'Block 91.207.4.18', meta: '19:52 · nftables · plan b', file: '/etc/nftables.d/symbiot.nft', desc: 'Drops outbound traffic to 91.207.4.18. node keeps running.', by: 'AI proposed this · Operator · you approved', lines: [[' ', 8, 8, 'chain out {'], [' ', 9, 9, '  type filter hook output priority 0;'], ['+', '', 10, '  ip daddr 91.207.4.18 drop  # plan b · 19:52'], [' ', 10, 11, '}']] },
    { id: 'cp2', title: 'Copilot rule R-201 added (off)', meta: '19:20 · rules.yaml · Copilot', file: '~/.config/symbiot/rules.yaml', desc: 'Adds a detect rule for the mic opening without a call app. Added switched off — you decide whether to turn it on.', by: 'AI Copilot · suggests only', lines: [[' ', 40, 40, '- id: R-102'], [' ', 41, 41, '  mode: respond'], ['+', '', 42, '- id: R-201'], ['+', '', 43, "  rule: mic.open and foreground not in ('zoom','meet','slack')"], ['+', '', 44, '  mode: detect'], ['+', '', 45, '  enabled: false']] },
    { id: 'cp1', title: 'Baseline', meta: '09:00 · all config · Symbiot', file: '~/.config/symbiot/symbiot.toml', desc: 'Snapshot of every config file when Symbiot started this morning. Restoring it undoes all changes since 09:00.', by: 'Symbiot · automatic daily checkpoint', lines: [[' ', 1, 1, '# symbiot · baseline snapshot'], [' ', 2, 2, 'bind = "127.0.0.1:7341"'], [' ', 3, 3, 'capture = ["net", "proc", "cmd", "mic", "cam"]'], [' ', 4, 4, 'redact = "redact.toml"']] },
];
export const CAN: any = {
    system: ['System', 'device · media · proc', 'The machine itself — kernel, devices and processes.', [['Kernel', '6.8.0-31', 1], ['Devices', '/dev/video0 · /dev/video10 · hw:1', 1], ['Processes', '214'], ['Uptime', '3 d 4 h']], 'monitor'],
    chrome: ['Chrome', 'net · media · proc', 'Your browser. Camera and mic permissions are tracked per tab.', [['Camera permission', '2 tabs'], ['Mic permission', '1 tab'], ['Active tab', 'meet.google.com', 1], ['Hardware access log', '12 events']], 'chrome'],
    shell: ['Shell', 'proc · net', 'Your watched bash session.', [['Shell', 'bash · pid 6980', 1], ['Hook', 'precmd · secrets masked'], ['Commands today', '86'], ['Last command', 'git status', 1]], 'terminal'],
    myapp: ['My app', 'media · proc · net', 'The app you are building — it reads the camera and plays audio.', [['Latency', '18 ms'], ['Pipeline', 'camera → blur → virtual cam', 1], ['Filters', 'blur on · replace off']], 'box'],
    video: ['Video call', 'media · net', 'The call in Chrome that receives your virtual camera.', [['App', 'meet.google.com in Chrome'], ['Participants', '4'], ['Resolution', '1280×720', 1], ['Virtual cam', '/dev/video10', 1]], 'video'],
    audio: ['Audio out', 'media · device', 'Where your app sends sound.', [['Device', 'USB Audio CODEC'], ['Routing', 'Monitor'], ['Gain', '72%', 1], ['Noise suppression', 'on']], 'speaker'],
    docker: ['Docker', 'proc · net', 'Containers on this machine.', [['Containers', '3 running'], ['Images', '14 · 6 older than 30 days'], ['Socket', '/var/run/docker.sock', 1]], 'container'],
    postgres: ['Postgres', 'proc · net', 'A local database.', [['Port', '5432 · localhost only', 1], ['Databases', '2'], ['Connections', '4']], 'database'],
    vpn: ['VPN', 'net · tunnel', 'Your WireGuard tunnel to vps-1.', [['Interface', 'wg0', 1], ['Peer', '10.8.0.1', 1], ['Status', 'up · 38 ms'], ['Transferred', '212 MB today']], 'shield'],
    usbcam: ['USB cam', 'media · device', 'An external USB camera.', [['Device', '/dev/video2', 1], ['Driver', 'uvcvideo', 1], ['Open handles', '0'], ['Last opened', 'never today']], 'webcam'],
    cron: ['Cron', 'sched · proc', 'Scheduled jobs and the programs they start.', [['Jobs', '4 in /etc/cron.d', 1], ['Next run', 'in 6 min'], ['Unsigned children', '1 · .sysupd'], ['Last run', '20:05']], 'clock'],
};
export const ADDABLE: any = ['docker', 'postgres', 'vpn', 'usbcam', 'cron'];
export const ADD_SPOTS: any = [[620, 300], [620, 30], [860, 90], [860, 220], [860, 350]];
export const STRIP: any = [['20:05:02', 'Network', '.sysupd', 'outbound 4444 → 185.220.101.4'], ['20:04:51', 'Mic', 'python3', 'mic held open 6 min'], ['20:03:12', 'Camera', 'My app', 'frame pipeline: blur filter active'], ['20:01:40', 'Command', 'bash', 'env | grep AWS — 3 values redacted']];
export const ALERTS: any = {
    sysupd: { t: 'error', sev: 'Act now', mitre: 'T1053.003 · Cron', meta: '20:05 · laptop · rule R-102', title: '.sysupd is sending to Moscow', q: 'Why is Moscow flagged?', done: 'Blocked .sysupd outbound — logged to audit', summary: 'An unsigned program started by cron is holding a raw connection to 185.220.101.4 on port 4444 — a common reverse-shell port. Its name imitates a system updater. Outbound traffic is held until you decide.', ev: [['Process', '.sysupd · pid 9987 · unsigned', 'tree'], ['Parent', 'cron (pid 501) · /etc/cron.d/updater', 'modules'], ['Destination', '185.220.101.4:4444 · Moscow, RU', 'globe'], ['Binary', '/tmp/.cache/.sysupd · 18.4% CPU', ''], ['Rule', 'R-102 · Unsigned child of cron', 'rules']], plan: { goal: 'Stop .sysupd and remove its cron entry', steps: [['Kill .sysupd', 'kill -9 9987'], ['Quarantine the binary', 'mv /tmp/.cache/.sysupd ~/.symbiot/quarantine/'], ['Remove the cron entry', 'sudo rm /etc/cron.d/updater']] } },
    sofia: { t: 'error', sev: 'Act now', mitre: 'T1571 · Non-standard port', meta: '20:00 · laptop · rule R-002', title: 'node is talking to a raw IP in Sofia', q: 'Why did the block step fail?', done: 'Blocked 91.207.4.18 — node still serving', summary: 'node server.js opened a connection to 91.207.4.18 on port 4242, an address never seen before on this machine. The block plan failed on step 2 because nft needs root.', ev: [['Process', 'node server.js · pid 7731', 'tree'], ['Destination', '91.207.4.18:4242 · Sofia, BG', 'globe'], ['Traffic', '48.2 MB in 6 min · raw socket', 'inspect'], ['Plan', 'Block 91.207.4.18 — failed on step 2', 'plans']], plan: { goal: 'Block 91.207.4.18 with elevated permission', steps: [['Add firewall rule (root)', 'sudo nft add rule inet filter output ip daddr 91.207.4.18 drop'], ['Verify node still serves', 'curl -s 127.0.0.1:3000/health']] } },
    mic: { t: 'warning', sev: 'Watch', mitre: 'T1123 · Audio capture', meta: '20:04 · laptop · rule R-104', title: 'python3 rec.py is holding the mic', q: "What's holding the mic?", done: 'Mic released by python3 rec.py', summary: 'A Python script has kept the microphone open for 6 minutes with no call app in the foreground.', ev: [['Process', 'python3 rec.py · pid 4412', 'tree'], ['Device', 'mic · hw:1 via pipewire', 'core'], ['Duration', '6 min · still open', 'river'], ['Started from', 'bash · ~/scripts/rec.py', 'terminal']], plan: { goal: 'Release the microphone', steps: [['Stop the script', 'kill 4412']] } },
    ashburn: { t: 'warning', sev: 'Watch', mitre: '', meta: '19:58 · laptop · isolation forest v3', title: 'python3 is calling an EC2 host in Ashburn', q: 'Is Ashburn safe?', done: 'Ashburn marked as known', summary: 'python3 made 2 HTTPS connections to an AWS EC2 host it has not used before. Most likely an API your script calls.', ev: [['Process', 'python3 · pid 4412', 'tree'], ['Destination', 'ec2-54-85-22-141 · Ashburn, US', 'globe'], ['TLS', 'TLS 1.3 · valid certificate', 'inspect']], plan: { goal: 'Mark Ashburn as a known endpoint', steps: [['Add a known-host rule', 'symbiot rules add --known ec2-54-85-22-141.compute-1.amazonaws.com']] } },
};
