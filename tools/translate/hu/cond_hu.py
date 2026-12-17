import re,os,collections,sys
here=os.path.dirname(os.path.abspath(__file__)); root=os.path.abspath(os.path.join(here,'..','..','..'))
L=[l.rstrip('\n').split('\t') for l in open(root+'/crates/dna-health/data/conditions/es.tsv',encoding='utf8')]
T={'disorders':'rendellenességek','disorder':'rendellenesség','neurodevelopmental disorder':'neurofejlődési rendellenesség','neurodevelopmental disorders':'neurofejlődési rendellenességek','condition':'állapot','retinopathy':'retinopátia','ciliopathy':'ciliopátia','bafopathy':'BAFopátia','cancer predisposition':'daganathajlam','syndrome':'szindróma','type 1 interferonopathy':'1-es típusú interferonopátia','neurodevelopmental condition':'neurofejlődési állapot','dominant retinopathy':'domináns retinopátia','cardiomyopathy':'kardiomiopátia','recessive retinopathy':'recesszív retinopátia','myopathy':'miopátia','complex neurodevelopmental disorder':'összetett neurofejlődési rendellenesség','skeletal dysplasia':'csontdiszplázia','syndromic intellectual disability':'szindrómás értelmi fogyatékosság','neurodevelopmental delay':'neurofejlődési késés','dilated cardiomyopathy':'tágult kardiomiopátia','mitochondrial disorder':'mitokondriális rendellenesség','developmental disorder':'fejlődési rendellenesség','mitochondrial disease':'mitokondriális betegség','muscular dystrophy':'izomdisztrófia','neurodevelopmental syndrome':'neurofejlődési szindróma','core myopathy':'core-miopátia','x-linked intellectual disability':'X-kromoszómához kötött értelmi fogyatékosság','neurodevelopmental disorder with multiple anomalies':'neurofejlődési rendellenesség többszörös fejlődési rendellenességgel','exudative vitreoretinopathy':'exudatív vitreoretinopátia','channelopathy':'csatornopátia','congenital myopathy':'veleszületett miopátia','congenital disorder of glycosylation':'veleszületett glikoziláció-rendellenesség','leukoencephalopathy':'leukoencephalopátia','channelopathies':'csatornopátiák','cardiac and skeletal myopathy':'szív- és vázizom-miopátia','mitochondrial disorders':'mitokondriális rendellenességek','diffuse gastric and lobular breast cancer syndrome':'diffúz gyomor- és lobuláris emlőrák szindróma','ehlers-danlos syndrome':'Ehlers–Danlos-szindróma','disease':'betegség','diseases':'betegségek','dystrophy':'disztrófia','encephalopathy':'enkefalopátia','epileptic encephalopathy':'epilepsziás enkefalopátia','neuropathy':'neuropátia','hearing loss':'halláscsökkenés','intellectual disability':'értelmi fogyatékosság','epilepsy':'epilepszia','ataxia':'ataxia','dysplasia':'diszplázia','immunodeficiency':'immunhiány','cardiac disorder':'szívrendellenesség','neurodegenerative disorder':'neurodegeneratív rendellenesség','neurodegenerative disease':'neurodegeneratív betegség','autism spectrum disorder':'autizmus spektrumzavar','skeletal disorder':'csontrendszeri rendellenesség','ocular disorder':'szemészeti rendellenesség','kidney disease':'vesebetegség','nephropathy':'nefropátia','skin disorder':'bőrrendellenesség','cardiac arrhythmia':'szívritmuszavar','hypogonadotropic hypogonadism':'hipogonadotróp hipogonadizmus','congenital heart disease':'veleszületett szívbetegség','metabolic disorder':'anyagcsere-rendellenesség','peroxisomal disorder':'peroxiszómális rendellenesség','lysosomal storage disorder':'lizoszómális tárolási betegség','autoinflammatory disorder':'autoinflammatórikus rendellenesség','immune dysregulation':'immundiszreguláció','craniosynostosis':'koponyavarratelzáródás','cutis laxa':'cutis laxa','spastic paraplegia':'spasztikus paraplégia','ichthyosis':'ichthyosis','anemia':'vérszegénység','neutropenia':'neutropénia','thrombocytopenia':'thrombocytopénia','cardiomyopathies':'kardiomiopátiák','hereditary cancer':'örökletes daganat','cancer syndrome':'daganatszindróma','pigmentary retinopathy':'pigmentes retinopátia','retinal dystrophy':'retinadisztrófia','macular dystrophy':'makuladisztrófia','cone-rod dystrophy':'csap-pálcika disztrófia','optic neuropathy':'látóideg-neuropátia','neuromuscular disorder':'neuromuszkuláris rendellenesség','movement disorder':'mozgászavar','leukodystrophy':'leukodisztrófia','epilepsy syndrome':'epilepsziás szindróma'}
out=[];n=0
for en,es in L:
    t=None
    m=re.match(r'^([A-Za-z0-9\-/\.]+)-related (.+)$',en)
    if m:
        g,tail=m.group(1),m.group(2); k=tail.lower() if not tail.startswith('X-linked') else 'x-linked'+tail[8:].lower()
        if k in T: t=f'{g}-asszociált {T[k]}'
    if t is None:
        m=re.match(r'^([A-Z][\w\'’-]+(?: [A-Z][\w\'’-]+)?) syndrome$',en)
        if m: t=f'{m.group(1)}-szindróma'
    if t is None:
        m=re.match(r'^([A-Z][\w\'’-]+) disease$',en)
        if m: t=f'{m.group(1)}-betegség'
    if t is None:
        m=re.match(r'^([A-Z0-9][\w\'’-]+) deficiency$',en)
        if m: t=f'{m.group(1)}-hiány'
    if t is None:
        m=re.match(r'^([A-Z][\w\'’-]+) dysplasia$',en)
        if m: t=f'{m.group(1)}-diszplázia'
    if t: n+=1; out.append((en,t))
print(n,len(L))
if '--stats' in sys.argv:
    done={a for a,_ in out}
    c=collections.Counter(w for en,_ in L if en not in done for w in re.findall(r'[A-Za-z]+',en.lower())); print(c.most_common(80))
    c2=collections.Counter(re.sub(r'^[A-Za-z0-9\-/\.]+-related ','G-related ',en) for en,_ in L if en not in done and '-related ' in en); print(c2.most_common(40))
if '--write' in sys.argv:
    with open(root+'/crates/dna-health/data/conditions/hu.tsv','w',encoding='utf8',newline='\n') as f:
        for en,t in sorted(out,key=lambda r:r[0].lower()): f.write(f'{en}\t{t}\n')
    print('written',len(out))
