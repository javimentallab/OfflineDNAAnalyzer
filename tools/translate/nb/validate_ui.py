import json,re
R='../../../'
en=json.load(open(R+'ui/src/i18n/locales/en.json',encoding='utf-8'))
nb=json.load(open(R+'ui/src/i18n/locales/nb.json',encoding='utf-8'))
def flat(o,p=''):
    for k,v in o.items():
        if isinstance(v,dict): yield from flat(v,p+k+'.')
        else: yield p+k,v
E=dict(flat(en)); N=dict(flat(nb))
print(len(E),len(N),set(E)==set(N), list(E)==list(N))
tok=lambda s:sorted(re.findall(r'\{\{[^}]+\}\}|</?\d+/?>',s))
bad=0
for k in E:
    if tok(E[k])!=tok(N[k]): bad+=1; print('TOK',k,tok(E[k]),tok(N[k]))
    if not N[k].strip(): print('EMPTY',k)
    if E[k].count('\n')!=N[k].count('\n'): print('NL',k)
same=[k for k in E if E[k]==N[k] and re.search(r'[a-z]{4,}',E[k]) ]
print('bad',bad,'same-as-English with words:',len(same))
for k in same[:60]: print(' ',k,'|',E[k][:70])
