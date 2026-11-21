## Arreglos del 21-nov-2026 (tarde): antes y después

Se volvieron a pasar Salud, Fármacos, Rasgos y Haplogrupos con los 84 ficheros y los 6 con imputación (el resto de apartados no cambia con estos arreglos y se queda como estaba). Los fallos 1 a 3 y los sospechosos 4 a 6 quedan resueltos; en «Hallazgos automáticos» ya no sale ningún FALLO.

**1, 2 y 4. VCF hecho a partir de un chip.** El programa daba por hecho que en cualquier VCF lo que falta es igual a la referencia. Ahora, al leer el fichero, `Genome::sparse` dice si el VCF lista solo las diferencias (gVCF con bloques de referencia, o casi ningún registro `0/0`: genoma completo o exoma) o todas las posiciones leídas (más del 10 % de `0/0`: un chip pasado a VCF). Solo en el primer caso se rellena con la referencia: la mitocondria con la rCRS (Haplogrupos), el ABO y los SNP y la inserción de MC1R de Rasgos, y el aviso de Salud y del resumen. Los VCF del banco tienen un 60-75 % de `0/0`: salen densos (antes: «sparse» sí; ahora, no).

| Muestra | mt 23andMe | mt VCF antes | mt vcf37 ahora | mt vcf38 ahora |
|---|---|---|---|---|
| HG00096 | H | H2a2 | H | H |
| NA12878 | H13 | H2a2 | H13 | H13 |
| HG01500 | H | H2a2 | H | H |
| NA18488 | L3'4 | H2a2 | L3'4 | L3'4 |
| NA19020 | L3e2a | H2a2 | L3e2a | L3e2a |
| HG02923 | L3 | H2a2 | L3 | L3 |
| HG01565 | A | H2a2 | A | A |
| NA19648 | H | H2a2 | H | H |
| NA18530 | D5a2a1 | H2a2 | D5a2a1 | D5a2a1 |
| NA18939 | A5a | H2a2 | A5a | A5a |
| NA20845 | M5a2a | H2a2 | M5a2a | M5a2a |
| HG03007 | L3'4 | H2a2 | L3'4 | L3'4 |

ABO (Salud; Rasgos da lo mismo), piel y P1 (Rasgos) con el VCF: ahora iguales a 23andMe en las 12 personas y en los dos VCF.

| Muestra | ABO 23andMe | ABO VCF antes | ABO vcf37 / vcf38 ahora | piel VCF antes → ahora | P1 VCF antes → ahora |
|---|---|---|---|---|---|
| HG00096 | B (poco fiable) | O (dudoso) | B (poco fiable) | pale → bloqueado | p1 → sin dato |
| NA12878 | A | O | A | pale → bloqueado | p1 → sin dato |
| HG01500 | O | O | O | intermediate → bloqueado | p1 → sin dato |
| NA18488 | A | O | A | intermediate_darker → bloqueado | p1 → sin dato |
| NA19020 | B | O | B | intermediate_darker → bloqueado | p1 → sin dato |
| HG02923 | AB | O | AB | intermediate_darker → bloqueado | p1 → sin dato |
| HG01565 | O | O | O | intermediate → bloqueado | p1 → sin dato |
| NA19648 | O | O | O | intermediate_lighter → bloqueado | p1 → sin dato |
| NA18530 | B | O | B | dark → bloqueado | p1 → sin dato |
| NA18939 | B | O | B | intermediate → bloqueado | p1 → sin dato |
| NA20845 | O | O | O | intermediate → bloqueado | p1 → sin dato |
| HG03007 | O | O | O | dark → bloqueado | p1 → sin dato |

(«Bloqueado» y «sin dato»: como en el chip, al que le faltan 7 posiciones de HIrisPlex-S y rs5751348.) Además, el ABO ya no acepta un recuento de O que no deja sitio al B leído (dos copias de la deleción y un B): se marca `incoherent`, se da por bueno el B (una base corriente; la deleción es un indel, una etiqueta o una referencia supuesta) y baja a Poco fiable, con su texto en `blood.reason.incoherent`. Con los ficheros del banco no llega a pasar: con el VCF denso el ABO sale por la etiqueta rs505922, como en el chip.

**3. Textos.** Faltaban `traits.base.blood_groups` y `base_name.blood_groups` (y `base_name.hirisplex_s` / `base_name.traits_table`): la pestaña de Rasgos ya usaba `blood.base`, pero «Novedades del análisis» (`AnalysisChanges`) enseñaba el id en bruto. El `check-i18n` solo comparaba idiomas con el inglés, así que no podía ver una clave que falta en todos; ahora comprueba también que cada tabla propia que los análisis dan en `bases_used` (en el código de Rust) tiene `base_name.<id>`. Con el `en.json` anterior da 3 problemas; con el nuevo, ninguno.

