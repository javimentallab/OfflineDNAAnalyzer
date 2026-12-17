import json
es=json.load(open('../../../ui/src/i18n/populations/es.json',encoding='utf8'))
tr={}
for line in open('pop_out.txt',encoding='utf8').read().split('\n'):
    if line.strip():
        k,v=line.split('|',1); tr[k]=v
tr['Enets']='埃内茨人'; tr['Malawi_Yao']='尧人'
miss=[k for k in es if k not in tr]; extra=[k for k in tr if k not in es]
print('missing',miss,'extra',extra,len(tr))
out={k:tr[k] for k in es}
s=json.dumps(out,ensure_ascii=False,indent=2)+'\n'
# es.json uses 2-space indent, LF
open('../../../ui/src/i18n/populations/zh-CN.json','w',encoding='utf8',newline='').write(s)
print(len(out))
