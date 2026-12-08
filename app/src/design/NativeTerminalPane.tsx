import {useLayoutEffect,useRef} from 'react';
import type {TerminalController} from './terminalController';
import '@xterm/xterm/css/xterm.css';
export default function NativeTerminalPane({controller,active,theme,connected}:{controller:TerminalController;active:boolean;theme:string;connected:boolean}){
 const host=useRef<HTMLDivElement>(null);
 useLayoutEffect(()=>{if(host.current)void controller.attach(host.current,connected);return()=>controller.detach()},[controller,connected]);
 useLayoutEffect(()=>{controller.layout()},[controller,active,theme]);
 return <div ref={host} className="native-pty" data-active={active} aria-label="Interactive terminal" onKeyDown={e=>e.stopPropagation()}/>;
}
