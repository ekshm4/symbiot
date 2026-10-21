import {afterEach,expect,it,vi} from 'vitest';
import {cleanup,fireEvent,render,screen} from '@testing-library/react';
import {CommandOutput,FormattedAnswer} from './TerminalView';
afterEach(cleanup);
it('formats JSON output without interpreting terminal escape sequences',()=>{const {container}=render(<CommandOutput state="completed" output={'\u001b[32m{"ok":true,"items":[1,2]}\u001b[0m'}/>);expect(container.querySelector('[data-format="json"]')).toBeTruthy();expect(container.textContent).toContain('"ok": true');});
it('formats AI prose and code safely and only offers review for shell code',()=>{const review=vi.fn(),fence=String.fromCharCode(96).repeat(3);const {container}=render(<FormattedAnswer review={review} text={'# Answer\n\nUse **this**.\n\n- One item\n\n'+fence+'bash\npwd\n'+fence+'\n\n<img src=x onerror=alert(1)>'}/>);expect(screen.getByRole('heading',{name:'Answer'})).toBeTruthy();expect(container.querySelector('strong')?.textContent).toBe('this');expect(container.querySelector('img')).toBeNull();expect(review).not.toHaveBeenCalled();fireEvent.click(screen.getByRole('button',{name:'Review command'}));expect(review).toHaveBeenCalledWith('pwd');});
