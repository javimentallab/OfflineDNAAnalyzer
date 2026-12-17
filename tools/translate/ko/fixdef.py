p = r'<repo>\crates\dna-health\data\defences\ko.tsv'
lines = open(p, encoding='utf-8').read().split('\n')
out = []
for l in lines:
    if not l: continue
    if l.startswith('#'): out.append(l); continue
    c = l.split('\t')
    print(c[0], len(c))
    c += [''] * (10 - len(c))
    out.append('\t'.join(c))
open(p, 'w', encoding='utf-8', newline='').write('\n'.join(out) + '\n')
