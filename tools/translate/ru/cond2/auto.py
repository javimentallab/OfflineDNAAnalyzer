import re, sys

GENE = r"[A-Za-z0-9][A-Za-z0-9\-\.\*]*"
GENES = rf"({GENE}(?: (?:&|and) {GENE})*)"
PREFIX = {
    "": "",
    "autosomal dominant ": "Аутосомно-доминантные ",
    "autosomal recessive ": "Аутосомно-рецессивные ",
    "autosomal dominant and autosomal recessive ": "Аутосомно-доминантные и аутосомно-рецессивные ",
    "x-linked ": "Х-сцепленные ",
    "autosomal semidominant ": "Аутосомно-полудоминантные ",
    "autosomal. recessive ": "Аутосомно-рецессивные ",
}
KIND = {
    "disorders": "нарушения",
    "disorder": "нарушение",
    "condition": "состояние",
    "conditions": "состояния",
    "diseases": "заболевания",
    "disease": "заболевание",
}
rx = re.compile(r"^(autosomal dominant and autosomal recessive |autosomal dominant |autosomal recessive |autosomal semidominant |autosomal\. recessive |x-linked |)"
                + GENES + r"-(?:related|associated) (disorders|disorder|condition|conditions)\.?$", re.I)


def gene_join(g):
    return re.sub(r" (?:&|and) ", " и ", g)


def auto(key):
    m = rx.match(key)
    if not m:
        return None
    pre = PREFIX[m.group(1).lower()]
    gene = gene_join(m.group(2))
    kind = m.group(3).lower()
    if pre:
        # plural forms agree with prefix
        if kind in ("disorders", "conditions"):
            noun = "нарушения" if kind == "disorders" else "состояния"
            return f"{pre}{noun}, связанные с {gene}"
        noun = {"disorder": "Нарушение", "condition": "Состояние"}[kind]
        adj = pre.replace("ые ", "ое ").replace("ные ", "ное ")
        return f"{adj}{noun.lower()}, связанное с {gene}"
    noun = KIND[kind]
    n = noun[0].upper() + noun[1:]
    rel = "связанные" if kind in ("disorders", "conditions", "diseases") else "связанное"
    return f"{n}, {rel} с {gene}"


if __name__ == "__main__":
    for line in open(sys.argv[1], encoding="utf-8"):
        n, k = line.rstrip("\n").split("\t", 1)
        a = auto(k)
        if a:
            print(f"{n}\t{a}")
