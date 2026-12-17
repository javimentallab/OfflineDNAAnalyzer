b=r'<repo>'
tr={}
for l in open(b+r'\tools\translate\vi\fda_tr.tsv',encoding='utf8'):
    l=l.rstrip('\n')
    if l:
        k,v=l.split('\t'); tr[k]=v
names={'Amifampridine Phosphate':'Amifampridine phosphat','Aripiprazole Lauroxil':'Aripiprazole lauroxil',
 'Bupropion and Dextromethorphan':'Bupropion và Dextromethorphan','Ethanol (Dehydrated Alcohol)':'Ethanol (cồn tuyệt đối)',
 'Sulfamethoxazole and Trimethoprim':'Sulfamethoxazole và Trimethoprim','Trospium and Xanomeline':'Trospium và Xanomeline'}
out=[];miss=[]
for l in open(b+r'\crates\dna-health\data\fda\es.tsv',encoding='utf8'):
    k=l.rstrip('\n').split('\t')[0]
    if k in tr: out.append(k+'\t'+tr[k])
    elif k in names: out.append(k+'\t'+names[k])
    elif k[:1]=='*' or ' ' in k and not k[0].isupper() or any(c in k for c in '.%'): miss.append(k); out.append(k+'\t'+k)
    else: out.append(k+'\t'+k)
print('miss',miss)
open(b+r'\crates\dna-health\data\fda\vi.tsv','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
