import re,sys
G=r'([A-Za-z0-9\-\./&, ]+?)'
inh={'autosomal dominant':'trội trên nhiễm sắc thể thường','autosomal recessive':'lặn trên nhiễm sắc thể thường','autosomal semidominant':'bán trội trên nhiễm sắc thể thường','autosomal dominant and autosomal recessive':'trội và lặn trên nhiễm sắc thể thường'}
eff={'efficacy':'Hiệu quả','toxicity':'Độc tính','dosage':'Liều dùng','metabolism/pk':'Chuyển hóa/dược động học','other':'Khác'}
def t(s):
    m=re.fullmatch(r'(autosomal dominant and autosomal recessive|autosomal dominant|autosomal recessive|autosomal semidominant)\.? (\S+)-related disorders\.?',s,re.I)
    if m: return f'Rối loạn liên quan đến {m[2]} {inh[m[1].lower()]}'
    m=re.fullmatch(r'(\S+)-related (disorders|disorder|condition|conditions)\.?',s,re.I)
    if m: return f'{"Rối loạn" if m[2].lower().startswith("disorder") else "Tình trạng"} liên quan đến {m[1]}'
    m=re.fullmatch(r'(\S+)-(?:related|associated) (neurodevelopmental (?:disorders?|condition))',s,re.I)
    if m: return f'Rối loạn phát triển thần kinh liên quan đến {m[1]}'
    m=re.fullmatch(r'(\S+)-related ciliopathy',s,re.I)
    if m: return f'Bệnh lông chuyển liên quan đến {m[1]}'
    m=re.fullmatch(r'(\S+)-associated (disorders?|condition)',s,re.I)
    if m: return f'{"Rối loạn" if m[2].lower().startswith("disorder") else "Tình trạng"} liên quan đến {m[1]}'
    m=re.fullmatch(r'(.+?) response - (Efficacy|Toxicity|Dosage|Metabolism/PK|Other)',s,re.I)
    if m: return f'Đáp ứng với {m[1]} - {eff[m[2].lower()]}'
    m=re.fullmatch(r'(.+?) response',s,re.I)
    if m and len(m[1])<60 and ' ' not in m[1].strip(): return f'Đáp ứng với {m[1]}'
    return None
for n in sys.argv[1:]:
    a=[];b=[]
    for l in open(f'in_{n}.txt',encoding='utf-8'):
        i,k=l.rstrip('\n').split('\t')
        r=t(k)
        (a if r else b).append(f'{i}\t{r}\n' if r else l)
    open(f'tpl_{n}.txt','w',encoding='utf-8',newline='\n').writelines(a)
    open(f'rest_{n}.txt','w',encoding='utf-8',newline='\n').writelines(b)
    print(n,len(a),len(b))
