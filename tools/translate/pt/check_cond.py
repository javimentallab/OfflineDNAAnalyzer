import sys, re
n = sys.argv[1]
a = open(f'cond/in_{n}.txt', encoding='utf-8').read().splitlines()
b = open(f'cond/out_{n}.txt', encoding='utf-8').read().splitlines()
print(len(a), len(b))
tok = lambda s: set(t.lower() for t in re.findall(r'[A-Za-z]*[A-Za-z]\d[A-Za-z0-9*]*', s))
bad = 0
for i, (x, y) in enumerate(zip(a, b)):
    tx = tok(x)
    ty = tok(y)
    if not tx <= ty:
        bad += 1
        if bad < 25:
            print(i, x, '|', y, tx - ty)
print('mismatch', bad)
