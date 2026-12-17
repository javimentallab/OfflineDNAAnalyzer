# Cola de las tablas grandes (la lleva la sesión principal)

✅✅ 17-dic: LOS 24 IDIOMAS COMPLETOS (fase 1). Comprobado que no falta ningún fichero. Integración lanzada
(subagente Opus con ENCARGO-INTEGRAR.md).

✅ pt COMPLETO (fase 1 entera, también places y conditions 7.771) — primer idioma terminado.
✅ fr COMPLETO (fase 1 entera).
✅ nl COMPLETO (conditions/nl.tsv 7.771 escrito por build_cond.py).
✅ it COMPLETO (fase 1 entera; tuteo).
✅ da COMPLETO (fase 1 entera).
✅ nb COMPLETO (partes juntadas con tools/translate/merge_parts.py nb → 7.771).
✅ cs COMPLETO (merge_parts.py cs → 7.771).
- vi · interfaz+tablas+README HECHOS · places lanzado · conditions PENDIENTE
- id · interfaz+tablas+README HECHOS · places lanzado · conditions PENDIENTE
- ko · conditions 1 · HECHO (2.600)
- ko · conditions 3 · lanzado
- ru · conditions 2 · HECHO (2.600)
- hi · conditions 2 · lanzado (en paralelo a la 1)
- hi · places · HECHO (3.453)
- hi · conditions 1 · lanzado
- ru · conditions 1 · HECHO (2.600)
- ru · conditions 3 · lanzado
- zh-CN · conditions 1 · HECHO (2.600; fila 275 «Aerodigestive tract cancer» añade «escamoso»: corregir a 上呼吸消化道癌)
- zh-CN · conditions 3 · lanzado
- fi · todo hecho (places por script) salvo conditions: 4.696/7.771 con SU sistema (cond_bases.json, seguir desde
  índice 2330, ver tools/translate/fi/ESTADO.md; no tocar rules_cond.py sin mkbases.py). Continuación lanzada.
- 17-dic 00:3x: retomados con SendMessage los 19 cortados por el límite (sv3, ja places, de2, vi, nb3, id, cs3,
  hu2, th interfaz, ar, he, it, da, tr2, uk cond, zh places, pl2, nl 08-12, ru places).
- zh-CN · places · HECHO (places/zh.json, 3.453)
- ja · conditions 2 · lanzado (en paralelo a la 1)
- ru · places · lanzado
- hi · interfaz COMPLETA (continuación)
- ja · places · lanzado

Formato: idioma · tabla/parte · estado (lanzado HH:MM / hecho).

- sv · places · HECHO (3.453; script translate_places.py; ~130 restos en inglés, nombres propios; 129k tokens)
- sv · conditions 1 · HECHO (2.600)
- sv · conditions 2 · HECHO (2.600)
- sv · conditions 3 · lanzado
- nb · places · hecho por el subagente de interfaz (por reglas; 257 restos en inglés en tools/translate/nb/places/left_nb.tsv)
- nb · conditions 1 · HECHO (2.600; 173k tokens)
- nb · conditions 2 · HECHO (2.600)
- nb · conditions 3 · lanzado
- de · places · HECHO (3.453; script en tools/translate/aadr_places/de/)
- de · conditions 1 · HECHO (2.600; deja %3B en valores → normalizar a ; al juntar)
- de · conditions 2 · HECHO (2.600)
- de · conditions 3 · lanzado
- th · interfaz COMPLETA. 🛑 Su build_ui.py descartaba claves acabadas en `_one` que NO son plurales
  (archaic.copies_one, archaic.effect_one, history.copies_one, history.zyg_one, family.car.only_one,
  repeats.allele_one, defences.copies_one): COMPROBAR en zh-CN, ja, ko, vi, id (solo _other) al integrar.
- ko · places · HECHO (3.453)
- ko · conditions 2 · lanzado (en paralelo a la 1)
- ja · places · HECHO (3.453; condados chinos salen 郡 y deberían ser 県)
- ja · conditions 1 · HECHO (2.600)
- ja · conditions 2 · HECHO (2.600)
- ja · conditions 3 · lanzado
- th · places · lanzado
✅ fi COMPLETO (conditions 7.771 con su sistema).
✅ pl COMPLETO (merge_parts.py pl → 7.771).
✅ de COMPLETO (merge_parts.py de → 7.771).
✅ ja COMPLETO (merge_parts.py ja → 7.771).
✅ hu COMPLETO (merge_parts.py hu → 7.771; fila 2587 completada a mano). OJO: hu.tsv parcial de plantillas sustituido.
- ar · conditions 2 · lanzado (en paralelo)
- ar · conditions 3 · lanzado
✅ ru COMPLETO (merge_parts.py ru → 7.771).
- he · interfaz+tablas+README HECHOS (4.510 cadenas; marcas RTL U+200E/F en algunos textos) · places lanzado ·
  conditions 1, 2 y 3 lanzados (ya no queda nada por lanzar salvo continuaciones)
