import re
RULES = [
    (r"^spermatogenic failure (\d+)$", "Нарушение сперматогенеза {0}"),
    (r"^spermatogenic failure, X-linked, (\d+)$", "Нарушение сперматогенеза, сцепленное с X-хромосомой, {0}"),
    (r"^spinocerebellar ataxia, autosomal recessive (\d+)$", "Спиноцеребеллярная атаксия, аутосомно-рецессивная {0}"),
    (r"^spastic paraplegia (\d+[ab]?), autosomal recessive$", "Спастическая параплегия {0}, аутосомно-рецессивная"),
    (r"^spastic paraplegia (\d+[ab]?), autosomal dominant$", "Спастическая параплегия {0}, аутосомно-доминантная"),
    (r"^systemic lupus erythematosus (\d+)$", "Системная красная волчанка {0}"),
    (r"^systemic lupus erythematosus related to (\w+)$", "Системная красная волчанка, связанная с {0}"),

    (r"^premature ovarian failure (\d+)$", "Преждевременная недостаточность яичников {0}"),
    (r"^primary ciliary dyskinesia (\d+)$", "Первичная цилиарная дискинезия {0}"),
]
def pat(key):
    for rx, tpl in RULES:
        m = re.match(rx, key, re.I)
        if m:
            return tpl.format(*m.groups())
    return None

G = r"([A-Z][A-Za-z0-9\-\.]*\d[A-Za-z0-9\-\.]*|[A-Z]{3,}[A-Za-z0-9\-\.]*)"
GEN = [
    ("retinopathy", "Ретинопатия", "связанная"),
    ("myopathy", "Миопатия", "связанная"),
    ("cardiomyopathy", "Кардиомиопатия", "связанная"),
    ("syndrome", "Синдром", "связанный"),
    ("neurodevelopmental disorder", "Нарушение нейроразвития", "связанное"),
    ("neurodevelopmental condition", "Нарушение нейроразвития", "связанное"),
    ("neurodevelopmental disease", "Нейроразвитийное заболевание", "связанное"),
    ("neurodevelopmental syndrome", "Нейроразвитийный синдром", "связанный"),
    ("developmental delay", "Задержка развития", "связанная"),
    ("neurodevelopmental disorders", "Нарушения нейроразвития", "связанные"),
    ("epilepsy", "Эпилепсия", "связанная"),
    ("mitochondrial disease", "Митохондриальное заболевание", "связанное"),
    ("cancer predisposition", "Предрасположенность к раку", "связанная"),
    ("type 1 interferonopathy", "Интерферонопатия 1 типа", "связанная"),
    ("congenital heart disease", "Врождённый порок сердца", "связанный"),
]
_old = pat
def pat(key):
    r = _old(key)
    if r: return r
    m = re.match(r"^Retinitis pigmentosa (\d+)$", key, re.I)
    if m: return "Пигментный ретинит " + m.group(1)
    for en, ru, adj in GEN:
        m = re.match(r"^" + G + r"-(?:related|associated) " + re.escape(en) + r"$", key, re.I)
        if m:
            return f"{ru}, {adj} с {m.group(1)}"
    return None
