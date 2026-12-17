import re
root='<repo>'
src=[l.rstrip('\n').split('\t') for l in open(root+'/crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')][:2600]
out=[l.rstrip('\n').split('\t') for l in open(root+'/tools/translate/hu/conditions_part1.tsv',encoding='utf8')]
assert len(out)==2600
bad=0
for (en,_),o in zip(src,out):
    assert len(o)==2 and o[0]==en and o[1].strip(),o
    if re.search(r'\b(the|with|of|and|related|disease|syndrome|deficiency|type|susceptibility|response)\b',o[1]): print('EN?',o); bad+=1
    if '%' in o[1]: print('PCT',o)
print('ok',bad)
