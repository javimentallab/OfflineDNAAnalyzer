import re,sys
G=r'([A-Za-z0-9][A-Za-z0-9&\-/ ]*?)'
SYM=r'([A-Z][A-Z0-9]*(?:[A-Za-z0-9]*)(?:[ &\-][A-Z0-9]+)*)'
T={'disorders':'ความผิดปกติ','disorder':'ความผิดปกติ','condition':'ภาวะ','phenotype':'ฟีโนไทป์'}
STEMS=[
 (r'combined oxidative phosphorylation deficiency (\d+[a-z]?)','ภาวะพร่องการสร้างพลังงานแบบออกซิเดทีฟฟอสโฟริเลชันร่วม'),
 (r'ciliary dyskinesia, primary, (\d+[a-z]?)','ภาวะซิเลียเคลื่อนไหวผิดปกติปฐมภูมิ'),
 (r'complex cortical dysplasia with other brain malformations (\d+[a-z]?)','ภาวะเปลือกสมองเจริญผิดปกติแบบซับซ้อนร่วมกับความผิดปกติอื่นของสมอง'),
 (r'developmental and epileptic encephalopathy,? (\d+[a-z]?)','โรคสมองผิดปกติจากพัฒนาการและโรคลมชัก (DEE)'),
 (r'dilated cardiomyopathy (\d+[a-z]{0,2})','โรคกล้ามเนื้อหัวใจขยายตัว'),
]
def tr(k):
    k=k.rstrip('.')
    for rx,t in STEMS:
        m=re.fullmatch(rx,k,re.I)
        if m:
            g=m[1]
            return t+(' ชนิดที่ ' if g.isdigit() else ' ชนิด ')+g.upper()
    m=re.fullmatch(r'(?i)Autosomal semidominant ([A-Za-z0-9\-]+)-related (disorders?)',k)
    if m: return 'ความผิดปกติที่เกี่ยวข้องกับ %s แบบออโตโซมกึ่งเด่น'%m[1]
    m=re.fullmatch(r'(?i)Autosomal\.? recessive ([A-Za-z0-9\-]+)-related (disorders?)',k)
    if m: return 'ความผิดปกติที่เกี่ยวข้องกับ %s แบบออโตโซมด้อย'%m[1]
    m=re.fullmatch(r'([A-Z][A-Za-z0-9]*)-related ciliopathy',k)
    if m: return 'โรคซิลิโอพาทีที่เกี่ยวข้องกับ '+m[1]
    m=re.fullmatch(r'([A-Z][A-Za-z0-9]*)-related BAFopathy',k)
    if m: return 'โรค BAFopathy ที่เกี่ยวข้องกับ '+m[1]
    m=re.fullmatch(r'(?i)([A-Z][A-Za-z0-9\-]*)[- ](?:related|associated) neurodevelopmental (?:disorder|condition)s?',k)
    if m: return 'ความผิดปกติของพัฒนาการทางระบบประสาทที่เกี่ยวข้องกับ '+m[1]
    m=re.fullmatch(r'(?i)([A-Z][A-Za-z0-9\-]*)[- ]related cancer predisposition',k)
    if m: return 'ความเสี่ยงต่อมะเร็งที่เกี่ยวข้องกับ '+m[1]
    m=re.fullmatch(r'(?i)([A-Z][A-Za-z0-9\-]*)[- ]related intellectual disability',k)
    if m: return 'ภาวะบกพร่องทางสติปัญญาที่เกี่ยวข้องกับ '+m[1]
    m=re.fullmatch(r'(?i)Autosomal dominant and autosomal recessive ([A-Za-z0-9\-]+)-related (disorders?)',k)
    if m: return 'ความผิดปกติที่เกี่ยวข้องกับ %s ทั้งแบบออโตโซมเด่นและแบบออโตโซมด้อย'%m[1]
    m=re.fullmatch(r'(?i)Autosomal dominant ([A-Za-z0-9\-]+)-related (disorders?)',k)
    if m: return 'ความผิดปกติที่เกี่ยวข้องกับ %s แบบออโตโซมเด่น'%m[1]
    m=re.fullmatch(r'(?i)Autosomal recessive ([A-Za-z0-9\-]+)-related (disorders?)',k)
    if m: return 'ความผิดปกติที่เกี่ยวข้องกับ %s แบบออโตโซมด้อย'%m[1]
    m=re.fullmatch(r'(?i)X-linked ([A-Za-z0-9\-]+)-related (disorders?)',k)
    if m: return 'ความผิดปกติที่เกี่ยวข้องกับ %s ถ่ายทอดทางโครโมโซม X'%m[1]
    m=re.fullmatch(r'([A-Za-z0-9]+)-(?:related|associated) (disorders?|conditions?)',k)
    if m and re.search(r'[A-Z]',m[1]) : return ('ความผิดปกติ' if m[2].startswith('disorder') else 'ภาวะ')+'ที่เกี่ยวข้องกับ '+m[1]
    return None
if __name__=='__main__':
    a,b=int(sys.argv[1]),int(sys.argv[2])
    keys=open('keys.txt',encoding='utf-8').read().split('\n')
    out=[];rest=[]
    for i in range(a,b+1):
        k=keys[i-1];t=tr(k)
        (out if t else rest).append((i,k,t))
    open('auto_%d.txt'%a,'w',encoding='utf-8',newline='\n').write(''.join('%d\t%s\n'%(i,t) for i,k,t in out))
    print(len(out),'auto');print('\n'.join('%d\t%s'%(i,k) for i,k,t in rest))
