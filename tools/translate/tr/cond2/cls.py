import sys,re
sys.path.insert(0,'.')
from rules2 import rule
S=[l.split('\t')[0] for l in open('src.tsv',encoding='utf8').read().split('\n') if l]
rem=[s for s in S if not rule(s)]
print(len(S),len(rem))
open('rem.txt','w',encoding='utf8',newline='\n').write('\n'.join(rem)+'\n')
