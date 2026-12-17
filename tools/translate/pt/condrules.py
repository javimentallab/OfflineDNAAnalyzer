import re, sys

GENE = r'[A-Za-z0-9\*\.\-]+'
MODE = {'dominant': 'dominantes', 'recessive': 'recessivos', 'semidominant': 'semidominantes'}


def R(s):
    m = re.fullmatch(r'Autosomal (dominant|recessive|semidominant) (%s)-related disorders' % GENE, s)
    if m:
        return 'Distúrbios autossômicos %s relacionados ao %s' % (MODE[m.group(1)], m.group(2))
    m = re.fullmatch(r'Autosomal dominant and autosomal recessive (%s)-related disorders' % GENE, s)
    if m:
        return 'Distúrbios autossômicos dominantes e recessivos relacionados ao %s' % m.group(1)
    m = re.fullmatch(r'(%s)-related disorders' % GENE, s)
    if m and not m.group(1).lower() in ('x', 'y'):
        return 'Distúrbios relacionados ao %s' % m.group(1)
    m = re.fullmatch(r'(%s) & (%s)-related disorders' % (GENE, GENE), s)
    if m:
        return 'Distúrbios relacionados ao %s e ao %s' % (m.group(1), m.group(2))
    m = re.fullmatch(r'(%s)-related neurodevelopmental disorders?' % GENE, s)
    if m:
        return 'Distúrbio do neurodesenvolvimento relacionado ao %s' % m.group(1)
    m = re.fullmatch(r'(%s)-associated neurodevelopmental disorders?' % GENE, s)
    if m:
        return 'Distúrbio do neurodesenvolvimento associado ao %s' % m.group(1)
    m = re.fullmatch(r'(%s)-associated disorders?' % GENE, s)
    if m:
        return 'Distúrbio associado ao %s' % m.group(1)
    m = re.fullmatch(r'(%s)-related retinopathy' % GENE, s)
    if m:
        return 'Retinopatia relacionada ao %s' % m.group(1)
    m = re.fullmatch(r'(%s)-related condition' % GENE, s)
    if m:
        return 'Condição relacionada ao %s' % m.group(1)
    m = re.fullmatch(r'(%s) deficiency' % GENE, s)
    if m and re.search(r'\d', m.group(1)) :
        return 'Deficiência de %s' % m.group(1)
    return None

PLACE = {'LOS ANGELES': 'Los Angeles', 'TUNIS-BIZERTE': 'Tunis-Bizerte'}


def tc(name):
    out = []
    for w in name.split(' '):
        if re.fullmatch(r"[A-Z]|[A-Z]\.?|\(?[A-Z0-9]\)?|A\(2\)", w):
            out.append(w)
        else:
            out.append('-'.join(p[:1].upper() + p[1:].lower() if p else p for p in re.split(r'-', w)).replace("(", "(").title() if False else re.sub(r"[A-Za-z']+", lambda m: m.group(0)[:1].upper() + m.group(0)[1:].lower(), w))
    return ' '.join(out)


def R2(s):
    m = re.fullmatch(r"HEMOGLOBIN ([A-Z0-9\.\-\(\)' ]+)", s)
    if m and not re.search(r'SYNDROME|METHEMOGLOBINEMIA|HYDROPS', s):
        return 'Hemoglobina ' + tc(m.group(1))
    m = re.fullmatch(r"HPRT ([A-Z ]+)", s)
    if m:
        return 'HPRT ' + tc(m.group(1))
    return None


_R1 = R


def R(s):
    r = _R1(s)
    return r if r is not None else R2(s)


if __name__ == '__main__':
    n = sys.argv[1]
    a = open(f'cond/in_{n}.txt', encoding='utf-8').read().splitlines()
    todo = [x for x in a if R(x) is None]
    open(f'cond/todo_{n}.txt', 'w', encoding='utf-8', newline='\n').write('\n'.join(todo) + '\n')
    print(len(a), len(todo))
