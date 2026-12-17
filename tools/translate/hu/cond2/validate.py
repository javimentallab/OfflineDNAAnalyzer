import re
root='<repo>'
src=[l.rstrip('\n').split('\t') for l in open(root+'/crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')][2600:5200]
raw=open(root+'/tools/translate/hu/conditions_part2.tsv','rb').read()
assert not raw.startswith(b'\xef\xbb\xbf') and b'\r' not in raw
out=[l.split('\t') for l in raw.decode('utf8').split('\n')[:-1]]
assert len(out)==2600
for (en,_),o in zip(src,out):
    assert len(o)==2 and o[0]==en and o[1].strip(),o
    if re.search(r'\b(the|with|of|and|related|disease|syndrome|deficiency|type|susceptibility|response|associated|autosomal)\b',o[1]): print('EN?',o)
print('ok')
