import re, sys, io
G = r"[A-Za-z0-9][\w\-\*\.]*"
GG = G + r"(?: & " + G + r")*"
PRE = {
 "": "",
 "autosomal dominant ": "ऑटोसोमल प्रभावी ",
 "autosomal recessive ": "ऑटोसोमल अप्रभावी ",
 "autosomal dominant and autosomal recessive ": "ऑटोसोमल प्रभावी और ऑटोसोमल अप्रभावी ",
 "autosomal semidominant ": "ऑटोसोमल अर्ध-प्रभावी ",
 "x-linked ": "X-लिंक्ड ",
 "x-linked recessive ": "X-लिंक्ड अप्रभावी ",
 "x-linked dominant ": "X-लिंक्ड प्रभावी ",
}
SUF = {
 "disorders": "विकार", "disorder": "विकार", "condition": "स्थिति", "conditions": "स्थितियाँ",
 "neurodevelopmental disorder": "तंत्रिका-विकासात्मक विकार",
 "neurodevelopmental disorders": "तंत्रिका-विकासात्मक विकार",
 "neurodevelopmental condition": "तंत्रिका-विकासात्मक स्थिति",
 "syndrome": "सिंड्रोम", "disease": "रोग", "diseases": "रोग",
 "cancer types": "कैंसर के प्रकार", "cancer predisposition": "कैंसर की प्रवृत्ति",
 "intellectual disability": "बौद्धिक अक्षमता",
 "ciliopathy": "सिलियोपैथी",
 "retinopathy": "रेटिनोपैथी", "myopathy": "मायोपैथी", "myopathies": "मायोपैथी",
 "cardiomyopathy": "कार्डियोमायोपैथी", "epilepsy": "मिर्गी", "BAFopathy": "BAFopathy",
 "mitochondrial disorders": "माइटोकॉन्ड्रियल विकार",
 "hypophosphatasia": "हाइपोफॉस्फेटेसिया",
}
SK = "|".join(sorted((re.escape(k) for k in SUF), key=len, reverse=True))
PK = "|".join(sorted((re.escape(k) for k in PRE if k), key=len, reverse=True))
rx = re.compile(r"^(?:(" + PK + r"))?(" + GG + r")-(related|associated) (" + SK + r")$", re.I)
rx_assoc = {"related": "संबंधित", "associated": "संबद्ध"}

def tr(k):
    m = rx.match(k)
    if m:
        pre = PRE.get((m.group(1) or "").lower(), None)
        if pre is None: return None
        g = m.group(2).replace(" & ", " और ")
        suf = SUF.get(m.group(4)) or SUF.get(m.group(4).lower())
        if suf is None: return None
        if m.group(1) and g[0:1].islower() is False:
            pass
        return pre + g + "-" + rx_assoc[m.group(3).lower()] + " " + suf
    return None

if __name__ == "__main__":
    lo, hi = int(sys.argv[1]), int(sys.argv[2])
    rows = [l.rstrip("\n").split("\t")[0] for l in open("src.tsv", encoding="utf8")]
    out = []
    for i in range(lo, hi + 1):
        t = tr(rows[i - 1])
        if t:
            out.append("%d\t%s" % (i, t))
    with open(sys.argv[3], "w", encoding="utf8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    done = {int(l.split("\t")[0]) for l in out}
    print(len(out), "automaticas")
    for i in range(lo, hi + 1):
        if i not in done:
            print("%d\t%s" % (i, rows[i - 1]))
