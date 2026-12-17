import re, sys
src = [l.split('\t') for l in open('src.tsv', encoding='utf8').read().split('\n') if l]
out = []
for n in ['b01','b02','b03','b04','b05','b06','b07','b08','b09']:
    out += [l.split('\t') for l in open(n + '.out.tsv', encoding='utf8').read().split('\n') if l]
assert len(src) == len(out) == 2600, (len(src), len(out))
bad = 0
for i, (s, o) in enumerate(zip(src, out), 1):
    if s[0] != o[0]: print('KEY', i, s[0], o[0]); bad += 1
    if len(o) != 2 or not o[1].strip() or o[1] != o[1].strip(): print('VAL', i, o); bad += 1
    if re.search(r'[Ѐ-ӿ؀-ۿ一-鿿]', o[1]): print('SCRIPT', i, o[1]); bad += 1
    if re.search(r'\b(the|of|with|and|related|deficiency|syndrome|disease|disorder|type)\b', o[1]): print('ENG', i, o[1])
open('../conditions_part1.tsv', 'w', encoding='utf8', newline='\n').write(''.join(f'{k}\t{v}\n' for k, v in out))
print('rows', len(out), 'bad', bad)
