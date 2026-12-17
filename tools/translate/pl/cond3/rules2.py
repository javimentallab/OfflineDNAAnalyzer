import re
R=[
 (r'(?i)^premature ovarian failure (\d+)$', r'Przedwczesna niewydolność jajników \1'),
 (r'(?i)^primary ciliary dyskinesia (\d+)$', r'Pierwotna dyskineza rzęsek \1'),
 (r'(?i)^retinitis pigmentosa (\d+)$', r'Barwnikowe zwyrodnienie siatkówki \1'),
 (r'(?i)^nephronophthisis (\d+)$', r'Nefronoftyza \1'),

 (r'(?i)^spermatogenic failure (\d+)$', r'Zaburzenie spermatogenezy  \1'),
 (r'(?i)^spermatogenic failure, X-linked, (\d+)$', r'Zaburzenie spermatogenezy sprzężone z chromosomem X  \1'),
 (r'(?i)^spinocerebellar ataxia, autosomal recessive (\d+)$', r'Ataksja rdzeniowo-móżdżkowa autosomalna recesywna  \1'),
 (r'(?i)^spinocerebellar ataxia (\d+)$', r'Ataksja rdzeniowo-móżdżkowa  \1'),
 (r'(?i)^schizophrenia (\d+)$', r'Schizofrenia  \1'),
]
def rule2(k):
    s=k.strip()
    for p,t in R:
        if re.match(p,s): return re.sub(p,t,s)
    return None
