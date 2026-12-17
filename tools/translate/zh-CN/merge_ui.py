import json,re,glob,sys
R='../../../ui/src/i18n/locales/'
def flat(o,p=''):
    r={}
    for k,v in o.items():
        q=p+'.'+k if p else k
        if isinstance(v,dict): r.update(flat(v,q))
        else: r[q]=v
    return r
en_raw=json.load(open(R+'en.json',encoding='utf8'))
en=flat(en_raw)
keys=json.load(open('ui_keys.json',encoding='utf8'))
auto=json.load(open('ui_auto.json',encoding='utf8'))
# overrides of auto-copied values
OV={
'section.extras':'附加功能','seq.no':'否','repeats.range.normal':'正常','cpic_pheno.Normal':'正常','cpic_pheno.Variable':'可变',
'population.nvi':'神经血管','drugs.hla_experimental_tag':'实验性','organ.tissue.Vagina':'阴道',
'archaic.pop.KHV':'京族（越南）','archaic.pop.YRI':'约鲁巴人（尼日利亚）','archaic.pop.ESN':'伊桑人（尼日利亚）',
'ancestry.comp.kg_nigeria':'尼日利亚','ancestry.comp.hgdp_kalash':'卡拉什人','ancestry.comp.hgdp_china':'中国','ancestry.comp.sgdp_china':'中国','ancestry.comp.sgdp_siberia':'西伯利亚','ancestry.map_continent.as':'亚洲',
'ancestry.ho_region.ES_galicia':'加利西亚','ancestry.ho_region.TZ_hadza':'哈扎人','ancestry.ho_region.PK_sindh':'信德','ancestry.ho_region.PK_kalash':'卡拉什人','ancestry.ho_region.PK_hazara':'哈扎拉人','ancestry.ho_region.IN_birhor':'比尔霍尔人','ancestry.ho_region.IN_riang':'Riang 人','ancestry.ho_region.TJ_pamir':'帕米尔人','ancestry.ho_region.TH_maniq':'马尼克人','ancestry.ho_region.PG_bougainville':'布干维尔','ancestry.ho_region.CO_piapoco':'皮亚波科人',
'ancestry.pop.Biaka':'比亚卡人','ancestry.pop.Dai':'傣族','ancestry.pop.Daur':'达斡尔族','ancestry.pop.Hazara':'哈扎拉人','ancestry.pop.Hezhen':'赫哲族','ancestry.pop.Kalash':'卡拉什人','ancestry.pop.Karitiana':'卡里蒂亚纳人','ancestry.pop.Lahu':'拉祜族','ancestry.pop.Mbuti':'姆布提人','ancestry.pop.Miao':'苗族','ancestry.pop.Naxi':'纳西族','ancestry.pop.Oroqen':'鄂伦春族','ancestry.pop.San':'桑人','ancestry.pop.She':'畲族','ancestry.pop.Surui':'苏鲁伊人','ancestry.pop.Tu':'土族','ancestry.pop.Tujia':'土家族','ancestry.pop.Xibo':'锡伯族','ancestry.pop.Yi':'彝族','ancestry.pop.Yoruba':'约鲁巴人','ancestry.pop.Ami':'阿美族','ancestry.pop.Atayal':'泰雅族','ancestry.pop.BantuHerero':'赫雷罗人','ancestry.pop.Chane':'查内人','ancestry.pop.Dinka':'丁卡人','ancestry.pop.Dusun':'杜顺人','ancestry.pop.Esan':'伊桑人','ancestry.pop.Eskimo_Chaplin':'尤皮克人（查普利诺）','ancestry.pop.Eskimo_Naukan':'尤皮克人（瑙坎）','ancestry.pop.Eskimo_Sireniki':'尤皮克人（锡列尼基）','ancestry.pop.Kapu':'卡普人','ancestry.pop.Khonda_Dora':'Khonda Dora 人','ancestry.pop.Kinh':'京族','ancestry.pop.Kusunda':'库孙达人','ancestry.pop.Luhya':'卢希亚人','ancestry.pop.Luo':'卢奥人','ancestry.pop.Madiga':'马迪加人','ancestry.pop.Mala':'马拉人','ancestry.pop.Mende':'门德人','ancestry.pop.Piapoco':'皮亚波科人','ancestry.pop.Relli':'Relli 人','ancestry.pop.Tlingit':'特林吉特人','ancestry.pop.Kinh_Vietnamese':'京族（越南）','ancestry.pop.VLR':'韦拉拉人','ancestry.pop.RAJ':'拉杰普特人','ancestry.pop.RIA':'Riang 人','ancestry.pop.BIR':'比尔霍尔人','ancestry.pop.Ket':'凯特人',
'ancient.quality_provisional':'{{q}}（暂定）','ancient.pub_cite':'{{authors}} 等，{{journal}} {{year}}',
'ancient.culture.yamnaya':'颜那亚文化','ancient.culture.hallstatt':'哈尔施塔特文化','ancient.culture.la_tene':'拉坦诺文化','ancient.culture.unetice':'乌涅蒂采文化','ancient.culture.sintashta':'辛塔什塔文化','ancient.culture.xiongnu':'匈奴','ancient.culture.swifterbant':'斯威夫特班特文化',
'blood.secretor.short.secretor':'分泌型 (Se)','blood.sys.secretor.title':'分泌型 (FUT2)','seq.seconds':'{{n}} 秒','big_five.author':'{{author}} 等',
}
for k,v in OV.items():
    assert k in auto,k
    auto[k]=v
tr={}
for f in sorted(glob.glob('ui_out_*.txt')):
    for line in open(f,encoding='utf8').read().split('\n'):
        if not line.strip(): continue
        i,t=line.split('|',1)
        assert int(i) not in tr,(f,i)
        # decode literal escapes
        out=[];j=0
        while j<len(t):
            c=t[j]
            if c=='\\' and j+1<len(t):
                n=t[j+1]
                out.append('\n' if n=='n' else '\\' if n=='\\' else c+n); j+=2
            else: out.append(c); j+=1
        tr[int(i)]=''.join(out)
for line in open('ui_extra.txt',encoding='utf8').read().split('\n'):
    if line.strip():
        k,t=line.split('|',1); auto[k]=t
missing=[i for i in range(len(keys)) if i not in tr]
print('translated',len(tr),'of',len(keys),'missing',len(missing))
# build nested in en order
def build(o,p=''):
    r={}
    for k,v in o.items():
        q=p+'.'+k if p else k
        if isinstance(v,dict):
            sub=build(v,q)
            if sub: r[k]=sub
        else:
            if q in auto: r[k]=auto[q]
            elif q in kidx and kidx[q] in tr: r[k]=tr[kidx[q]]
            elif q.endswith('_one') and q[:-4]+'_other' in en: pass
            elif '--partial' in sys.argv: pass
            else: raise SystemExit('missing '+q)
    return r
kidx={k:i for i,k in enumerate(keys)}
data=build(en_raw)
# placeholder validation
PH=re.compile(r'\{\{.*?\}\}|<\d+/?>|</\d+>')
bad=0
fl=flat(data)
for k,v in fl.items():
    src=en.get(k)
    if src is None: print('extra',k); continue
    a=sorted(PH.findall(src)); b=sorted(PH.findall(v))
    if a!=b: bad+=1; print('PH',k,a,b)
    if not v.strip(): print('empty',k)
    if src.count('\n')!=v.count('\n'): print('NL',k)
print('bad',bad,'keys',len(fl))
txt=json.dumps(data,ensure_ascii=False,indent=2)
open('zh-CN.json','w',encoding='utf8',newline='').write(txt.replace('\n','\r\n'))
