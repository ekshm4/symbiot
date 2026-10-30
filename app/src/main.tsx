import { createRoot } from 'react-dom/client';
import App from './design/App';
import { defaultRuntime } from './design/runtime';
import './design/styles/design-system/styles.css';
import './design/styles/app.css';
import './design/styles/accessibility.css';
import './design/styles/sidebar.css';
async function start() {
 const runtime = await defaultRuntime();
 createRoot(document.getElementById('root')!).render(<App runtime={runtime} />);
 runtime.start();
 window.addEventListener('beforeunload', () => runtime.stop(), { once: true });
}
void start();