- id · conditions 1 · HECHO; hi · conditions 1 · HECHO
✅ ko COMPLETO (merge_parts.py ko → 7.771).
✅ uk COMPLETO (build_cond.py → 7.771).
- th · places · HECHO; th · conditions 3 · lanzado
✅ id COMPLETO (merge_parts.py id → 7.771).
- hi · conditions 2 · HECHO; vi · conditions 2 · HECHO
- 🛑 vi al juntar: la parte 1 usa «típ» y la 2 «týp» para «type» → unificar a «típ» (sed en part2/part3) antes de merge.
- Encargo de integración listo: tools/translate/ENCARGO-INTEGRAR.md (lanzar con Opus cuando estén todos).
- 17-dic: faltan SOLO conditions de th, hi, vi, id, ar, he (todas las partes lanzadas) y places de ar, he (lanzados).
- ar · conditions 1 · lanzado
✅ zh-CN COMPLETO (merge_parts.py zh-CN → 7.771; la fila 275 era correcta: el inglés dice «squamous cell»).
- ru · places · HECHO (3.453; transliteración automática)
- vi · conditions 3 · lanzado
- hi · conditions 3 · lanzado
- ar · interfaz+tablas+README HECHOS (6 formas de plural) · places lanzado · conditions PENDIENTE
- id · conditions 3 · lanzado
✅ tr COMPLETO (merge_parts.py tr → 7.771; revisar populations/tr.json 280 vs 278).
- vi · conditions 2 · lanzado (en paralelo a la 1)
- vi · conditions 1 · lanzado
- zh-CN · conditions 2 · HECHO (2.600)
- id · conditions 2 · lanzado (en paralelo a la 1)
- id · places · HECHO (3.453)
- th · conditions 1 · lanzado
- th · conditions 2 · lanzado (en paralelo)
- vi · places · HECHO (3.453)
- id · conditions 1 · lanzado
- PENDIENTES de lanzar: th conditions 1-3; id conditions 2-3; vi conditions 1-3; ar places+conditions;
  he places+conditions (cuando acaben sus interfaces)
🛑 AL JUNTAR todas: en los VALORES, `%3B` → `;` (las partes no lo hacen igual).
- cs · places · hecho por el subagente de interfaz (por reglas; topónimos propios sin traducir)
- cs · conditions 1 · HECHO (2.600)
- cs · conditions 2 · HECHO (2.600)
- cs · conditions 3 · lanzado
- nl · places · hecho por el subagente de interfaz (motor aadr_places adaptado)
- nl · conditions · SU sistema: 13 tandas de 600 (cond_in_NN → cond_out_NN, build_cond.py). 00-02 hechas;
  03-07 HECHAS; 08-12 lanzadas (ese subagente ejecuta build_cond.py → conditions/nl.tsv).
- pl · places · hecho por el subagente de interfaz
- pl · conditions 1 · HECHO (2.600)
- pl · conditions 2 · HECHO (2.600)
- pl · conditions 3 · lanzado
- tr · places · hecho por el subagente de interfaz (OJO: populations/tr.json tiene 280, no 278: revisar al juntar)
- tr · conditions 1 · HECHO (2.600)
- tr · conditions 2 · HECHO (2.600)
- tr · conditions 3 · lanzado
- hu · places · hecho por el subagente de interfaz (por reglas, sin revisar)
- hu · conditions: hay hu.tsv PARCIAL (1.124 por plantilla, cond_hu.py); las partes lo aprovechan. Parte 1 HECHA (fila 2587 recortada: solo
  «Súlyos újszülöttkori enkefalopátia», faltan los otros dos nombres → arreglar al juntar). Parte 2 HECHA. Parte 3 lanzada.
- uk · places · HECHO (3.453; por reglas/transliteración, calidad desigual; scripts en tools/translate/uk/places/)
- uk · conditions · cont. 1 HECHA (hasta cond_08, 3.817/7.771); cont. 2 lanzada (cond_09 → final)
✅ sv COMPLETO (merge_parts.py sv → 7.771).
- zh-CN · conditions 2 · lanzado (en paralelo a la 1)
- uk · conditions · OJO: su subagente de interfaz dejó 1.157 de 7.771 hechos con su propio sistema
  (tools/translate/uk/in/cond_NN.txt → out/cond_NN.txt, build_cond.py; siguiente cond_03). Continuar con ESE sistema.
