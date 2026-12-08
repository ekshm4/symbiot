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

export const SCREENS: any = { home: 'Home', globe: 'Globe', tree: 'Services tree', core: 'Core', river: 'River', events: 'Event stream', plans: 'Plans', rules: 'Rules', audit: 'Audit log', inspect: 'Deep inspection', privacy: 'Privacy policies', modules: 'Modules', review: 'Review & label', training: 'Training', terminal: 'Terminal', coding: 'Coding Agent', machines: 'Machines', diff: 'Diff & checkpoints', canvas: 'Canvas', settings: 'Settings' };

export const NAV: any = [
    { h: 'Overview' }, { id: 'home', icon: 'house' }, { id: 'machines', icon: 'laptop' },
    { h: 'See' }, { id: 'globe', icon: 'globe' }, { id: 'tree', icon: 'list-tree' }, { id: 'core', icon: 'cpu' }, { id: 'river', icon: 'waves' }, { id: 'events', icon: 'activity' },
    { h: 'Act' }, { id: 'plans', icon: 'list-checks' }, { id: 'rules', icon: 'shield-check' }, { id: 'audit', icon: 'scroll-text' },
    { h: 'Traffic' }, { id: 'inspect', icon: 'radar' }, { id: 'privacy', icon: 'lock' },
    { h: 'Protect' }, { id: 'modules', icon: 'blocks' },
    { h: 'Learn' }, { id: 'review', icon: 'tags' }, { id: 'training', icon: 'graduation-cap' },
    { h: 'Build' }, { id: 'terminal', icon: 'square-terminal' }, { id: 'coding', icon: 'bot' }, { id: 'diff', icon: 'git-compare' }, { id: 'canvas', icon: 'workflow' },
];

export const EV_TYPE_ICON: any = { Network: 'globe', Command: 'terminal', 'Agent run': 'bot', Mic: 'mic', Camera: 'camera', 'Self-audit': 'shield-check' };

export const EV_TABS: any = [['all', 'All', null], ['net', 'Network', ['Network']], ['cmd', 'Commands', ['Command']], ['mc', 'Mic & camera', ['Mic', 'Camera']], ['agent', 'Agent runs', ['Agent run']], ['audit', 'Self-audit', ['Self-audit']]];

export const AUD_TABS: any = [['all', 'All', null], ['conf', 'Confirmations', ['Confirmation']], ['ai', 'AI & remote calls', ['AI call', 'Remote call']], ['blk', 'Blocked & denied', ['Blocked', 'Denied']]];

export const TREE_DEF: any = (n: any) => ({ x: 20 + n.col * 150, y: 18 + n.row * 40 });
