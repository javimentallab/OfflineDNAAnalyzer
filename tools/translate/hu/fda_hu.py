import os,re
here=os.path.dirname(os.path.abspath(__file__)); root=os.path.abspath(os.path.join(here,'..','..','..'))
M={}
for l in open(os.path.join(here,'fda_phrases.txt'),encoding='utf8'):
    l=l.rstrip('\n')
    if l: a,b=l.split('=',1); M[a]=b
SP={'Codeine':'Kodein','Carbamazepine':'Karbamazepin','Clozapine':'Klozapin','Clopidogrel':'Klopidogrel','Capecitabine':'Kapecitabin','Celecoxib':'Celekoxib','Succinylcholine':'Szukcinilkolin','Desflurane':'Deszfluran','Isoflurane':'Izofluran','Sevoflurane':'Szevofluran','Tacrolimus':'Takrolimusz','Flucytosine':'Flucitozin','Fosphenytoin':'Fozfenitoin','Phenytoin':'Fenitoin','Lamotrigine':'Lamotrigin','Omeprazole':'Omeprazol','Esomeprazole':'Ezomeprazol','Lansoprazole':'Lanzoprazol','Pantoprazole':'Pantoprazol','Rabeprazole':'Rabeprazol','Dexlansoprazole':'Dexlanzoprazol','Sulfasalazine':'Szulfaszalazin','Voriconazole':'Vorikonazol','Atorvastatin':'Atorvasztatin','Rosuvastatin':'Rozuvasztatin','Simvastatin':'Szimvasztatin','Amitriptyline':'Amitriptilin','Nortriptyline':'Nortriptilin','Tobramycin':'Tobramicin','Streptomycin':'Sztreptomicin','Neomycin':'Neomicin','Isoniazid':'Izoniazid','Carvedilol':'Karvedilol','Venlafaxine':'Venlafaxin','Risperidone':'Riszperidon','Aripiprazole Lauroxil':'Aripiprazol-lauroxil','Amifampridine Phosphate':'Amifampridin-foszfát'}
def drug(n):
    if n in SP: return SP[n]
    if re.search(r'-[a-z]{4}$',n): return n
    return re.sub(r'(ine|ide|ole|one)$',lambda m:{'ine':'in','ide':'id','ole':'ol','one':'on'}[m.group(1)],n)
src=[l.rstrip('\n').split('\t') for l in open(os.path.join(root,'crates/dna-health/data/fda/es.tsv'),encoding='utf8') if l.strip()]
out=[];miss=[]
for en,es in src:
    if en in M: out.append((en,M[en]))
    elif len(en)>40: miss.append(en); out.append((en,en))
    else: out.append((en,drug(en)))
print('missing',miss)
with open(os.path.join(root,'crates/dna-health/data/fda/hu.tsv'),'w',encoding='utf8',newline='\n') as f:
    for a,b in out: f.write(a+'\t'+b+'\n')
print(len(out))
