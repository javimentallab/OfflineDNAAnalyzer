# Cola de la fase 2 reducida (CPIC + DPWG), 17-dic

📍 ESTADO 17-dic: ✅ LOS 24 JUNTADOS, ✅ LOS 24 REVISADOS (348 filas/idioma con palabras de riesgo; cada uno deja
<c>/REVISION-fase2.md). ✅ Brazos de idioma en cpic.rs, clinpgx.rs y dpwg.rs + prueba en drugs.rs (todos los idiomas
traducen). Tablas validadas (validar: 48/48 sin problemas). Correcciones: pt 127, ko 130, nl 122, fr 103, he 80, hu 58,
it 47, tr 13 («bruising»→«pudrirse»), fi 11, ru 9, da 7, th 7, uk 6+7, ar 6, de 3 («very low» perdido), ja 3, hi 3+12
(«contraindicated» mal) +fenotipos, nb 2+1, id 2, pl 1, sv 1, zh-CN 0, vi 0, cs 0.
🛑 PENDIENTE propuesto al usuario: 2.ª pasada sobre las ~1.046 filas/idioma que NO estaban en la lista (fallos de
vocabulario tipo «bruising» no los caza el filtro). Castellano usa «debe» para «should» (como la EMA); pt/fr/it pasaron
a condicional: recomendado dejarlo así.
REVISORES (ENCARGO-REVISOR-FASE2.md; listas con fase2_revisar.py <c>, 348 filas/idioma) lanzados: pt fr de it nl pl ru
uk zh-CN ja ko th hi nb sv da fi. PENDIENTES de revisor: cs hu tr vi id ar he (hu: «kell»→«kellene» en dpwg).
Al acabar todo: brazos de idioma en cpic.rs, clinpgx.rs (cpic) y dpwg.rs; cargo test; probar; commit.

72 tareas = 24 idiomas × (cpic1, cpic2, dpwg). Encargo: ENCARGO-FASE2.md. Al acabar cada idioma: juntar
cpic_part1+2 → crates/dna-health/data/cpic/<c>.tsv y copiar dpwg.tsv → crates/dna-health/data/dpwg/<c>.tsv;
al final, añadir los brazos de idioma en cpic.rs, clinpgx.rs (cpic) y dpwg.rs, y probar.

Lanzadas (tanda 1, 20): pt cpic1 cpic2 dpwg · fr ×3 · de ×3 · it ×3 · nl ×3 · pl ×3 · ru cpic1 cpic2
Pendientes: ru dpwg · uk · zh-CN · ja · ko · th · hi · nb · sv · da · fi · cs · hu · tr · vi · id · ar · he (×3)
Hechas: pt cpic2 · fr cpic2 · it cpic2 · de cpic2 · ru cpic2 · nl cpic2.
Lanzados después: uk cpic2, uk dpwg, zh-CN cpic1, zh-CN cpic2, zh-CN dpwg, ja cpic1, ja cpic2, ja dpwg.
Hechas también: pl cpic2 · pt cpic1 · fr cpic1 · ru cpic1 · zh-CN cpic2 · uk cpic2.
Lanzados: ko cpic1, ko cpic2.
- it cpic1 HECHA, pero tradujo «should» como «deve» (obligación) → pedido al mismo subagente que lo corrija en
  it cpic1 y cpic2. Encargo actualizado con la regla. 🛑 AL FINAL: un subagente revisor que mire en TODOS los
  idiomas las filas con «should» frente a «must» (las hechas antes de la regla: pt, fr, de, ru, nl, pl, zh-CN, uk).
  Y en nl: «pharmacist» → «ziekenhuisapotheker» (añade «de hospital»): corregir a «apotheker».
- nl cpic1 HECHA · ko dpwg lanzada.
✅ JUNTADOS en crates (tools/translate/merge_fase2.py <c>): pt, nl, it (it cpic: should corregido, 61+18 filas;
  su dpwg es de antes de la regla → revisor).
