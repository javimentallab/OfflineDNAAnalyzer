import sys
sys.path.insert(0,'.')
import rules
rows=[l.rstrip('\n').split('\t')[0] for l in open('../../../../crates/dna-health/data/conditions/es.tsv',encoding='utf8') if not l.startswith('#') and l.strip()]
print(len(rows),file=sys.stderr)
part=rows[2600:5200]
with open('keys.txt','w',encoding='utf8') as f:
    for i,k in enumerate(part,1): f.write(f'{i}|{k}\n')
