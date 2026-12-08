import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import ConfigPreview from './ConfigPreview';
const current = { values:{queue_capacity:1024}, origins:{queue_capacity:{kind:'default'}}, generation:'sha256:test' };
it('loads effective config and requests a generation-bound preview', async () => {
 const rpc=vi.fn().mockResolvedValueOnce({section:'capture',...current}).mockResolvedValueOnce({section:'capture',generation:current.generation,before:current.values,after:{queue_capacity:2048},writes:false,applies:false});
 render(<ConfigPreview config={{value:current,state:'ready',error:'',updated:1}} rpc={rpc}/>);
 fireEvent.change(screen.getByLabelText('Proposed configuration changes'),{target:{value:'{"queue_capacity":2048}'}});
 fireEvent.click(screen.getByRole('button',{name:'Preview only'}));
 await waitFor(()=>expect(screen.getByText('Preview only · not written or applied')).toBeTruthy());
 expect(rpc).toHaveBeenCalledWith('tools.call',{tool:'config.preview',args:{section:'capture',generation:'sha256:test',changes:{queue_capacity:2048}}});
});
