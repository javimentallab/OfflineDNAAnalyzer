import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
C = os.path.join(root, "crates")

def rd(p):
    return open(os.path.join(C, p), encoding="utf-8").read()

def wr(p, text):
    assert "\r" not in text
    open(os.path.join(C, p), "wb").write(text.encode("utf-8"))

# ---------- traits (50 names, same order as es.tsv) ----------
traits_ar = """مرض الشريان التاجي
الرجفان الأذيني
السكري من النوع 2
السكتة الدماغية الإقفارية
الانصمام الخثاري الوريدي
كوليسترول LDL
كوليسترول HDL
الدهون الثلاثية
ضغط الدم الانقباضي
مرض الكلى المزمن
النقرس
مؤشر كتلة الجسم
الطول
سرطان الثدي
سرطان البروستاتا
سرطان القولون والمستقيم
الورم الميلانيني
الربو
السكري من النوع 1
الداء البطني
التهاب المفاصل الروماتويدي
الصدفية
التصلب المتعدد
مرض الأمعاء الالتهابي
قصور الغدة الدرقية
مرض ألزهايمر
مرض باركنسون
الغلوكوما (الزرق)
التنكس البقعي المرتبط بالعمر
هشاشة العظام
حصوات المرارة
الذئبة الحمامية الجهازية
القدرة المعرفية (الذكاء السائل)
سنوات التعليم
العصابية
فيتامين د (25-هيدروكسي فيتامين د)
الفيريتين
الهيموغلوبين السكري (HbA1c)
حمض اليوريك
الكوليسترول الكلي
ليبوبروتين(a)
البيليروبين الكلي
ألانين أمينوترانسفيراز (ALT)
غاما-غلوتاميل ترانسفيراز (GGT)
بروتين سي التفاعلي
الكالسيوم
الكرياتينين
الهيموغلوبين
عدد الصفائح الدموية
عدد كريات الدم البيضاء""".split("\n")
rows = [l.split("\t") for l in rd("dna-polygenic/data/traits/es.tsv").split("\n") if l]
assert len(rows) == len(traits_ar) == 50, (len(rows), len(traits_ar))
wr("dna-polygenic/data/traits/ar.tsv", "".join("\t".join([r[0], traits_ar[i]] + r[2:]) + "\n" for i, r in enumerate(rows)))

# ---------- gwas ----------
gwas_ar = """hair_color|لون الشعر
skin_pigmentation|تصبغ الجلد
eye_color|لون العينين
tanning|الاسمرار
sunburn|حروق الشمس
sun_sensitivity|حساسية الجلد للشمس
freckles|النمش
facial_pigmentation|بقع التصبغ في الوجه
nevus_count|عدد الشامات
balding|الصلع
hair_shape|شكل الشعر (مستقيم أو مجعّد)
facial_hair|كثافة اللحية
earlobe|شحمة الأذن الملتصقة
lobe_size|حجم شحمة الأذن
ear_protrusion|بروز الأذنين
ear_shape|شكل الأذن
nose_shape|شكل الأنف
chin_shape|شكل الذقن
lip_shape|شكل الشفتين
wrinkles|تجاعيد الوجه
handedness|استخدام اليد اليسرى أو اليمنى
grip_strength|قوة قبضة اليد
endurance|التحمل البدني
voice_drop|سن تغيّر الصوت
coffee|استهلاك القهوة
caffeine_level|الكافيين في الدم
tea|استهلاك الشاي
alcohol|استهلاك الكحول
bitter_drinks|استهلاك المشروبات المرة (القهوة والشاي والبيرة…)
sweet_drinks|استهلاك المشروبات الحلوة (العصائر والمشروبات الغازية…)
flushing|احمرار الوجه
sweet_liking|حب الحلويات
bitter_taste|إدراك الطعم المر
sweet_taste|إدراك الطعم الحلو
taste|إدراك التذوق
smell|حاسة الشم
motion_sickness|دوار الحركة في السفر
chronotype|النمط الزمني (صباحي أو مسائي)
sleep_duration|ساعات النوم
sleep_latency|الوقت اللازم للنوم
daytime_sleepiness|النعاس أثناء النهار
short_sleep|النوم القصير
snoring|الشخير""".split("\n")
g = rd("dna-traits/data/gwas/es.tsv").split("\n")
body = [l for l in g if l and not l.startswith("#")]
assert len(body) == len(gwas_ar), (len(body), len(gwas_ar))
head = ["# أسماء مجموعات سمات GWAS Catalog بالعربية (gwas_traits.tsv). لا يقدّمها الفهرس إلا بالإنجليزية:",
        "# ترجمة آلية أُعدّت للبرنامج (17-نوفمبر-2026)، وتُعلَّم هكذا في الواجهة."]
out = head[:]
for l, a in zip(body, gwas_ar):
    k, v = a.split("|")
    assert l.split("\t")[0] == k, (l, k)
    out.append(k + "\t" + v)
wr("dna-traits/data/gwas/ar.tsv", "\n".join(out) + "\n")
print("traits+gwas ok")