**5. Marcadores clásicos por posición.** Se buscan por rsid y, si el fichero no lo nombra así, en su posición (GRCh37 o GRCh38, según el fichero) con alelos que encajen; solo lo leído, no lo deducido por imputación (estos resultados no tienen marca de «deducido»). Las posiciones se comprobaron con las tablas de ClinVar del programa y, las dos etiquetas de HLA, con el GWAS Catalog y un 23andMe. F2 G20210A (`i3002432`) pasa de «no analizado» a «none» en las 12 personas y en los 7 formatos (todos llevan ese código). Las lecturas de Fármacos que solo conocían el rsid (ClinPGx, DPWG y la tabla de la FDA) lo buscan ahora también en su posición de ClinVar del ensamblaje del fichero, solo en líneas sin rsid (los códigos `i…` de 23andMe y los VCF sin identificadores); en el chip del banco eso recupera F2, CFTR rs1800111, CYP2D6 rs3892097, UGT1A1 rs34993780 y rs35350960 y MT-RNR1 m.1555A>G (rs267606617, también en la tabla de la FDA). ClinPGx: 13 anotaciones más por persona (HG00096: 3143 → 3156). CPIC, los grupos sanguíneos, los rasgos y el GWAS Catalog ya buscaban por posición.

**6. GRCh38.** Las frecuencias de gnomAD y 1000 Genomes (tablas en GRCh37) se buscan ahora también para ClinVar GRCh38, en la posición movida con `liftover_grch38` (en Salud, Fármacos y los cambios de ClinVar de Extras), y con los alelos al revés donde GRCh38 cambió la base de referencia (así DPYD c.85T>C sale con la frecuencia de gnomAD). Vuelven los dos de TAS2R38 (ClinVar les daba una frecuencia de 0,50, que los quitaba por «la referencia es el alelo raro»; 1000 Genomes, menos de 0,5).

| Muestra | Fármacos 23andMe | Fármacos vcf38 antes → ahora | Salud 23andMe | Salud vcf38 antes → ahora | sin frecuencia vcf38 antes → ahora |
|---|---|---|---|---|---|
| HG00096 | 43 | 39 → 41 | 81 | 82 → 81 | 7 → 0 |
| NA12878 | 46 | 41 → 43 | 98 | 97 → 98 | 7 → 0 |
| HG01500 | 36 | 30 → 33 | 83 | 82 → 83 | 6 → 0 |
| NA18488 | 29 | 24 → 27 | 67 | 66 → 67 | 4 → 1 |
| NA19020 | 26 | 21 → 24 | 89 | 87 → 89 | 5 → 1 |
| HG02923 | 19 | 18 → 20 | 84 | 82 → 84 | 8 → 1 |
| HG01565 | 32 | 26 → 29 | 86 | 89 → 86 | 6 → 1 |
| NA19648 | 33 | 27 → 30 | 81 | 82 → 81 | 7 → 0 |
| NA18530 | 21 | 15 → 18 | 94 | 95 → 94 | 8 → 1 |
| NA18939 | 34 | 32 → 34 | 73 | 73 → 73 | 4 → 1 |
| NA20845 | 28 | 29 → 29 | 91 | 94 → 91 | 9 → 1 |
| HG03007 | 23 | 23 → 24 | 84 | 86 → 84 | 10 → 1 |

Salud con GRCh38 da ya lo mismo que 23andMe en las 12 personas. Lo que queda sin frecuencia es una posición mitocondrial (m.73A>G), que no tiene frecuencia en ninguna de las dos tablas. La diferencia que queda en Fármacos (los SOSPECHOSOS de «Hallazgos automáticos») es de la fuente: ClinVar no da los mismos registros en sus dos VCF (39 solo en GRCh38, entre ellos DPYD c.85T>C rs1801265, CYP3A5 rs776746 y el de respuesta a fármacos de F5 rs6025; 24 solo en GRCh37, casi todos de CYP2D6 sin rsid). Con GRCh37 salen tres de CYP2D6 que GRCh38 no tiene, y con GRCh38, DPYD c.85T>C. Las llamadas de CPIC de esos genes salen igual en los dos.

**Sin tocar:** el 7 (diferencia de datos), el 8 (ningún apartado busca 1000 Genomes por rsid), el 9, el 10 y el 11.

## Resumen y causas probables (análisis a mano, 21-nov-2026)

Lo que sale bien con las 12 personas y los 7 formatos:

