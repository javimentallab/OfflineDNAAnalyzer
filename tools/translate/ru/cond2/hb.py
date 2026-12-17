import re,sys
def tc(w):
    if re.fullmatch(r"[A-Z]\.?",w) or re.fullmatch(r"\(?[A-Z]\)?",w): return w
    if re.fullmatch(r"([A-Z]\.)+[A-Z]?\.?",w): return w
    if w=="ST.": return "St."
    if w=="A(2)": return w
    if w.startswith("("): return "("+tc(w[1:])
    if w.endswith(")") and len(w)>1 and "(" not in w: return tc(w[:-1])+")"
    return "-".join(p[:1]+p[1:].lower() for p in w.split("-"))
def hb(key):
    m=re.fullmatch(r"HEMOGLOBIN (.+)",key)
    if not m: return None
    rest=m.group(1)
    if rest.upper()!=rest: return None
    return "Гемоглобин "+" ".join(tc(w) for w in rest.split(" "))
if __name__=="__main__":
    for l in open('keys.txt',encoding='utf8'):
        n,k=l.rstrip('\n').split('\t',1)
        h=hb(k)
        if h: print(n+'\t'+h)
