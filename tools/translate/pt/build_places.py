import json, re
HERE = '../../../'
es = json.load(open(HERE + 'ui/src/i18n/places/es.json', encoding='utf-8'))
M = json.load(open('seg_manual.json', encoding='utf-8'))
ptl = {}
for ln in open('seg_pt.txt', encoding='utf-8').read().split('\n'):
    if ln.strip():
        i, _, t = ln.partition('|')
        ptl[int(i)] = t
assert len(ptl) == len(M), (len(ptl), len(M))
D = {x: ptl[i] for i, (x, y, c) in enumerate(M)}
KEEP = {'Long Island', 'Champagne Castle', 'Dairy Farm', 'Hope Town', 'Thomas Town', 'Clarence Town',
        'James Town', 'Iroco Titicaca Basin', 'Miraflores Titicaca Basin',
        'Santarém - Islamic Necropolis', 'Zhaodong on the northern bank of the Songhua River'}
for _k in [k for k,v in D.items() if k==v and '-' in k and ' ' not in k]:
    del D[_k]
D['Castelo Branco Arrondissement'] = 'distrito de Castelo Branco'
SUF = {
    'District': 'distrito de {}', 'Municipality': 'município de {}', 'Muncipality': 'município de {}',
    'Village': 'vila de {}', 'County': 'condado de {}', 'Province': 'província de {}',
    'Cave': 'Caverna de {}', 'cave': 'Caverna de {}', 'Caves': 'Cavernas de {}', 'Region': 'região de {}',
    'Arrondissement': 'arrondissement de {}', 'Oblast': 'oblast de {}', 'Dpto.': 'departamento de {}',
    'Department': 'departamento de {}', 'Island': 'ilha de {}', 'Islands': 'ilhas {}', 'City': 'cidade de {}',
    'Town': 'cidade de {}', 'site': 'Sítio de {}', 'Site': 'Sítio de {}', 'Ulus': 'ulus de {}',
    'Bay': 'baía de {}', 'Hill': 'Colina de {}', 'Hills': 'colinas de {}', 'Valley': 'vale de {}',
    'River': 'rio {}', 'Farm': 'Fazenda {}', 'Quarry': 'Pedreira de {}', 'Prefecture': 'prefeitura de {}',
    'Rockshelter': 'Abrigo de {}', 'Krai': 'krai de {}', 'Governorate': 'governadoria de {}',
    'Peninsula': 'península de {}', 'Cemetery': 'Cemitério de {}', 'cemetery': 'Cemitério de {}',
    'Tomb': 'Túmulo de {}', 'tomb': 'Túmulo de {}', 'Mountains': 'montes {}', 'Mountain': 'Monte {}',
    'mountain': 'Monte {}', 'Necropolis': 'Necrópole de {}', 'necropolis': 'Necrópole de {}',
    'hillfort': 'Castro de {}', 'State': 'estado de {}', 'Basin': 'bacia do {}', 'basin': 'bacia do {}',
    'Plain': 'planície de {}', 'area': 'área de {}', 'Kurgan': 'Kurgan de {}', 'Lake': 'Lago {}',
    'Castle': 'Castelo de {}', 'commune': 'comuna de {}', 'Cairn': 'Cairn de {}', 'Cairns': 'Cairns de {}',
    'parish': 'paróquia de {}', 'Regency': 'regência de {}', 'Desert': 'deserto de {}',
    'Settlement': 'Povoado de {}', 'Mound': 'Montículo de {}', 'Dunes': 'dunas de {}',
    'coast': 'costa de {}', 'Channel': 'canal {}', 'Gewest': 'região de {}',
}


def T(seg):
    if seg in D:
        return D[seg]
    if seg in KEEP:
        return seg
    w = seg.split(' ')
    if len(w) > 2 and w[-2] == 'Shell' and w[-1] == 'Midden':
        return 'Sambaqui de ' + ' '.join(w[:-2])
    if len(w) > 1 and w[-1] in SUF:
        name = ' '.join(w[:-1])
        return SUF[w[-1]].format(D.get(name, name))
    if len(w) == 2 and w[1] == 'Midden':
        return 'Sambaqui de ' + w[0]
    if len(w) == 1 and '-' in seg:
        h = seg.rsplit('-', 1)
        m = {'Cave': 'Caverna de {}', 'cave': 'Caverna de {}', 'Mountain': 'Monte {}', 'Hillfort': 'Castro de {}',
             'hillfort': 'Castro de {}', 'River': 'rio {}', 'cemetery': 'Cemitério de {}', 'Castle': 'Castelo de {}',
             'Valley': 'Vale de {}', 'City': 'cidade de {}', 'Island': 'Ilha de {}', 'Quarry': 'Pedreira de {}',
             'Hill': 'Colina de {}', 'Ulus': 'ulus de {}'}
        if h[1] in m:
            return m[h[1]].format(h[0])
    return seg


out = {}
for k in es:
    parts = re.split(r'(\s*[(),;/]\s*)', k)
    res = []
    for j, p in enumerate(parts):
        if j % 2 == 0:
            s = p.strip()
            res.append(T(s) if s else p)
        else:
            res.append(p)
    out[k] = ''.join(res)

# report segments es changed but pt left equal
ch = json.load(open('seg_changed.json', encoding='utf-8'))
left = [x for x, y, c in ch if T(x) == x]
print('untranslated-but-es-changed', len(left))
print(left[:80])
json.dump(out, open(HERE + 'ui/src/i18n/places/pt.json', 'w', encoding='utf-8', newline='\n'),
          ensure_ascii=False, indent=2)
open(HERE + 'ui/src/i18n/places/pt.json', 'a', encoding='utf-8', newline='\n').write('\n')
print(len(out))
