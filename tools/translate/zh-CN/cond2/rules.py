import re,sys
G=r'([A-Za-z0-9\-/&, ]+?)'
R=[
 (r'^autosomal dominant and autosomal recessive (\S+)-related disorders?$', r'常染色体显性和隐性\1相关疾病'),
 (r'^autosomal dominant (\S+)-related disorders?$', r'常染色体显性\1相关疾病'),
 (r'^autosomal recessive (\S+)-related disorders?$', r'常染色体隐性\1相关疾病'),
 (r'^X-linked (\S+)-related disorders?$', r'X连锁\1相关疾病'),
 (r'^(\S+)-related disorders?$', r'\1相关疾病'),
 (r'^(\S+)-associated disorders?$', r'\1相关疾病'),
 (r'^(\S+)-related condition$', r'\1相关病症'),
 (r'^(\S+)-associated condition$', r'\1相关病症'),
 (r'^(\S+)-related neurodevelopmental disorders?$', r'\1相关神经发育障碍'),
 (r'^(\S+)-associated neurodevelopmental disorders?$', r'\1相关神经发育障碍'),
 (r'^(\S+)-related BAFopathy$', r'\1相关BAF病'),
]
def tr(k):
    for p,r in R:
        m=re.match(p,k,re.I)
        if m: return re.sub(p,r,k,flags=re.I)
    return None
if __name__=='__main__':
    # usage: rules.py in out_rest
    done={}
    for l in open(sys.argv[1],encoding='utf8'):
        i,k=l.rstrip('\n').split('|',1)
        t=tr(k)
        if t: done[i]=t
    print(len(done),file=sys.stderr)
    with open(sys.argv[2],'w',encoding='utf8') as f:
        for i,t in done.items(): f.write(f'{i}|{t}\n')
