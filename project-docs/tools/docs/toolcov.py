"""Map every Agent tool to the App specs that call it -> tools/docs/toolcov.json (used by gen_docs.py and COVERAGE §5)."""
import os,re,json
HERE=os.path.dirname(os.path.abspath(__file__))  # tools/docs
ROOT=os.path.abspath(os.path.join(HERE,'..','..'))  # repo root
tools={}
for sec in sorted(os.listdir(f'{ROOT}/03-agent')):
    d=f'{ROOT}/03-agent/{sec}'
    if not os.path.isdir(d): continue
    for spec in sorted(os.listdir(d)):
        p=f'{d}/{spec}/product.md'
        if not os.path.exists(p): continue
        m=re.search(r'## Tools\n(.*?)\n## ',open(p).read(),re.S)
        if not m: continue
        for r in re.findall(r'^\| `([a-z_]+\.[a-z_]+)` \| ([^|]+)\|',m.group(1),re.M):
            tools[r[0]]={'effect':r[1].strip(),'spec':f'03-agent/{sec}/{spec}'}
refs={}  # tool -> set of app specs
wild=[]  # (namespace or prefix, where)
def add(t,where): refs.setdefault(t,set()).add(where)
for top in ['01-frontend','02-backend','99-integration']:
    for root,_,files in os.walk(f'{ROOT}/{top}'):
        for f in files:
            if not f.endswith('.md'): continue
            p=os.path.join(root,f); where=os.path.relpath(p,ROOT).rsplit('/',1)[0]
            for code in re.findall(r'`([^`\n]+)`',open(p).read()):
                for part in re.split(r'\s*\+\s*',code):
                    items=[x.strip() for x in part.split('/')]
                    ns=None
                    for it in items:
                        it=it.split(' ')[0].strip('()')
                        m=re.match(r'^([a-z_|]+)\.([a-z_*]+)$',it)
                        if m:
                            nss=m.group(1).split('|'); name=m.group(2); ns=nss[0]
                            for n in nss:
                                if '*' in name: wild.append((n,name.replace('*',''),where))
                                else: add(f'{n}.{name}',where)
                        elif ns and re.match(r'^[a-z_*]+$',it):
                            if '*' in it: wild.append((ns,it.replace('*',''),where))
                            else: add(f'{ns}.{it}',where)
for ns,prefix,where in wild:
    for t in tools:
        n,name=t.split('.')
        if n==ns and name.startswith(prefix): add(t,where)
cov={t:sorted(refs.get(t,[])) for t in tools}
json.dump({'tools':tools,'cov':cov},open(os.path.join(HERE,'toolcov.json'),'w'),indent=1)
missing=[t for t in tools if not cov[t]]
print(len(tools),'tools;',len(missing),'with no App reference')
for t in missing: print(' ',t,tools[t]['effect'],tools[t]['spec'])
