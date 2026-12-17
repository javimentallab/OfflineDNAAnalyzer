import re
def rule(en):
    m = re.match(r'^autosomal (dominant and autosomal recessive|dominant|recessive|semidominant) (\S+)-related disorders$', en, re.I)
    if m:
        k = m.group(1).lower()
        pre = {'dominant':'Otozomal dominant','recessive':'Otozomal resesif','semidominant':'Otozomal yarı dominant','dominant and autosomal recessive':'Otozomal dominant ve otozomal resesif'}[k]
        return f'{pre} {m.group(2)} ile ilişkili bozukluklar'
    m = re.match(r'^([A-Z0-9][A-Za-z0-9-]*)-related disorders$', en)
    if m:
        return f'{m.group(1)} ile ilişkili bozukluklar'
    m = re.match(r'^([A-Z0-9][A-Za-z0-9-]*)-related ciliopathy$', en)
    if m:
        return f'{m.group(1)} ile ilişkili siliyopati'
    m = re.match(r'^([A-Z0-9][A-Za-z0-9-]*(?: & [A-Z0-9][A-Za-z0-9-]*)*)-related disorders$', en, re.I)
    if m and m.group(1)[0].isupper():
        return f'{m.group(1)} ile ilişkili bozukluklar'
    return None