- **Lectura**: los 84 ficheros se abren con el formato, el ensamblaje (GRCh37 y GRCh38) y el sexo correctos, sin líneas perdidas, y leen exactamente los genotipos de 1000 Genomes (prueba `ficheros_iguales_a_1000_genomes`).
- **Ascendencia**: en las cinco referencias (1000 Genomes, HGDP, SGDP, AADR Human Origins y Estonian Biocentre) el continente principal es el de la persona, salvo NA19648 (MXL, ver 10); en la pestaña 1000 Genomes sale primero su propia población (ojo: la persona está dentro de esa referencia, y también en AADR HO y Estonian Biocentre, ver «Lo que no se puede comprobar»). Con VCF GRCh38 las proporciones cambian como mucho un punto.
- **Imputación** (23andMe de HG00096, NA18488, HG01565, NA19648, NA18530 y HG03007): sin errores; no cambia ningún haplogrupo, continente ni grupo sanguíneo, y añade hallazgos en Salud y Fármacos (HG00096: 43 → 55 en Fármacos), como se espera.
- **Haplogrupos en chips**: el Y de los 7 hombres casa con Poznik et al. 2016 (igual o más general que su rama de YFull) y la mitocondria con la secuencia completa de 1000 Genomes (igual o más general; NA18530, más concreta, ver 7), en 23andMe, AncestryDNA, MyHeritage y LivingDNA. Mujeres: Y «female». FamilyTreeDNA (sin Y ni MT) no se inventa nada.
- **Grupos sanguíneos** de Rasgos: cada lectura coincide con el genotipo de 1000 Genomes y cada fenotipo de par antitético (Fy, K/k, Kp, Js, Jk, S/s, E/e, Lu, Di, Yt, Do, Co) es el que da ese genotipo; el Duffy nulo sale en los africanos.
- **Sin errores ni pánicos** en ningún apartado, formato ni persona.

### FALLOS

1. **(ARREGLADO el 21-nov, ver arriba)** **Haplogrupos — VCF: la mitocondria sale H2a2 (la rCRS) en las 12 personas**, en `vcf37` y `vcf38`, sea cual sea su haplogrupo (L3, M, A, D, H…). Causa: `dna-haplo/src/lib.rs` (`analyse`), «A VCF lists only the differences from the reference»: en un VCF rellena con la rCRS todas las posiciones del árbol que no trae. Un VCF que viene de un chip (o de una conversión de un chip, o de un VCF de exoma) solo trae las posiciones leídas, también las que son referencia (`GT 0`), así que las ~3.500 posiciones del árbol que no tiene se toman como rCRS y arrastran a todos hacia H2a2. Arreglo probable: rellenar con la rCRS solo si el VCF no trae registros de referencia (o si trae muchas más posiciones mitocondriales que un chip).
2. **(ARREGLADO el 21-nov, ver arriba)** **Salud / Rasgos — VCF: ABO «O» con el alelo B leído** (y Rasgos igual, es el mismo cálculo): en `vcf37`/`vcf38` sale O en HG00096, NA19020, NA18530, NA18939, HG02923 (que en 23andMe da B o AB), con rs8176746 T (alelo B) leído. Causa: `dna-health/src/abo.rs` (`assumed_reference`): sin rs8176719 en un VCF se toma la referencia, y la de GRCh37/38 es la deleción O, así que cuenta dos copias de O y además no cuadra con el B leído. Mismo origen que el fallo 1 (VCF = «lo que falta es referencia») y, aparte, falta comprobar la coherencia: dos copias de la deleción y un alelo B a la vez no puede ser.
3. **(ARREGLADO el 21-nov, ver arriba)** **Rasgos — clave de traducción que falta: `traits.base.blood_groups`** (ni `base_name.blood_groups`) en `en.json` y `es.json`: Rasgos devuelve `blood_groups` en `bases_used` (la tabla de grupos sanguíneos) y la interfaz enseñaría la clave en bruto donde lista las bases usadas. `hirisplex_s` y `traits_table` sí la tienen.

(Más abajo, «Hallazgos automáticos», con cada persona y formato.)

### SOSPECHOSOS (mirar)

