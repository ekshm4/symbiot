import {expect,it,vi} from 'vitest';
import {render,screen} from '@testing-library/react';
import MachinesPanel from './MachinesPanel';
import {initialSnapshot} from './runtime';

const target={kind:'ssh' as const,host:'office',user:'owner',port:22};
const listenProps={onListen:vi.fn(),listenState:()=>({enabled:true,connection:'connected' as const,gap:false,error:''})};

it('guides owner verification after a changed SSH host key without accepting it',()=>{
 const snapshot=initialSnapshot();
 snapshot.connection='offline';
 snapshot.error='SSH: WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED! Host key verification failed.';
 const onConnect=vi.fn().mockResolvedValue(undefined);
 render(<MachinesPanel machines={[]} target={target} snapshot={snapshot} onSave={vi.fn()} onConnect={onConnect} {...listenProps}/>);
 expect(screen.getByRole('alert')).toHaveTextContent("Verify this computer's SSH identity");
 expect(screen.getByRole('alert')).toHaveTextContent('Confirm the computer\'s current host fingerprint through a trusted route');
 expect(screen.getByRole('alert')).toHaveTextContent('Symbiot will never accept a changed key for you.');
 expect(onConnect).not.toHaveBeenCalled();
});

it('does not label a normal SSH login refusal as a changed host key',()=>{
 const snapshot=initialSnapshot();
 snapshot.connection='offline';
 snapshot.error='SSH: Permission denied (publickey).';
 render(<MachinesPanel machines={[]} target={target} snapshot={snapshot} onSave={vi.fn()} onConnect={vi.fn()} {...listenProps}/>);
 expect(screen.queryByText("Verify this computer's SSH identity")).toBeNull();
});
