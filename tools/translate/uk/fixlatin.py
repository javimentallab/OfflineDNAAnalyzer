import glob,re
# Latin look-alikes inside Cyrillic words -> Cyrillic
m={'a':'а','e':'е','o':'о','p':'р','c':'с','x':'х','y':'у','i':'і','A':'А','B':'В','C':'С','E':'Е','H':'Н','I':'І','K':'К','M':'М','O':'О','P':'Р','T':'Т','X':'Х'}
cyr='[Ѐ-ӿ]'
for f in glob.glob('out/*.txt'):
    s=open(f,encoding='utf-8').read(); o=s
    def fix(w):
        w=w.group(0)
        if re.search(cyr,w) and re.search('[A-Za-z]',w):
            return ''.join(m.get(ch,ch) if re.match('[A-Za-z]',ch) else ch for ch in w)
        return w
    s=re.sub(r"[A-Za-zЀ-ӿ]+",fix,s)
    if s!=o: open(f,'w',encoding='utf-8',newline='\n').write(s); print('latin fixed',f)
