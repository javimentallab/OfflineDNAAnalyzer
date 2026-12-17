# Hindi: revisión de seguridad fase 2 (CPIC y DPWG)

Revisadas las 348 filas de `revisar-fase2.tsv` (145 cpic, 203 dpwg): números, negaciones, multiplicadores/fracciones
(10 गुना, 50% तक / 50% घटाएँ, दोगुना, आधा...) y fuerza de la recomendación. Sin errores de número ni de multiplicador.

## Correcciones de seguridad
- cpic 538: «should guide use of …» estaba como imperativo («मार्गदर्शन करें»). Antes: «… अन्य प्रयोगशाला आँकड़े … उपयोग का मार्गदर्शन करें।» →
  después: «… आँकड़ों के आधार पर … उपयोग का निर्णय लिया जाना चाहिए।» (recomendación, no orden).
- dpwg 8, 21, 249, 250 y otras 8 filas (12 apariciones en total): «contraindicated» estaba como «प्रतिनिर्दिष्ट» (término ambiguo,
  que no transmite prohibición). Antes: «प्रतिनिर्दिष्ट है» → después: «वर्जित है» (la forma que ya usa cpic).

## Unificación del vocabulario de fenotipos (pedida expresamente)
Se toma la forma de `ui/src/i18n/locales/hi.json` (claves «Poor/Intermediate/Normal/Rapid/Ultrarapid Metabolizer»:
धीमा / मध्यम / सामान्य / तेज़ / अति-तेज़ मेटाबोलाइज़र), que es la que ve el usuario en la interfaz. ESTADO.md solo fija
«मेटाबोलाइज़र». Cambios en cpic/hi.tsv (70 filas):
- मंद → धीमा (40; también «मंद मेटाबॉलिज़्म» → «धीमा मेटाबॉलिज़्म» en las listas de fenotipo), गैर-मंद → गैर-धीमा (6)
- धीमे → धीमा (8, incl. गैर-धीमे)
- मध्यवर्ती → मध्यम (45)
- तीव्र मेटाबोलाइज़र → तेज़ मेटाबोलाइज़र (6)
- अति-तीव्र → अति-तेज़ (20)
Sin tocar «तीव्र» en sus otros sentidos (agudo: स्ट्रोक, सिंड्रोम, एनीमिया…). En dpwg no había más nombres de fenotipo que
«सामान्य मेटाबोलाइज़र» (3); su «मध्यम» es «moderado» (inhibidores), no fenotipo, y se deja.
Nota: la ayuda de la UI (`help.metabolizer`) usa «मध्यवर्ती» y «धीमे» en prosa; no se ha tocado (fuera de alcance).

## Segunda pasada: lectura manual de las 348 filas, una a una y enteras
Leídas íntegras (inglés y hindi) las 348 filas de `revisar-fase2.tsv` (regenerado tras los cambios anteriores), incluidas las que
los filtros no marcaron. Se comprobaron también fuerza («should»/«may»/«consider»/«avoid»), «very low»/«greatly»/«strongly»,
verbos, negaciones, fracciones y términos como «bruising» (aquí «नील पड़ना», correcto). Solo apareció un fallo más:
- dpwg 415: se perdió el verbo y el corte de frase entre «…desmethylclomipramine lower than 200 ng/mL» y «For obsessive compulsive
  disorder…» (en el inglés ya faltaba el espacio). Antes: «…200 ng/mL से कमऑब्सेसिव कम्पल्सिव…» → después: «…200 ng/mL से कम हो। ऑब्सेसिव कम्पल्सिव…».
Sin cambios de sentido en el resto (p. ej. «A very low risk of severe toxicity is increased» en dpwg 70-72 está bien traducido).
