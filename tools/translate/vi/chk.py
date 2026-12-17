import sys
b=r'<repo>'
def rows(p):
    t=open(p,encoding='utf8').read()
    return [l.split('\t') for l in t.split('\n') if l and not l.startswith('#')], t
def chk(src,dst):
    a,_=rows(src); c,t=rows(dst)
    assert '\r' not in t, 'CR'
    assert len(a)==len(c),(len(a),len(c))
    for x,y in zip(a,c):
        assert x[0]==y[0],(x[0],y[0])
        assert len(x)==len(y),(x[0],len(x),len(y))
        for i,v in enumerate(y):
            if i>=1 and x[i]!='' and v=='' : raise Exception(('empty',x[0],i))
    print('ok',dst,len(c))
if __name__=='__main__': chk(sys.argv[1],sys.argv[2])
