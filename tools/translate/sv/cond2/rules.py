import re
def rule(k):
    m=re.fullmatch(r'(?i)autosomal[ -](dominant|recessive|semidominant)(?: and autosomal (recessive))? ([A-Za-z0-9]+(?:-[0-9]+)?)-related disorders\.?',k)
    if m:
        a={'dominant':'dominanta','recessive':'recessiva','semidominant':'semidominanta'}[m.group(1).lower()]
        if m.group(2): return f'Autosomalt dominanta och autosomalt recessiva {m.group(3)}-relaterade sjukdomar'
        return f'Autosomalt {a} {m.group(3)}-relaterade sjukdomar'
    m=re.fullmatch(r'(?i)autosomal\. recessive ([A-Za-z0-9]+(?:-[0-9]+)?)-related disorders',k)
    if m: return f'Autosomalt recessiva {m.group(1)}-relaterade sjukdomar'
    m=re.fullmatch(r'([A-Za-z0-9]+(?:-[0-9]+)?)-related disorders',k)
    if m: return f'{m.group(1)}-relaterade sjukdomar'
    m=re.fullmatch(r'(?i)autosomal dominant ([A-Za-z0-9]+(?:-[0-9]+)?)-related cancer types',k)
    if m: return f'Autosomalt dominanta {m.group(1)}-relaterade cancertyper'
    return None
