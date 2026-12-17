import re,sys
n=sys.argv[1]
a=open(f'ui_in_{n}.txt',encoding='utf8').read().split('\n')[:-1]
b=open(f'ui_out_{n}.txt',encoding='utf8').read().split('\n')
if b and b[-1]=='': b=b[:-1]
print(len(a),len(b))
ph=lambda s:sorted(re.findall(r'\{\{[^}]*\}\}|</?\d+/?>|\n',s))
if len(a)==len(b):
    for i,(x,y) in enumerate(zip(a,b)):
        k,t=(x.split('\t',1)+[''])[:2] if '\t' in x else ('',x)
        if ph(t)!=ph(y): print('MISMATCH',i+1,k,ph(t),ph(y))
        if '\t' in y or (not y.strip() and x.strip()): print('BAD',i+1)
