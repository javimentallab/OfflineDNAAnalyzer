import re
root='<repo>/'
es=[l.rstrip('\n').split('\t') for l in open(root+'crates/dna-health/data/fda/es.tsv',encoding='utf-8') if l.strip()]
tr={}
for l in open(root+'tools/translate/tr/fda_tr.txt',encoding='utf-8'):
    n,t=l.rstrip('\n').split('\t'); tr[int(n)]=t
assert sorted(tr)==list(range(1,len(es)+1)),(len(tr),len(es))
def nums(s): return sorted(re.findall(r'\d+(?:[.,]\d+)?',s.replace('%','')))
bad=0
with open(root+'crates/dna-health/data/fda/tr.tsv','w',encoding='utf-8',newline='\n') as fh:
    for i,(en,e) in enumerate(es,1):
        t=tr[i]
        if nums(en)!=nums(t.replace(',','.')) and nums(en)!=nums(t):
            if nums(en.replace('.',','))!=nums(t): print('NUM?',i,en[:60],'|',t[:60]); bad+=1
        fh.write(f'{en}\t{t}\n')
print(len(es),'rows',bad,'warn')
