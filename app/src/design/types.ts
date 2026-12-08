export type Theme = 'light' | 'dark';
export type ExperienceMode = 'Simple' | 'Pro';
export type DemoState = 'live' | 'loading' | 'paused' | 'offline' | 'empty';
export type Screen = 'home' | 'globe' | 'tree' | 'core' | 'river' | 'events' | 'plans' | 'rules' | 'audit' | 'inspect' | 'privacy' | 'modules' | 'review' | 'training' | 'terminal' | 'coding' | 'machines' | 'diff' | 'canvas' | 'alert' | 'settings';

export interface AppProps {
  runtime: import('./runtime').AppRuntime;
  theme?: Theme;
  mode?: ExperienceMode;
  demoState?: DemoState;
}

export interface Viewport { x: number; y: number; k: number }
export interface CanvasNode { id: string; x: number; y: number }

/** Core state is typed. Screen-specific prototype models remain open during migration. */
export interface AppState {
  snapshot: import('./runtime').Snapshot;
  screen: Screen;
  theme: Theme;
  mode: ExperienceMode;
  demo: DemoState;
  dir: number;
  side: boolean;
  now: number;
  view: Record<'tree' | 'core' | 'canvas', Viewport>;
  cvNodes: CanvasNode[];
  settings: import('./settings/config').Settings;
  aiBusy: boolean;
  [key: string]: any;
}
