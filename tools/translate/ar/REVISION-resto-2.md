# Revisión del resto (mitad 2) - árabe (ar)

Leídas una a una las 689 filas de `resto-fase2-2.tsv` (429 CPIC, 260 DPWG). Corregidas 2.

| Tabla | Fila | Tipo | Motivo | Antes → después |
|---|---|---|---|---|
| cpic | 536 | sentido (ambigüedad) | «higher risk of ... event-free and recurrence-free survival» podía leerse como mayor supervivencia | `خطر أعلى لعودة سرطان الثدي، والبقاء الخالي من الأحداث والخالي من النكس` → `خطر أعلى لعودة سرطان الثدي، ونقص في البقاء الخالي من الأحداث والخالي من النكس` |
| dpwg | 19 | palabra pegada con letra espuria | «avoid clomipramine» + «Antidepressants...» quedaba como `الكلوميبراميندمضادات` | `الكلوميبراميندمضادات` → `الكلوميبرامين.مضادات` |
