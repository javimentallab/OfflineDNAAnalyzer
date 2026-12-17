"""Print untranslated UI entries as: key TAB json-string. Usage: todo.py prefix[,prefix...] [max_chars]  ('*' = all)"""
import glob, json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
os.chdir(os.path.join(here, '..', '..', '..'))
sys.path.insert(0, here)
import flat
done = set()
for f in glob.glob(os.path.join(here, 'ui_*.tsv')):
    for line in open(f, encoding='utf-8'):
        if line.strip(): done.add(line.split('\t', 1)[0])
pre = sys.argv[1].split(',')
mx = int(sys.argv[2]) if len(sys.argv) > 2 else 10**9
n = 0
for k, v in flat.L:
    key = k.replace('\x1f', '.')
    if key in done: continue
    if pre != ['*'] and not any(key == p or key.startswith(p + '.') for p in pre): continue
    s = json.dumps(v, ensure_ascii=False)
    n += len(s)
    if n > mx: break
    print(key, s, sep='\t')
