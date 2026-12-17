import sys
sys.path.insert(0, '.')
from rules import rule
a, b, name = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
src = [l.split('\t')[0] for l in open('src.tsv', encoding='utf8').read().split('\n') if l][a-1:b]
man = [l for l in open(name+'.txt', encoding='utf8').read().split('\n') if l]
out = []; i = 0
for en in src:
    r = None if len(sys.argv) > 4 else rule(en)
    if r is None:
        r = man[i]; i += 1
    out.append(r)
assert i == len(man), (i, len(man))
open(name+'.out.tsv', 'w', encoding='utf8', newline='\n').write(''.join(f'{e}\t{t}\n' for e, t in zip(src, out)))
print(name, len(out), 'manual', i)
