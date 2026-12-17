import json,sys
flat=json.load(open('ui/flat.json',encoding='utf-8'));ch=json.load(open('ui/chunks.json'))
n=int(sys.argv[1]);last=''
NL=chr(10);ESC=chr(92)+'n'
for i in ch[n]:
    k,v=flat[i];p,_,l=k.rpartition('.')
    if p!=last:
        print('##',p);last=p
    print(str(i)+'|'+l+'|'+v.replace(NL,ESC))