- hi cpic2 lanzado · de dpwg HECHA (falta de cpic1) · hi dpwg lanzado.
✅ fr JUNTADO. nb cpic1 lanzado.
✅ pl JUNTADO. zh-CN cpic1 y ja cpic2 HECHAS. Lanzados: nb cpic2, nb dpwg, sv cpic1.
✅ de JUNTADO. Fila 376 = «Reduce starting dose by 10-fold» = bajar a la décima parte: «auf ein Zehntel» (de, antes),
  «um das 10-Fache verringern» (de, ahora) y «kymmenesosaan» (fi) son TODAS correctas; no era un error (falsa
  alarma mía). El revisor aun así mira «fold/half/reduce by/to». sv cpic2 lanzado.
✅ cs JUNTADO. id cpic2 HECHA.
✅ hu JUNTADO. 🛑 hu dpwg traduce «should» como «kell» (= obligación): el revisor debe pasarlo a «kellene/javasolt».
✅ fi JUNTADO. id cpic1 HECHA (id falta dpwg).
✅ tr JUNTADO. he cpic2 HECHA (he falta cpic1, dpwg). Quedan en marcha: vi dpwg, id dpwg, ar cpic1, ar dpwg, he cpic1, he dpwg.
- vi cpic1 HECHA (vi falta dpwg) · ar cpic2 HECHA (ar falta cpic1, dpwg).
- fi cpic1 HECHA (fi falta dpwg; «metaboloija» vs fase 1 → revisor).
- ko cpic2 HECHA, pero usa imperativo formal «~하십시오» en las recomendaciones → revisor: «should/consider» no
  pueden quedar como orden (usar «~하는 것이 좋습니다/권장됩니다», «~을 고려하십시오» solo para «consider»). sv dpwg lanzado.
✅ ru JUNTADO. uk cpic1 HECHA (falta uk dpwg). Lanzados: da cpic1, da cpic2.
✅ uk JUNTADO. da dpwg lanzado.
✅ zh-CN JUNTADO. fi cpic1 lanzado.
- hi cpic2 HECHA · ja cpic1 HECHA (ja falta dpwg) · Lanzados fi cpic2, fi dpwg.
- sv cpic2 HECHA · cs cpic1 lanzado.
✅ ja JUNTADO. cs dpwg lanzado.
- da cpic2 HECHA · hu cpic1 lanzado.
- ko cpic1 HECHA (ko falta dpwg) · hu cpic2 lanzado.
- nb cpic1 HECHA: usa «omsetter» y nb cpic2 «metabolisator» → 🛑 unificar al juntar nb (revisor). tr cpic1 lanzado.
✅ ko JUNTADO (ko cpic2 con imperativo → revisor). tr cpic2 lanzado.
✅ nb JUNTADO (unificado metabolisator→omsetter en cpic2, 40 casos; «gulrot (goldenseal)» → «hydrastis (goldenseal)»).
- cs cpic2 HECHA · vi cpic2, vi dpwg lanzados.
- hi cpic1 HECHA: fenotipos «मंद/मध्यवर्ती/तीव्र/अति-तीव्र» frente a cpic2 «धीमे/मध्यम/तेज़/अति-तेज़» → 🛑 unificar (revisor).
  id cpic1 lanzado.
✅ da JUNTADO (metaboliserer→omsætter, 40). ✅ hi JUNTADO (fenotipos sin unificar → revisor). th cpic1 HECHA.
- Lanzados: id dpwg, ar dpwg, he cpic1. tr cpic2 HECHA · he cpic2 lanzado · he dpwg lanzado → TODO LANZADO.
✅ th JUNTADO (fármacos: transliterados en cpic, latinos en dpwg → revisor decide/unifica). cs cpic1 HECHA (cs falta dpwg).
✅ sv JUNTADO (goldenseal en inglés). da cpic1 HECHA: «omsætter» vs da cpic2 «metaboliserer» → 🛑 unificar al
  juntar da (metaboliserer→omsætter, -ere→-ere, -eren→-eren, -erne→-erne). Lanzados id cpic2, ar cpic1.
