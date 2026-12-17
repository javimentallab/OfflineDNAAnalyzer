"""Regular patterns of the disease names, translated by rule into Danish.
Writes cauto_NN.txt (index<TAB>Danish) for the lines of cin_NN.txt a rule resolves, and
crest_NN.txt with the lines left for hand translation (those not in cout_NN.txt).
Usage: python -I -X utf8 tools/translate/da/auto_cond.py"""
import glob, os, re
here = os.path.dirname(os.path.abspath(__file__))

G = r"([A-Za-z0-9][A-Za-z0-9_\-/\.]*(?: & [A-Za-z0-9][A-Za-z0-9_\-/\.]*)*)"
MODE = {
    "autosomal dominant": "Autosomal dominant",
    "autosomal recessive": "Autosomal recessiv",
    "autosomal semidominant": "Autosomal semidominant",
    "autosomal dominant and autosomal recessive": "Autosomal dominant og autosomal recessiv",
    "autosomal-recessive": "Autosomal recessiv",
}
SUF = [
    (r"-related disorders", "-relaterede lidelser"),
    (r"-related disorder", "-relateret lidelse"),
    (r"-associated disorders", "-associerede lidelser"),
    (r"-associated disorder", "-associeret lidelse"),
    (r"-related condition", "-relateret tilstand"),
    (r"-associated condition", "-associeret tilstand"),
    (r"-related neurodevelopmental disorders", "-relaterede neuroudviklingsforstyrrelser"),
    (r"-related neurodevelopmental disorder", "-relateret neuroudviklingsforstyrrelse"),
    (r"-associated neurodevelopmental disorders", "-associerede neuroudviklingsforstyrrelser"),
    (r"-associated neurodevelopmental disorder", "-associeret neuroudviklingsforstyrrelse"),
    (r"-related ciliopathy", "-relateret ciliopati"),
    (r"-related BAFopathy", "-relateret BAFopati"),
    (r"-related retinopathy", "-relateret retinopati"),
    (r"-related cancer predisposition", "-relateret kræftdisposition"),
    (r"-related intellectual disability", "-relateret intellektuel funktionsnedsættelse"),
    (r"-related myopathy", "-relateret myopati"),
    (r"-related cardiomyopathy", "-relateret kardiomyopati"),
    (r"-related epilepsy", "-relateret epilepsi"),
    (r"-related syndrome", "-relateret syndrom"),
    (r"-related neuropathy", "-relateret neuropati"),
    (r"-related spastic paraplegia", "-relateret spastisk paraplegi"),
]
DRUG_RESP = {"Toxicity": "toksicitet", "Efficacy": "virkning", "Dosage": "dosering", "Metabolism/PK": "omsætning/PK", "Other": "andet"}


def conv(g):
    return g.replace(" & ", " og ")


def rule(s):
    t = s.strip().rstrip('.')
    low = t.lower()
    # drug response
    m = re.match(r"^(.+?) response - (Toxicity|Efficacy|Dosage|Metabolism/PK|Other)$", t, re.I)
    if m:
        return f"Respons på {m.group(1)} - {DRUG_RESP[m.group(2).title() if m.group(2).lower()!='metabolism/pk' else 'Metabolism/PK']}"
    # gene patterns
    for en, da in SUF:
        m = re.match(r"^" + G + re.escape(en) + r"$", t, re.I)
        if m:
            g = m.group(1)
            if " & " in g:
                a = g.split(" & ")
                return conv(" & ".join(a[:-1])).replace(" og ", ", ") + " og " + a[-1] + da if len(a) > 2 else a[0] + "- og " + a[1] + da
            return g + da
        for mk, mv in sorted(MODE.items(), key=lambda x: -len(x[0])):
            m = re.match(r"^" + re.escape(mk) + r" " + G + re.escape(en) + r"$", t, re.I)
            if m:
                return f"{mv} {m.group(1)}{da}"
    m = re.match(r"^(autosomal dominant|autosomal recessive) (nonsyndromic hearing (?:loss|impairment)) (\d+[A-Za-z]?)$", t, re.I)
    if m:
        return f"{MODE[m.group(1).lower()]} ikke-syndromisk hørenedsættelse {m.group(3)}"
    return None


def main():
    for f in sorted(glob.glob(os.path.join(here, 'cin_*.txt'))):
        nn = os.path.basename(f)[4:6]
        done = set()
        cout = os.path.join(here, f'cout_{nn}.txt')
        if os.path.exists(cout):
            for l in open(cout, encoding='utf8'):
                if l.strip():
                    done.add(int(l.split('\t')[0]))
        auto, rest = [], []
        for l in open(f, encoding='utf8'):
            i, k = l.rstrip('\n').split('\t', 1)
            i = int(i)
            if i in done:
                continue
            r = rule(k)
            if r:
                auto.append(f'{i}\t{r}')
            else:
                rest.append(f'{i}\t{k}')
        open(os.path.join(here, f'cauto_{nn}.txt'), 'w', encoding='utf8', newline='\n').write('\n'.join(auto) + ('\n' if auto else ''))
        open(os.path.join(here, f'crest_{nn}.txt'), 'w', encoding='utf8', newline='\n').write('\n'.join(rest) + ('\n' if rest else ''))
        print(nn, 'auto', len(auto), 'rest', len(rest))


main()
