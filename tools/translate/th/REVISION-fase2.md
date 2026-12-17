# Revisión fase 2 (th): CPIC y DPWG

Filas revisadas: 348 (145 CPIC, 203 DPWG) de `tools/translate/th/revisar-fase2.tsv`.
Comprobaciones: fuerza (should/must/avoid/contraindicated/not recommended/do not), negaciones, multiplicadores y
fracciones (reduce by/to, fold, half, double, % of), números y unidades. Sin errores de sentido, de negación,
de multiplicadores ni de cifras.

## Cambios (solo 4 filas, todas de fuerza)
Motivo: «Adjustment of the initial dose should be guided by toxicity...» estaba traducido como orden seca
(«ปรับขนาดยาเริ่มต้นตามความเป็นพิษ»), sin la forma de recomendación «ควร». En las demás filas ya llevaba «ควร».

- dpwg fila 11 (2 apariciones): ปรับขนาดยาเริ่มต้นตามความเป็นพิษ → ควรปรับขนาดยาเริ่มต้นตามความเป็นพิษ
- dpwg fila 12 (2 apariciones): igual
- dpwg fila 31 (1): igual
- dpwg fila 98 (1): igual

## Segunda pasada: lectura manual de las 348 filas (una a una)
Cambios adicionales, 3 filas (todas en `crates/dna-health/data/cpic/th.tsv`):

- cpic fila 178 (voriconazol): «at a preferably lower than standard dosage» estaba como «ในขนาดที่ต่ำกว่าขนาดมาตรฐานเป็นที่น่าพอใจ»
  (≈ «en una dosis inferior que es satisfactoria»), sentido torcido. Antes → después: «…ควรให้วอริโคนาโซลในขนาดที่ต่ำกว่าขนาดมาตรฐานเป็นที่น่าพอใจ»
  → «…ควรให้วอริโคนาโซลโดยควรใช้ขนาดที่ต่ำกว่าขนาดมาตรฐาน» (dosis preferiblemente inferior a la estándar).
- cpic fila 480 (voriconazol): mismo caso, «เป็นที่ต้องการ» → «โดยควรใช้ขนาดที่ต่ำกว่าขนาดมาตรฐาน».
- cpic fila 470 (CACNA1S, anestésicos): «malignant hyperthermia» salía como «ไข้สูงชนิดมะเร็ง» (hipertermia «cancerosa»,
  error de sentido); → «ไข้สูงชนิดร้ายแรง» como en el resto de filas. Además «relatively contraindicated» estaba como
  «ข้อห้ามใช้โดยเปรียบเทียบ» → «ข้อห้ามใช้โดยสัมพัทธ์» (contraindicación relativa), igual que las demás filas.

Sin más fallos en las 348 filas (fuerza, negaciones, fracciones/multiplicadores, números y unidades); las filas
DPWG 11/12/31/98 de `revisar-fase2.tsv` muestran el texto previo a la primera corrección (el fichero de datos ya la lleva).