- sv cpic1 HECHA (sv falta dpwg) · fi cpic2 HECHA (fi falta cpic1, dpwg) · Lanzados tr dpwg, vi cpic1.
- th cpic2 HECHA · hu dpwg lanzado. Pendientes: tr · vi · id · ar · he (×3)
- nb cpic2 HECHA (fenotipos «langsom/intermediær/rask metabolisator»: unificar con nb cpic1 al juntar) · cs cpic2 lanzado.
- Pendientes: fi · cs · hu · tr · vi · id · ar · he (×3)
- (línea antigua) Pendientes: da · fi · cs · hu · tr · vi · id · ar · he (×3)
- it dpwg HECHA (falta que el subagente corrija should en cpic1/2) · pl cpic1 HECHA (falta pl dpwg)
- Lanzados: th cpic1, th cpic2, th dpwg, hi cpic1.
- Pendientes: hi cpic2 dpwg · nb · sv · da · fi · cs · hu · tr · vi · id · ar · he (×3)
Retomados con SendMessage (tras el límite): los 18 cortados de la tanda 1. Lanzados además: ru dpwg, uk cpic1.
Pendientes ahora: uk cpic2 dpwg · zh-CN · ja · ko · th · hi · nb · sv · da · fi · cs · hu · tr · vi · id · ar · he (×3)
🛑 17-dic ~03:05 LÍMITE DE USO: al retomar, mirar qué cpic_part*/dpwg.tsv existen en tools/translate/<c>/ (y sus
ESTADO-fase2-*.md), retomar con SendMessage los cortados o relanzar desde su ESTADO, y seguir con los pendientes.

## 2.ª pasada (17-dic, él: «continúa y continúa con los subagentes»)
Encargo `ENCARGO-REVISOR-RESTO.md`; listas `fase2_resto.py <c>` → `<c>/resto-fase2-1.tsv` y `-2.tsv` (filas fuera de
la 1.ª revisión, ~185 KB por mitad). Registro en `<c>/REVISION-resto-<N>.md`. 48 tareas (24 idiomas × 2 mitades).
Lanzados (20): pt fr de it nl pl ru uk zh-CN ja ×2.
Pendientes: ko th hi nb sv da fi cs hu tr vi id ar he (×2).
Al acabar: validar_fase2 (scratchpad) o merge-check, cargo test -p dna-health --target-dir target/integrar, probar, commit (con su sí).
- 2.ª pasada: hechos pt fr de it nl pl ru uk zh-CN ja ko (+ th1). Lanzados: th2 hi nb sv da fi cs hu tr (×2), vi ×2, id1.
  Pendientes: id2, ar ×2, he ×2. Regla 5 («Avoid» rebajado) añadida DESPUÉS de los 11 primeros → pasar luego un
  revisor solo de filas con «avoid» en pt fr it nl pl ru uk zh-CN ja ko (de ya corregido a mano, cpic 465-468).
  Sesión principal corrigió: de cpic 465-468 (Avoid), zh-CN cpic 619-620 (amifampridina), uk dpwg eliglustat (5 filas).
✅ 2.ª pasada TERMINADA (48 mitades) + repaso de «avoid» en los 10 primeros (1 arreglo, ko dpwg 58). Correcciones de
la 2.ª pasada sobre todo nombres de fármaco y términos (hi contraindicación/cáncer, th apetito, he latencia/succinilcolina,
zh amifampridina, fi «insuficiencia cardíaca»); sentido invertido en cs cpic 155 (aminoglucósidos). Tablas 48/48 OK,
cargo test dna-health OK. Siguiente: probar en la app (CDP) y commit con su sí.