4. **(ARREGLADO el 21-nov, ver arriba)** **Rasgos — VCF: color de piel y P1 «leídos» donde el chip no los tiene.** Con el mismo genotipo, 23andMe bloquea el modelo de piel (faltan 7 posiciones de HIrisPlex-S) y el VCF da «pale» o «intermediate»; P1 sale en VCF y falta en los chips. Causa: `dna-traits/src/snp.rs` (línea ~116) toma la referencia en lo que un VCF no trae; mismo origen que los fallos 1 y 2. Para un VCF de genoma completo vale; para uno de chip, inventa genotipos.
5. **(ARREGLADO el 21-nov, ver arriba)** **Salud — los marcadores clásicos solo se buscan por rsid** (`dna-health/src/classic.rs`, `g.by_rsid`): el chip de 23andMe del banco (el de Manu Sporny) trae F2 G20210A como `i3002432` en 11:46761055 y sale «no analizado». Los 23andMe v2/v3 dan muchas posiciones clínicas con identificadores internos `i…`; convendría buscar también por posición (como hace `findings.rs`). (APOE sí falta de verdad en ese chip: no tiene rs429358.)
6. **(ARREGLADO el 21-nov, ver arriba)** **Fármacos y Salud — con un fichero GRCh38 cambian los hallazgos de ClinVar** (HG00096: 39 en vez de 43 en Fármacos; Salud ±1-2). Con GRCh38 las frecuencias ya no salen de 1000 Genomes ni de gnomAD (tablas en GRCh37 buscadas por posición) sino solo de ClinVar, o de ninguna (`frequency_source` nulo), y desaparecen los dos de TAS2R38 (rs713598, rs10246939) aunque posición y alelos coinciden con `clinvar_grch38`. Probable: algún filtro por frecuencia que en GRCh38 no tiene dato. Al revés, DPYD c.85T>C (rs1801265, revisado por panel de expertos) solo sale en GRCh38: `clinvar_grch37` no lo tiene (tampoco el VCF GRCh37 de ClinVar de `testdata`; parece cosa de la fuente). La llamada de CPIC de DPYD sí sale en ambos.
7. **Haplogrupos — NA18530: la mitocondria con el chip (D5a2a1) es más concreta que con la secuencia completa (D5a).** Las dos fuentes de 1000 Genomes no son idénticas (VCF «callmom» de la fase 3 frente a las secuencias revisadas por Rodriguez-Flores y Cerezo 2016 de `kg_haplogroups`). Probablemente diferencia de datos, no del programa.
8. **La tabla `thousand_genomes` instalada no tiene los rsid** (el texto de todos los registros está vacío). El banco tuvo que situar el chip por posición. Si algún apartado busca frecuencias de 1000 Genomes por rsid, no encontrará nada (con chips las posiciones están, así que puede no notarse).
9. **Poblaciones antiguas — el modelo «americas» sale con p≈0,9 y fiabilidad buena en europeos y africanos** (HG00096, HG02923…): el modelo de América tiene entre sus fuentes poblaciones europeas y africanas, así que encaja con cualquiera que sea 100 % una de ellas. La interfaz enseña el modelo de la región de la persona; si alguna vista ordena por p, el primero sería engañoso.

10. **Ascendencia — NA19648 (mexicana, MXL) sale casi toda europea** (1000 Genomes: Iberia 47 %, Italia 24 %, NO de Europa 18 %, nativa americana 7 %; población más parecida IBS). Las cinco referencias, tres de ellas independientes de 1000 Genomes, dicen lo mismo, y con imputación también: lo más probable es que esa persona sea así (los MXL van de casi todo europeo a casi todo americano). No parece un fallo; se deja como aviso porque el banco esperaba América.
11. **Extras — NA19648: consanguinidad estimada `first_cousins_once_removed` (141 Mb en ROH)**. Las poblaciones americanas tienen más ROH por su historia (cuellos de botella), y el programa no tiene en cuenta la población de la persona para juzgarlo; no se puede comprobar con 1000 Genomes.

### Lo que no se puede comprobar aquí

- Las personas están dentro de las referencias de 1000 Genomes (panel de imputación, pestaña 1000 Genomes de Ascendencia, frecuencias de Riesgo poligénico) y del AADR Human Origins y la base del Estonian Biocentre (que incluyen muestras de 1000 Genomes: sale `GBR@GB`, `ESN@NG_esan`, `CHB@CN_north`): esas pestañas aciertan en parte por eso, y la imputación es mejor de lo que sería con una persona de fuera. HGDP y SGDP no las contienen y también aciertan el continente.
- Las posiciones autosómicas raras (frecuencia < 0,5 %, fuera del panel de imputación) se escribieron como referencia: un hallazgo raro real de la persona no aparecería.
- Del X solo hay 1.116 posiciones (13 tramos bajados por rangos, entre ellos G6PD); en un chip real hay unas 17.000.
- El VCF GRCh38 lleva el alelo de referencia de GRCh37 movido con la cadena UCSC; en las pocas posiciones donde GRCh38 cambió la base de referencia el fichero no cuadra con GRCh38.
