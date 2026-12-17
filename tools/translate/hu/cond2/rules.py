import re,sys
G=r'([A-Za-z0-9][A-Za-z0-9\-/\.]*)'
TAIL={'disorders':'rendellenességek','disorder':'rendellenesség','condition':'állapot','conditions':'állapotok','disease':'betegség','diseases':'betegségek',
'syndrome':'szindróma','cancer predisposition':'daganathajlam','neurodevelopmental disorder':'neurofejlődési rendellenesség','neurodevelopmental disorders':'neurofejlődési rendellenességek','neurodevelopmental condition':'neurofejlődési állapot','cancer types':'daganattípusok','cancer predisposition syndrome':'daganathajlam-szindróma','neurodevelopmental syndrome':'neurofejlődési szindróma','retinopathy':'retinopátia','cardiomyopathy':'kardiomiopátia','myopathy':'miopátia','epilepsy':'epilepszia','intellectual disability':'értelmi fogyatékosság','hearing loss':'halláscsökkenés','neuropathy':'neuropátia','encephalopathy':'enkefalopátia','channelopathy':'csatornopátia','muscular dystrophy':'izomdisztrófia','mitochondrial disorder':'mitokondriális rendellenesség','mitochondrial disorders':'mitokondriális rendellenességek','spectrum':'spektrum','phenotype':'fenotípus','syndromes':'szindrómák'}
def tail(t):
    return TAIL.get(t.lower())
def tr(en):
    en=en.strip().rstrip('.').replace('Autosomal. ','Autosomal ')
    m=re.match(r'^(?:[Aa]utosomal dominant|[Aa]utosomal recessive|[Aa]utosomal semidominant|[Aa]utosomal dominant and autosomal recessive|[Xx]-linked(?: dominant| recessive)?) '+G+r'-(?:related|associated) (.+)$',en)
    if m:
        pre=en[:en.index(m.group(1))].strip().lower()
        P={'autosomal dominant':'Autoszomális domináns','autosomal recessive':'Autoszomális recesszív','autosomal semidominant':'Autoszomális félig domináns','autosomal dominant and autosomal recessive':'Autoszomális domináns és autoszomális recesszív','x-linked':'X-kromoszómához kötött','x-linked dominant':'X-kromoszómához kötött domináns','x-linked recessive':'X-kromoszómához kötött recesszív'}
        t=tail(m.group(2))
        if pre in P and t: return f'{P[pre]} {m.group(1)}-asszociált {t}'
    m=re.match(r'^'+G+r'-(?:related|associated) (.+)$',en,re.I)
    if m:
        t=tail(m.group(2))
        if t and not m.group(1).lower() in('x','y','autosomal'): return f'{m.group(1)}-asszociált {t}'
    m=re.match(r'^'+G+r' (?:gene )?(?:related|associated) (.+)$',en,re.I)
    if m:
        t=tail(m.group(2))
        if t: return f'{m.group(1)}-asszociált {t}'
    m=re.match(r'^'+G+r' (?:& |and )'+G+r'-related (.+)$',en)
    if m:
        t=tail(m.group(3))
        if t: return f'{m.group(1)}- és {m.group(2)}-asszociált {t}'
    return None
if __name__=='__main__':
    import glob
    for f in sorted(glob.glob('in_*.txt')):
        out=[]
        for l in open(f,encoding='utf8').read().split('\n'):
            if not l: continue
            a=l.split('\t')
            r=tr(a[1])
            out.append((a[0],a[1],r))
        open(f.replace('in_','rule_'),'w',encoding='utf8',newline='\n').write(''.join(f'{n}\t{r}\n' for n,e,r in out if r))
        print(f,sum(1 for n,e,r in out if r))
