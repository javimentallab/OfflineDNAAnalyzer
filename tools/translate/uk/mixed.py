import re,glob,sys
pat=re.compile(r'[A-Za-z]*[Ѐ-ӿ][Ѐ-ӿA-Za-z]*|[Ѐ-ӿ]+[A-Za-z]+')
for f in sorted(glob.glob(sys.argv[1] if len(sys.argv)>1 else 'out/ui_*.txt')):
    for n,l in enumerate(open(f,encoding='utf-8'),1):
        for w in re.findall(r"[\w’]+",l):
            if re.search(r'[Ѐ-ӿ]',w) and re.search(r'[A-Za-z]',w) and not re.fullmatch(r'[A-Za-z0-9]+',w):
                print(f,n,w)
