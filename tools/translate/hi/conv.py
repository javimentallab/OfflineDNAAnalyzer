import sys, json, os
here = os.path.dirname(os.path.abspath(__file__))
src = sys.argv[1]; dst = os.path.join(here, sys.argv[2])
out = []
for line in open(src, encoding='utf-8'):
    line = line.rstrip('\n').rstrip('\r')
    if not line.strip(): continue
    k, v = line.split('\t', 1)
    v = v.replace('\n', '\n')
    out.append(k + '\t' + json.dumps(v, ensure_ascii=False))
open(dst, 'a', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
print(len(out))
