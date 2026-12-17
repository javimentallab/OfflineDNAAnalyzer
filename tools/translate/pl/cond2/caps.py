import re,sys
def cap(s):
    return re.sub(r'[A-Za-z]{2,}',lambda m:m.group(0).capitalize(),s)
def gen(n,prefix,pl,skip=(),tag='hb'):
    out=[]
    for l in open('in_%d.txt'%n,encoding='utf-8'):
        i,k=l.rstrip('\n').split('\t')
        if k.startswith(prefix) and k[len(prefix):].upper()==k[len(prefix):] and int(i) not in skip and 'METHEMO' not in k and 'HYDROPS' not in k:
            r=cap(k[len(prefix):]).replace('Mckees','McKees').replace('Mcgill','McGill')
            out.append(f"{i}|{pl}{r}")
    open('%s_%d.txt'%(tag,n),'w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
    return out
if __name__=="__main__":
    o=gen(int(sys.argv[1]),'HEMOGLOBIN ','Hemoglobina ')
    print(len(o),o[:4])
