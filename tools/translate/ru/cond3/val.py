import re
es=[l.rstrip('\n').split('\t')[0] for l in open('../../../crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if not l.startswith('#') and l.strip()][5200:]
raw=open('conditions_part3.tsv','rb').read()
assert not raw.startswith(b'\xef\xbb\xbf') and b'\r' not in raw
rows=[l.split('\t') for l in raw.decode('utf-8').split('\n') if l]
print(len(rows),len(es))
assert all(len(r)==2 and r[1].strip() for r in rows)
assert [r[0] for r in rows]==es
words=re.compile(r"\b(with|without|and|of|disease|syndrome|disorder|deficiency|type|susceptibility|the|or)\b")
for k,v in rows:
    if words.search(v): print('ENG?',k,'|',v)
