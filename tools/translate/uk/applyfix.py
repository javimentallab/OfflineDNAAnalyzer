import glob
fx=[l.rstrip('\n').split('\t') for l in open('fixes.txt',encoding='utf-8') if l.strip()]
for f in glob.glob('out/*.txt'):
    s=open(f,encoding='utf-8').read(); o=s
    for a,b in fx: s=s.replace(a,b)
    if s!=o: open(f,'w',encoding='utf-8',newline='\n').write(s); print('fixed',f)
