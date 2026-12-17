import re,glob,os,json
exec(open('build_ui.py',encoding='utf8').read().split("trans = {}")[0])
pos=0
for cf in sorted(glob.glob('ui_in_*.txt')):
    a=open(cf,encoding='utf8').read().split('\n')[:-1]
    for i,line in enumerate(a):
        if pos<len(todo) and line.startswith(todo[pos][0]+'\t'): pos+=1
        elif '\t' in line and line.split('\t')[0].count('.')>0 and ' ' not in line.split('\t')[0]:
            print(cf,i,repr(line[:80]),'expected',todo[pos][0]); raise SystemExit
print(pos,len(todo))
