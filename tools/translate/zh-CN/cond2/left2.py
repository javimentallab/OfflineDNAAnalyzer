import sys
sys.path.insert(0,'.')
import rules2,glob
done=set()
for f in glob.glob('b*.txt'):
    for l in open(f,encoding='utf8'):
        if '|' in l: done.add(int(l.split('|',1)[0]))
for l in open('keys.txt',encoding='utf8'):
    i,k=l.rstrip('\n').split('|',1)
    if int(i) in done or rules2.tr(k): continue
    print(l,end='')
