import re,sys
def rule(k):
    s=k.rstrip('.')
    pre=""
    m=re.match(r'(?i)autosomal (dominant|recessive|semidominant) (.+)$',s)
    if m:
        adj={'dominant':'Autosomalne dominujące','recessive':'Autosomalne recesywne','semidominant':'Autosomalne półdominujące'}[m.group(1).lower()]
        inner=rule(m.group(2))
        if inner and inner.startswith('Zaburzenia '): return adj+' '+inner[0].lower()+inner[1:]
        return None
    g=r'([A-Za-z0-9\-\.\*/]+)'
    m=re.match(r'(?i)^'+g+r'(?: & '+g+r')*-related (disorders?|condition|disease|syndrome|phenotype)$',s)
    if m:
        genes=re.match(r'(?i)^(.+?)-related ',s).group(1).split(' & ')
        gs=' i '.join(genes) if len(genes)<3 else ', '.join(genes[:-1])+' i '+genes[-1]
        w=m.group(m.lastindex).lower()
        return {'disorders':'Zaburzenia związane z ','disorder':'Zaburzenie związane z ','condition':'Stan związany z ','disease':'Choroba związana z ','syndrome':'Zespół związany z ','phenotype':'Fenotyp związany z '}[w]+gs
    m=re.match(r'^(.+?)-associated (disorders?|condition)$',s)
    if m and ' ' not in m.group(1).replace(' & ',''):
        gs=m.group(1).replace(' & ',' i ')
        return {'disorders':'Zaburzenia związane z ','disorder':'Zaburzenie związane z ','condition':'Stan związany z '}[m.group(2).lower()]+gs
    return None
def build(n):
    ins=[l.rstrip('\n').split('\t') for l in open('in_%d.txt'%n,encoding='utf-8')]
    man={}
    try:
        for l in open('man_%d.txt'%n,encoding='utf-8'):
            l=l.rstrip('\n')
            if l: i,t=l.split('|',1); man[int(i)]=t
    except FileNotFoundError: pass
    out=[];miss=[]
    for i,k in ins:
        t=man.get(int(i)) or rule(k)
        if t is None: miss.append((i,k)); continue
        out.append(f"{i}|{t}")
    for i,k in miss: print("MISSING",i,k)
    open('out_%d.txt'%n,'w',encoding='utf-8',newline='\n').write("\n".join(out)+"\n")
if __name__=="__main__": build(int(sys.argv[1]))
