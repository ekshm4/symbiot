import { createRoot } from 'react-dom/client';
import App from './design/App';
import { AppRuntime, connectFactory } from './design/runtime';
import { Fleet } from './design/fleet';
import './design/styles/design-system/styles.css';
import './design/styles/app.css';
import './design/styles/accessibility.css';
import './design/styles/sidebar.css';

async function start() {
 const { isTauri } = await import('@tauri-apps/api/core');
 const native = isTauri();
 // One Agent per machine. The fleet is the App's own list — no Agent is told
 // about any other (D-005: many Agents, no manager).
 const fleet = await Fleet.open(m => new AppRuntime(connectFactory(native, m), native), native);
 const root = createRoot(document.getElementById('root')!);
 const render = () => root.render(<App runtime={fleet.active()} fleet={fleet} />);
 fleet.onChange(render);
 render();
 window.addEventListener('beforeunload', () => fleet.stop(), { once: true });
}
void start();
