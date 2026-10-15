import fs from 'node:fs/promises';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
const root=path.resolve(import.meta.dirname,'../..'),dest=path.join(root,'app/.reference');
const commit='bf6d5e5';
const paths=execFileSync('git',['ls-tree','-r','--name-only',commit,'app/src/design'],{cwd:root,encoding:'utf8'}).trim().split('\n');
await fs.mkdir(dest,{recursive:true});
for(const file of paths){const to=path.join(dest,'src',file.slice('app/src/design/'.length));await fs.mkdir(path.dirname(to),{recursive:true});await fs.writeFile(to,execFileSync('git',['show',commit+':'+file],{cwd:root}));}
await fs.writeFile(path.join(dest,'src/main.tsx'),"import React from 'react';import{createRoot}from'react-dom/client';import App from './App';import './styles/design-system/styles.css';import './styles/app.css';import './styles/accessibility.css';import './styles/sidebar.css';createRoot(document.getElementById('root')!).render(<App/>);");
await fs.writeFile(path.join(dest,'index.html'),'<html><body><div id="root"></div><script type="module" src="/src/main.tsx"></script></body></html>');
await fs.writeFile(path.join(dest,'vite.config.mjs'),"import {defineConfig} from 'vite';import react from '@vitejs/plugin-react';export default defineConfig({plugins:[react()],publicDir:'../public',server:{host:'127.0.0.1',port:5185,strictPort:true}});");
