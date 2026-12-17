import re
NUM = {
 "premature ovarian failure": "समय-पूर्व डिंबग्रंथि विफलता",
 "primary ciliary dyskinesia": "प्राथमिक सिलियरी डिस्काइनेसिया",
 "platelet-type bleeding disorder": "प्लेटलेट-प्रकार रक्तस्राव विकार",
 "retinitis pigmentosa": "रेटिनाइटिस पिगमेंटोसा",
 "ritscher-schinzel syndrome": "रिट्शर-शिंज़ेल सिंड्रोम",
 "schizophrenia": "सिज़ोफ्रेनिया",
 "spermatogenic failure": "शुक्राणुजनन विफलता",
 "spastic paraplegia": "स्पास्टिक अधोपक्षाघात",
 "spinocerebellar ataxia": "स्पिनोसेरिबेलर गतिभंग",
 "short-rib thoracic dysplasia": "छोटी-पसली वक्षीय डिस्प्लेसिया",
 "seckel syndrome": "सेकेल सिंड्रोम",
 "spastic ataxia": "स्पास्टिक गतिभंग",
 "shwachman-diamond syndrome": "श्वाखमान-डायमंड सिंड्रोम",
 "silver-russell syndrome": "सिल्वर-रसेल सिंड्रोम",
 "psoriasis": "सोरायसिस",
 "osteoarthritis susceptibility": "ऑस्टियोआर्थराइटिस संवेदनशीलता",
}
GEN = {"autosomal recessive":"ऑटोसोमल अप्रभावी","autosomal dominant":"ऑटोसोमल प्रभावी","x-linked":"X-लिंक्ड","ad":"ऑटोसोमल प्रभावी","ar":"ऑटोसोमल अप्रभावी"}
SUF = {" with polydactyly":" पॉलीडैक्टिली के साथ"," without polydactyly":" पॉलीडैक्टिली के बिना"," with or without polydactyly":" पॉलीडैक्टिली के साथ या बिना"}
RX = re.compile(r"^(.*?)(, type| type)? (\d+[A-Za-z]?)((?: with(?:out| or without)? polydactyly)?)$", re.I)
RX2 = re.compile(r"^(.*?), (autosomal recessive|autosomal dominant|X-linked) (\d+[A-Za-z]?)$", re.I)
def tr(k):
    if k.startswith("PI ") or k.startswith("PRB3"): return k
    m = RX.match(k)
    if m and m.group(1).lower() in NUM:
        s = NUM[m.group(1).lower()] + (" प्रकार " if m.group(2) else " ") + m.group(3)
        if m.group(4):
            s = m.group(3)+" " if False else s
            s = NUM[m.group(1).lower()] + " " + m.group(3) + SUF[m.group(4).lower()]
        return s
    m = RX2.match(k)
    if m and m.group(1).lower() in NUM:
        return NUM[m.group(1).lower()] + ", " + GEN[m.group(2).lower()] + " " + m.group(3)
    return None
