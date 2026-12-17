import re
HEAD={'autosomal dominant':'Autosomaalinen dominantti','autosomal recessive':'Autosomaalinen resessiivinen','autosomal dominant and autosomal recessive':'Autosomaalinen dominantti ja resessiivinen','x-linked':'X-kromosomiin kytkeytyvä','x-linked recessive':'X-kromosomiin kytkeytyvä resessiivinen','x-linked dominant':'X-kromosomiin kytkeytyvä dominantti'}
NOUN={ # (sg, pl) after "GENE-geeniin liittyvä"
'disorders':'häiriöt','disorder':'häiriö','condition':'tila','conditions':'tilat','neurodevelopmental disorder':'neurokehityksellinen häiriö','neurodevelopmental disorders':'neurokehitykselliset häiriöt','neurodevelopmental condition':'neurokehityksellinen tila','retinopathy':'retinopatia','myopathy':'myopatia','cardiomyopathy':'kardiomyopatia','ciliopathy':'siliopatia','skeletal dysplasia':'luustodysplasia','cancer predisposition':'syöpäalttius','syndrome':'oireyhtymä','deficiency':'puutos','neuropathy':'neuropatia','epilepsy':'epilepsia','intellectual disability':'älyllinen kehitysvammaisuus','complex neurodevelopmental disorder':'monimutkainen neurokehityksellinen häiriö','mitochondrial disorders':'mitokondriohäiriöt','related disorders':'häiriöt','dominant retinopathy':'dominantti retinopatia','recessive retinopathy':'resessiivinen retinopatia','muscular dystrophy':'lihasdystrofia','leukodystrophy':'leukodystrofia','encephalopathy':'enkefalopatia','cancer types':'syöpätyypit','phenotype':'fenotyyppi','related phenotype':'fenotyyppi','spectrum disorder':'kirjon häiriö'}
PLURAL={'häiriöt','tilat','neurokehitykselliset häiriöt','mitokondriohäiriöt','syöpätyypit'}
def ill(noun):
    return ('liittyvät ' if noun in PLURAL else 'liittyvä ')+noun
def gene(g): return g
def rule(k):
    s=k.strip()
    if re.match(r'^G6PD [A-Z0-9+\- ]+$',s): return s
    if re.match(r'^HPRT [A-Z .\-]+$',s) or re.match(r'^HP:[0-9%A-Z; :]+$',s): return s
    m=re.match(r'^HEMOGLOBIN ([A-Z0-9()\-.,/ ]+)$',s)
    if m and 'METHEMOGLOBINEMIA' not in s and 'SYNDROME' not in s: return 'HEMOGLOBIINI '+m.group(1)
    m=re.match(r'^((?:autosomal dominant and autosomal recessive|autosomal dominant|autosomal recessive|x-linked recessive|x-linked dominant|x-linked) )?(\S+?)-(?:related|associated|linked) (.+)$',s,re.I)
    if m:
        h,g,n=m.groups()
        nn=NOUN.get(n.lower())
        if nn and not re.search(r'[a-z]{4,}.*-related',g):
            pre=HEAD[h.strip().lower()]+' ' if h else ''
            if h: pre=pre
            return (pre+g+'-geeniin '+ill(nn)) if not h else (pre+g+'-geeniin '+ill(nn))
    m=re.match(r'^((?:autosomal dominant and autosomal recessive|autosomal dominant|autosomal recessive|x-linked recessive|x-linked dominant|x-linked) )?(\S+?) (?:& |and )(\S+?)-related (disorders|disorder)$',s,re.I)
    if m:
        h,a,b,n=m.groups()
        pre=HEAD[h.strip().lower()]+' ' if h else ''
        return pre+a+'- ja '+b+'-geeneihin '+ill(NOUN[n.lower()])
    m=re.match(r'^(\S+?) (retinopathy|myopathy|cardiomyopathy|ciliopathy|neurodevelopmental disorders?|neurodevelopmental condition|skeletal dysplasia|cancer predisposition|syndrome|disorders?|condition)$',s,re.I)
    if m and re.match(r'^[A-Z][A-Z0-9]{2,}[A-Za-z0-9\-]*$',m.group(1)):
        n=NOUN[m.group(2).lower()]
        return m.group(1)+'-geeniin '+ill(n)
    return None
