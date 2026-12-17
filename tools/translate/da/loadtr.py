import glob, os

here = os.path.dirname(os.path.abspath(__file__))


def load_translations():
    """Translations by key: out_ui_NN.txt use the indexes of the in_ui_NN.txt files; extra_ui.txt uses keys."""
    idx2key = {}
    for f in sorted(glob.glob(os.path.join(here, 'in_ui_*.txt'))):
        for line in open(f, encoding='utf8'):
            a, k, v = line.rstrip('\n').split('\t', 2)
            idx2key[int(a)] = k
    trk = {}
    for f in sorted(glob.glob(os.path.join(here, 'out_ui_*.txt'))):
        for line in open(f, encoding='utf8'):
            line = line.rstrip('\n')
            if not line:
                continue
            a, b = line.split('\t', 1)
            trk[idx2key[int(a)]] = b.replace('\\n', '\n')
    for f in sorted(glob.glob(os.path.join(here, 'extra_ui*.txt'))):
        for line in open(f, encoding='utf8'):
            line = line.rstrip('\n')
            if not line:
                continue
            k, b = line.split('\t', 1)
            trk[k] = b.replace('\\n', '\n')
    return trk
