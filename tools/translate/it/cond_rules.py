"""Rules for the names that are the same pattern with a gene: «Autosomal dominant X-related disorders»."""
import re

INH = {
    "": "",
    "autosomal dominant and autosomal recessive": ", autosomici dominanti e recessivi",
    "autosomal dominant": ", autosomici dominanti",
    "autosomal recessive": ", autosomici recessivi",
    "autosomal semidominant": ", autosomici semidominanti",
    "x-linked recessive": ", recessivi legati all'X",
    "x-linked dominant": ", dominanti legati all'X",
    "x-linked": ", legati all'X",
}
PAT = re.compile(r"^(autosomal dominant and autosomal recessive|autosomal semidominant|autosomal dominant|autosomal recessive|x-linked recessive|x-linked dominant|x-linked)?\s*([A-Za-z0-9]+(?:-[A-Za-z0-9]+)*(?:\s*&\s*[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*)*)-related disorders$", re.I)


def rule(name):
    m = PAT.match(name.strip())
    if not m:
        return None
    return "Disturbi correlati a " + re.sub(r"\s*&\s*", " e ", m.group(2)) + INH[(m.group(1) or "").lower()]


IDENT = re.compile(r"^G6PD [A-Z0-9+ -]+$")


def rule_all(name):
    """Rules for patterns; names that stay as they are (G6PD variants have a place name)."""
    r = rule(name)
    if r is not None:
        return r
    if IDENT.match(name.strip()):
        return name.strip()
    return None


HB = re.compile(r"^HEMOGLOBIN ([A-Z0-9().,'/ -]+)$")
SMALL = {"OF", "DE", "LA", "DU", "DES", "DEL"}


def _hb_word(w):
    if w in SMALL:
        return w.lower()
    if len(w) <= 1 or re.search(r"\d", w) or "." in w:
        return w
    m = re.match(r"^([(]*)([A-Z'-]+)([)]*)$", w)
    if m:
        return m.group(1) + (m.group(2)[:1] + m.group(2)[1:].lower() if len(m.group(2)) > 1 else m.group(2)) + m.group(3)
    return w


def hb_rule(name):
    m = HB.match(name.strip())
    if not m or "SYNDROME" in name or "METHEMOGLOBINEMIA" in name:
        return None
    return "Emoglobina " + " ".join(_hb_word(w) for w in m.group(1).split(" "))


_rule_all = rule_all


def rule_all(name):
    r = _rule_all(name)
    if r is not None:
        return r
    return hb_rule(name)


HPRT = re.compile(r"^HPRT ([A-Z ]+)$")
HPT = re.compile(r"^HP:[0-9%A-Z;: ]+$")
_rule_all2 = rule_all


def rule_all(name):
    r = _rule_all2(name)
    if r is not None:
        return r
    m = HPRT.match(name.strip())
    if m:
        return "HPRT " + " ".join(w.capitalize() for w in m.group(1).split(" "))
    if HPT.match(name.strip()):
        return name.strip().replace("%3B", ";")
    return None


IDENT2 = re.compile(r"^(PI [A-Z0-9()' ]+|PRB3[A-Z]\([A-Z]+\))$")
_rule_all3 = rule_all


def rule_all(name):
    r = _rule_all3(name)
    if r is not None:
        return r
    if IDENT2.match(name.strip()):
        return name.strip()
    return None
