# Banco de pruebas con genomas públicos de 1000 Genomes

Informe generado por `cargo run -p dna-testbench -- report` (crate `crates/dna-testbench`). Cómo se rehace todo: ver «Cómo se pasa» al final.

## Resumen y causas probables (análisis a mano, 21-nov-2026)

Lo que sale bien con las 12 personas y los 7 formatos:

- **Lectura**: los 84 ficheros se abren con el formato, el ensamblaje (GRCh37 y GRCh38) y el sexo correctos, sin líneas perdidas, y leen exactamente los genotipos de 1000 Genomes (prueba `ficheros_iguales_a_1000_genomes`).
- **Ascendencia**: en las cinco referencias (1000 Genomes, HGDP, SGDP, AADR Human Origins y Estonian Biocentre) el continente principal es el de la persona, salvo NA19648 (MXL, ver 10); en la pestaña 1000 Genomes sale primero su propia población (ojo: la persona está dentro de esa referencia, y también en AADR HO y Estonian Biocentre, ver «Lo que no se puede comprobar»). Con VCF GRCh38 las proporciones cambian como mucho un punto.
- **Imputación** (23andMe de HG00096, NA18488, HG01565, NA19648, NA18530 y HG03007): sin errores; no cambia ningún haplogrupo, continente ni grupo sanguíneo, y añade hallazgos en Salud y Fármacos (HG00096: 43 → 55 en Fármacos), como se espera.
- **Haplogrupos en chips**: el Y de los 7 hombres casa con Poznik et al. 2016 (igual o más general que su rama de YFull) y la mitocondria con la secuencia completa de 1000 Genomes (igual o más general; NA18530, más concreta, ver 7), en 23andMe, AncestryDNA, MyHeritage y LivingDNA. Mujeres: Y «female». FamilyTreeDNA (sin Y ni MT) no se inventa nada.
- **Grupos sanguíneos** de Rasgos: cada lectura coincide con el genotipo de 1000 Genomes y cada fenotipo de par antitético (Fy, K/k, Kp, Js, Jk, S/s, E/e, Lu, Di, Yt, Do, Co) es el que da ese genotipo; el Duffy nulo sale en los africanos.
- **Sin errores ni pánicos** en ningún apartado, formato ni persona.

### FALLOS

1. **Haplogrupos — VCF: la mitocondria sale H2a2 (la rCRS) en las 12 personas**, en `vcf37` y `vcf38`, sea cual sea su haplogrupo (L3, M, A, D, H…). Causa: `dna-haplo/src/lib.rs` (`analyse`), «A VCF lists only the differences from the reference»: en un VCF rellena con la rCRS todas las posiciones del árbol que no trae. Un VCF que viene de un chip (o de una conversión de un chip, o de un VCF de exoma) solo trae las posiciones leídas, también las que son referencia (`GT 0`), así que las ~3.500 posiciones del árbol que no tiene se toman como rCRS y arrastran a todos hacia H2a2. Arreglo probable: rellenar con la rCRS solo si el VCF no trae registros de referencia (o si trae muchas más posiciones mitocondriales que un chip).
2. **Salud / Rasgos — VCF: ABO «O» con el alelo B leído** (y Rasgos igual, es el mismo cálculo): en `vcf37`/`vcf38` sale O en HG00096, NA19020, NA18530, NA18939, HG02923 (que en 23andMe da B o AB), con rs8176746 T (alelo B) leído. Causa: `dna-health/src/abo.rs` (`assumed_reference`): sin rs8176719 en un VCF se toma la referencia, y la de GRCh37/38 es la deleción O, así que cuenta dos copias de O y además no cuadra con el B leído. Mismo origen que el fallo 1 (VCF = «lo que falta es referencia») y, aparte, falta comprobar la coherencia: dos copias de la deleción y un alelo B a la vez no puede ser.
3. **Rasgos — clave de traducción que falta: `traits.base.blood_groups`** (ni `base_name.blood_groups`) en `en.json` y `es.json`: Rasgos devuelve `blood_groups` en `bases_used` (la tabla de grupos sanguíneos) y la interfaz enseñaría la clave en bruto donde lista las bases usadas. `hirisplex_s` y `traits_table` sí la tienen.

(Más abajo, «Hallazgos automáticos», con cada persona y formato.)

### SOSPECHOSOS (mirar)

4. **Rasgos — VCF: color de piel y P1 «leídos» donde el chip no los tiene.** Con el mismo genotipo, 23andMe bloquea el modelo de piel (faltan 7 posiciones de HIrisPlex-S) y el VCF da «pale» o «intermediate»; P1 sale en VCF y falta en los chips. Causa: `dna-traits/src/snp.rs` (línea ~116) toma la referencia en lo que un VCF no trae; mismo origen que los fallos 1 y 2. Para un VCF de genoma completo vale; para uno de chip, inventa genotipos.
5. **Salud — los marcadores clásicos solo se buscan por rsid** (`dna-health/src/classic.rs`, `g.by_rsid`): el chip de 23andMe del banco (el de Manu Sporny) trae F2 G20210A como `i3002432` en 11:46761055 y sale «no analizado». Los 23andMe v2/v3 dan muchas posiciones clínicas con identificadores internos `i…`; convendría buscar también por posición (como hace `findings.rs`). (APOE sí falta de verdad en ese chip: no tiene rs429358.)
6. **Fármacos y Salud — con un fichero GRCh38 cambian los hallazgos de ClinVar** (HG00096: 39 en vez de 43 en Fármacos; Salud ±1-2). Con GRCh38 las frecuencias ya no salen de 1000 Genomes ni de gnomAD (tablas en GRCh37 buscadas por posición) sino solo de ClinVar, o de ninguna (`frequency_source` nulo), y desaparecen los dos de TAS2R38 (rs713598, rs10246939) aunque posición y alelos coinciden con `clinvar_grch38`. Probable: algún filtro por frecuencia que en GRCh38 no tiene dato. Al revés, DPYD c.85T>C (rs1801265, revisado por panel de expertos) solo sale en GRCh38: `clinvar_grch37` no lo tiene (tampoco el VCF GRCh37 de ClinVar de `testdata`; parece cosa de la fuente). La llamada de CPIC de DPYD sí sale en ambos.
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


## Personas

12 personas de la fase 3 de 1000 Genomes (datos de acceso abierto), de las cinco superpoblaciones. Esperado: sexo de la lista de muestras de 1000 Genomes; Y, las llamadas de Poznik et al. 2016 (y la rama de YFull de ese SNP); mitocondria, la secuencia completa de 1000 Genomes (base `kg_haplogroups`) clasificada con PhyloTree por el propio programa.

| Muestra | Población | Superpob. | Sexo | Y (Poznik 2016) | Rama YFull | mt (secuencia completa) |
|---|---|---|---|---|---|---|
| HG00096 | GBR | EUR | hombre | R1b1a2a1a2c1k (L1335) | R-L1335 | H16a1 |
| NA12878 | CEU | EUR | mujer | —  | — | H13a1a1a |
| HG01500 | IBS | EUR | hombre | R1b1a2a1a2c1f2 (Z2534) | R-Z2534 | H3c |
| NA18488 | YRI | AFR | mujer | —  | — | L3e2b8 |
| NA19020 | LWK | AFR | hombre | E1b1a1a1g1 (P277) | E-M4254 | L3e2a |
| HG02923 | ESN | AFR | hombre | E1b1a1a1g1 (P277) | E-M4254 | L3f1b1a |
| HG01565 | PEL | AMR | hombre | Q1a2a1a1 (M3) | Q-M3 | A2 |
| NA19648 | MXL | AMR | mujer | —  | — | H1ba |
| NA18530 | CHB | EAS | hombre | O3a2c1a (Page23) | O-PAGE23 | D5a |
| NA18939 | JPT | EAS | mujer | —  | — | A5a4 |
| NA20845 | GIH | SAS | hombre | R2a (L266) | R2 | M5a2a |
| HG03007 | BEB | SAS | mujer | —  | — | M2b1 |

## Ficheros

Posiciones del chip: las de un 23andMe real (genoma público CC0 de Manu Sporny, build 36, 966977 rsid), situadas en GRCh37. Por cromosoma: 1 74872, 10 49770, 11 46552, 12 45748, 13 35744, 14 30370, 15 27934, 16 28807, 17 25270, 18 27704, 19 17817, 2 75971, 20 23430, 21 13225, 22 13667, 3 62107, 4 54651, 5 54413, 6 62213, 7 49701, 8 48742, 9 42526, MT 2578, X 1116, Y 840.

- Autosomas: 900936 posiciones del panel de imputación (haplotipos de la fase 3) y 10298 raras en 1000 Genomes (fuera del panel, frecuencia < 0,5 %) escritas como referencia/referencia; 25402 posiciones del chip (ya en GRCh37) no son variantes de 1000 Genomes (monomórficas o con frecuencia < 0,05 %) y no se escriben.
- X: 13 tramos del VCF de la fase 3 bajados por rangos (70 MB): 2700157-3100157, 12191965-12591965, 22525238-22925238, 31844448-32244448, 41210942-41610942, 57628448-58028448, 82211283-82611283, 97004924-97404924, 112299551-112699551, 122994722-123394722, 136341051-136741051, 145163584-145563584, 153755000-153785000.
- Y: 3483 posiciones del chip, 3476 movidas a GRCh37, escritas las que son variantes en el VCF del Y de la fase 3.
- Mitocondria: 2578 posiciones del chip, 756 con variante en el VCF mitocondrial de la fase 3; el resto, la base de la rCRS.
- Formatos: 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA (sin Y ni mitocondria, como Family Finder), LivingDNA, VCF GRCh37 y VCF GRCh38 (movido con `chain_grch37_38`).
- Las personas están en las referencias de 1000 Genomes del programa (panel de imputación, pestaña 1000 Genomes de Ascendencia, frecuencias): eso ayuda a la imputación y a esa pestaña. El AADR Human Origins y la base del Estonian Biocentre también incluyen muestras de 1000 Genomes (salen como `GBR@GB`, `CHB@CN_north`…). HGDP y SGDP no las contienen.

## Resultados por apartado (fichero 23andMe)

Cada celda: lo leído; entre corchetes, con imputación cuando se pasó.

### Poblaciones antiguas

| Muestra | grupo_más_parecido | modelos_mejor_p | persona_más_parecida |
|---|---|---|---|
| HG00096 (GBR) | Denmark_NederVindinge_LateRoman (north_europe) | americas p=0.93, europe p=0.07 [americas p=0.96, europe p=0.04] | Denmark_Borritshoved_EarlyRoman [England_Saxon] |
| NA12878 (CEU) | Scotland_Viking-o (british_isles) | americas p=0.43, europe p=0.11 | Ireland_EarlyMedieval |
| HG01500 (IBS) | Italy_Apulia_IA_b_IA_c_Daunian (italy) | americas p=0.30, near_east p=0.00 | France_GrandEst_HautRhin_IA |
| NA18488 (YRI) | SaintMartin_Colonial_African (central_south_america) | americas p=0.72, east_africa p=0.31 [americas p=0.51, east_africa p=0.32] | SaintMartin_Colonial_African [USA_Maryland_Historic_AfricanAmerican] |
| NA19020 (LWK) | Uganda_LIA (east_africa) | americas p=0.41, east_africa p=0.06 | Kenya_LIA |
| HG02923 (ESN) | SaintMartin_Colonial_African (central_south_america) | americas p=0.70, east_africa p=0.10 | SaintMartin_Colonial_African |
| HG01565 (PEL) | Germany_OberottmarshausenKiesgrubeLauter_MBA-o (west_central_europe) | americas p=0.37, south_asia p=0.00 [americas p=0.21, south_asia p=0.00] | Germany_OberottmarshausenKiesgrubeLauter_MBA-o |
| NA19648 (MXL) | Italy_Lazio_Medieval_EarlyModern-oIberian (italy) | americas p=0.87, near_east p=0.21 [americas p=1.00, near_east p=0.05] | Italy_Veneto_EBA |
| NA18530 (CHB) | China_Shandong_Chengziya_Yueshi (east_asia) | east_asia p=0.12, southeast_asia p=0.01 [east_asia p=0.04, southeast_asia p=0.02] | China_Shandong_Chengziya_Yueshi |
| NA18939 (JPT) | Japan_KofunPeriod (east_asia) | siberia p=0.03, east_asia p=0.00 | Japan_KofunPeriod |
| NA20845 (GIH) | India_Roopkund-A (south_asia) | south_asia p=0.23, americas p=0.00 | India_Roopkund-A |
| HG03007 (BEB) | India_Roopkund-A (south_asia) | south_asia p=0.03, americas p=0.00 [south_asia p=0.05, americas p=0.00] | India_Roopkund-A |

### Neandertal y denisovano

| Muestra | estimaciones |
|---|---|
| HG00096 (GBR) | neanderthal 2.03 %; denisovan 0.21 % |
| NA12878 (CEU) | neanderthal 2.00 %; denisovan 0.20 % |
| HG01500 (IBS) | neanderthal 1.85 %; denisovan 0.16 % |
| NA18488 (YRI) | neanderthal 0.01 %; denisovan 0.00 % |
| NA19020 (LWK) | neanderthal 0.11 %; denisovan 0.01 % |
| HG02923 (ESN) | neanderthal 0.03 %; denisovan 0.00 % |
| HG01565 (PEL) | neanderthal 2.18 %; denisovan 0.26 % |
| NA19648 (MXL) | neanderthal 1.86 %; denisovan 0.14 % |
| NA18530 (CHB) | neanderthal 1.96 %; denisovan 0.14 % |
| NA18939 (JPT) | neanderthal 1.97 %; denisovan 0.32 % |
| NA20845 (GIH) | neanderthal 1.57 %; denisovan 0.16 % |
| HG03007 (BEB) | neanderthal 1.80 %; denisovan 0.09 % |

### Lectura del fichero

| Muestra | build | called | format | sex | total |
|---|---|---|---|---|---|
| HG00096 (GBR) | GRCh37 | 915699 | TwentyThreeAndMe | Male | 915768 |
| NA12878 (CEU) | GRCh37 | 914859 | TwentyThreeAndMe | Female | 915768 |
| HG01500 (IBS) | GRCh37 | 915698 | TwentyThreeAndMe | Male | 915768 |
| NA18488 (YRI) | GRCh37 | 914860 | TwentyThreeAndMe | Female | 915768 |
| NA19020 (LWK) | GRCh37 | 915696 | TwentyThreeAndMe | Male | 915768 |
| HG02923 (ESN) | GRCh37 | 915700 | TwentyThreeAndMe | Male | 915768 |
| HG01565 (PEL) | GRCh37 | 915695 | TwentyThreeAndMe | Male | 915768 |
| NA19648 (MXL) | GRCh37 | 914860 | TwentyThreeAndMe | Female | 915768 |
| NA18530 (CHB) | GRCh37 | 915698 | TwentyThreeAndMe | Male | 915768 |
| NA18939 (JPT) | GRCh37 | 914859 | TwentyThreeAndMe | Female | 915768 |
| NA20845 (GIH) | GRCh37 | 915698 | TwentyThreeAndMe | Male | 915768 |
| HG03007 (BEB) | GRCh37 | 914859 | TwentyThreeAndMe | Female | 915768 |

### Ascendencia

| Muestra | ebc.componentes | ebc.continente | ebc.población | hgdp.componentes | hgdp.continente | hgdp.población | ho.componentes | ho.continente | ho.población | kg.componentes | kg.continente | kg.población | sgdp.componentes | sgdp.continente | sgdp.población |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| HG00096 (GBR) | GB 90%, EE 6%, GB_orkney 3% | europe | GBR@GB | hgdp_west_europe 47%, hgdp_east_europe 17%, hgdp_basque 14% | europe | French | GB 92%, GB_orkney 4%, EE 2% [GB 93%, GB_orkney 3%, FR_basque 2%] | europe | GBR@GB | kg_nw_europe 100%, kg_finland 0%, kg_iberia 0% | europe | GBR | sgdp_ne_europe 27%, sgdp_nw_europe 25%, sgdp_italy_balkans 17% [sgdp_ne_europe 27%, sgdp_nw_europe 24%, sgdp_italy_balkans 17%] | europe | Czech |
| NA12878 (CEU) | GB 37%, FR_basque 7%, FI 7% | europe | GBR@GB | hgdp_west_europe 41%, hgdp_east_europe 16%, hgdp_basque 15% | europe | French | GB 37%, FR 13%, ES_catalonia 8% | europe | GBR@GB | kg_nw_europe 100%, kg_native_american 0%, kg_punjab 0% | europe | CEU | sgdp_ne_europe 28%, sgdp_nw_europe 22%, sgdp_italy_balkans 16% | europe | Czech |
| HG01500 (IBS) | ES_castile_leon 100%, ES 0%, FR 0% | europe | Spanish@ES_castile_leon | hgdp_west_europe 22%, hgdp_sardinian 19%, hgdp_basque 17% | europe | French | ES_castile_leon 100%, ES 0%, FR 0% | europe | Spanish@ES_castile_leon | kg_iberia 98%, kg_japan 1%, kg_punjab 1% | europe | IBS | sgdp_nw_europe 20%, sgdp_near_east 18%, sgdp_ne_europe 18% | europe | Czech |
| NA18488 (YRI) | NG 100%, ES 0%, FR 0% | africa | YRI@NG | hgdp_west_africa 73%, hgdp_bantu 22%, hgdp_rainforest 5% [hgdp_west_africa 73%, hgdp_bantu 21%, hgdp_rainforest 5%] | africa | Yoruba | NG 99%, KE_swahili 1%, ES 0% [NG 96%, NG_esan 3%, KE_swahili 1%] | africa | YRI@NG | kg_nigeria 100%, kg_nw_europe 0%, kg_finland 0% | africa | YRI | sgdp_west_africa 53%, sgdp_east_africa 30%, sgdp_southern_bantu 10% | africa | Yoruba |
| NA19020 (LWK) | KE 93%, SL 4%, NG 3% | africa | Luhya@KE | hgdp_west_africa 48%, hgdp_bantu 36%, hgdp_rainforest 12% | africa | Yoruba | KE 98%, SN 1%, NA_san 0% | africa | Luhya@KE | kg_east_africa 100%, kg_nw_europe 0%, kg_finland 0% | africa | LWK | sgdp_east_africa 39%, sgdp_west_africa 37%, sgdp_southern_bantu 11% | africa | BantuKenya |
| HG02923 (ESN) | NG_esan 100%, ES 0%, FR 0% | africa | ESN@NG_esan | hgdp_west_africa 71%, hgdp_bantu 23%, hgdp_rainforest 6% | africa | Yoruba | NG_esan 100%, KE_swahili 0%, ES 0% | africa | ESN@NG_esan | kg_nigeria 100%, kg_nw_europe 0%, kg_finland 0% | africa | ESN | sgdp_west_africa 53%, sgdp_east_africa 27%, sgdp_southern_bantu 13% | africa | Yoruba |
| HG01565 (PEL) | PE 80%, IT_north 4%, BR 4% | america | PEL@PE | hgdp_america 65%, hgdp_basque 10%, hgdp_levant 5% [hgdp_america 64%, hgdp_basque 10%, hgdp_levant 5%] | america | Maya | PE 77%, BR 3%, FR_basque 3% [PE 79%, FR_basque 3%, BR 2%] | america | PEL@PE | kg_native_american 74%, kg_iberia 11%, kg_italy 8% | america | PEL | sgdp_america 62%, sgdp_near_east 7%, sgdp_ne_europe 7% [sgdp_america 62%, sgdp_near_east 7%, sgdp_caucasus 7%] | america | Chane |
| NA19648 (MXL) | ES_catalonia 13%, IT_tuscany 9%, ES 8% [ES_catalonia 13%, ES 9%, IT_tuscany 8%] | europe | TSI@IT_tuscany | hgdp_west_europe 20%, hgdp_basque 18%, hgdp_sardinian 14% | europe | French | IT_tuscany 18%, ES 11%, FR_basque 7% [IT_tuscany 16%, ES 12%, FR_basque 7%] | europe | TSI@IT_tuscany | kg_iberia 47%, kg_italy 24%, kg_nw_europe 18% [kg_iberia 46%, kg_italy 24%, kg_nw_europe 19%] | europe | IBS | sgdp_near_east 21%, sgdp_italy_balkans 18%, sgdp_nw_europe 18% [sgdp_near_east 21%, sgdp_italy_balkans 19%, sgdp_nw_europe 18%] | middle_east | Albanian |
| NA18530 (CHB) | CN_north 99%, PG_bougainville 0%, NP 0% [CN_north 100%, PG_bougainville 0%, ES 0%] | east_asia | CHB@CN_north | hgdp_china 65%, hgdp_ne_asia 16%, hgdp_japan 15% [hgdp_china 64%, hgdp_ne_asia 16%, hgdp_japan 15%] | east_asia | Han | CN_north 96%, TH_hill 4%, PG_bougainville 0% [CN_north 97%, TH_hill 3%, JP 0%] | east_asia | CHB@CN_north | kg_china 91%, kg_japan 9%, kg_nw_europe 0% | east_asia | CHB | sgdp_china 39%, sgdp_ne_asia 24%, sgdp_se_asia 16% | east_asia | Naxi |
| NA18939 (JPT) | JP 100%, ES 0%, FR 0% | east_asia | JPT@JP | hgdp_japan 53%, hgdp_china 29%, hgdp_ne_asia 17% | east_asia | Japanese | JP 99%, TH_hill 1%, ES 0% | east_asia | JPT@JP | kg_japan 100%, kg_nw_europe 0%, kg_finland 0% | east_asia | JPT | sgdp_china 30%, sgdp_ne_asia 26%, sgdp_japan_korea 18% | east_asia | Naxi |
| NA20845 (GIH) | IN_gujarat 61%, IN_south 9%, BD 5% | south_asia | GIH@IN_gujarat | hgdp_pakistan 81%, hgdp_kalash 6%, hgdp_se_asia 5% | south_asia | Sindhi | IN_gujarat 67%, LK 8%, IN_south 7% | south_asia | GIH@IN_gujarat | kg_gujarat 75%, kg_south_india 12%, kg_nw_europe 7% | south_asia | GIH | sgdp_south_asia 40%, sgdp_nw_south_asia 30%, sgdp_caucasus 8% | south_asia | Punjabi |
| HG03007 (BEB) | BD 97%, IN_gujarat 2%, MX_pima 1% [BD 94%, IN_gujarat 2%, LK 2%] | south_asia | BEB@BD | hgdp_pakistan 70%, hgdp_se_asia 13%, hgdp_china 6% [hgdp_pakistan 71%, hgdp_se_asia 13%, hgdp_china 6%] | south_asia | Sindhi | BD 90%, IN_south 8%, LK 2% [BD 91%, IN_south 9%, LT 1%] | south_asia | BEB@BD | kg_bengal 92%, kg_south_india 7%, kg_gujarat 1% [kg_bengal 91%, kg_south_india 7%, kg_gujarat 1%] | south_asia | BEB | sgdp_south_asia 98%, sgdp_caucasus 1%, sgdp_ne_europe 1% | south_asia | Bengali |

### Extras

| Muestra | roh | sexo |
|---|---|---|
| HG00096 (GBR) | none (41 Mb) | male, x_heterozygosity, y_presence |
| NA12878 (CEU) | none (51 Mb) | female, x_heterozygosity, y_presence |
| HG01500 (IBS) | none (28 Mb) | male, x_heterozygosity, y_presence |
| NA18488 (YRI) | none (16 Mb) | female, x_heterozygosity, y_presence |
| NA19020 (LWK) | none (23 Mb) | male, x_heterozygosity, y_presence |
| HG02923 (ESN) | distant (29 Mb) | male, x_heterozygosity, y_presence |
| HG01565 (PEL) | none (69 Mb) | male, x_heterozygosity, y_presence |
| NA19648 (MXL) | first_cousins_once_removed (141 Mb) | female, x_heterozygosity, y_presence |
| NA18530 (CHB) | none (54 Mb) | male, x_heterozygosity, y_presence |
| NA18939 (JPT) | none (55 Mb) | female, x_heterozygosity, y_presence |
| NA20845 (GIH) | none (16 Mb) | male, x_heterozygosity, y_presence |
| HG03007 (BEB) | distant (72 Mb) | female, x_heterozygosity, y_presence |

### Fármacos

| Muestra | cpic | hallazgos |
|---|---|---|
| HG00096 (GBR) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*9; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *1/*3; DPYD Reference/c.85T>C (*9A); NAT2 *5/*5; RYR1 Reference/Reference; SLCO1B1 *1/*5; TPMT *1/*1; UGT1A1 *1/*80 | 43 [55] |
| NA12878 (CEU) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*1; CYP2C19 *1/*1; CYP2C9 *1/*2; CYP3A5 *3/*3; DPYD c.1601G>A (*4)/c.1627A>G (*5); NAT2 *1/*16; RYR1 Reference/Reference; SLCO1B1 *1/*15; TPMT *1/*1; UGT1A1 *1/*80 | 46 |
| HG01500 (IBS) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*5; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *1/*3; DPYD Reference/c.1627A>G (*5); NAT2 *1/*16; RYR1 Reference/Reference; SLCO1B1 *15/*20; TPMT *1/*3A; UGT1A1 *1/*1 | 36 |
| NA18488 (YRI) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*9; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *1/*1; DPYD Reference/c.85T>C (*9A); NAT2 *4/*15; RYR1 Reference/Reference; SLCO1B1 *37/*37; TPMT *1/*1; UGT1A1 *1/*80 [ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*9; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *1/*1; DPYD Reference/c.85T>C (*9A); NAT2 *4/*15; RYR1 Reference/Reference; SLCO1B1 *27/*37; TPMT *1/*1; UGT1A1 *1/*80] | 29 [37] |
| NA19020 (LWK) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*2; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *1/*6; DPYD c.1627A>G (*5)/c.85T>C (*9A); NAT2 *1/*30; RYR1 Reference/Reference; SLCO1B1 *1/*1; TPMT *1/*1; UGT1A1 *80/*80 | 26 |
| HG02923 (ESN) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*1; CYP2C19 *1/*17; CYP2C9 *1/*1; CYP3A5 *1/*1; DPYD Reference/c.85T>C (*9A); NAT2 *1/*16; RYR1 Reference/Reference; SLCO1B1 *37/*37; TPMT *1/*1; UGT1A1 *1/*80 | 19 |
| HG01565 (PEL) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*9; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *3/*3; DPYD Reference/c.1627A>G (*5); NAT2 *7/*7; RYR1 Reference/Reference; SLCO1B1 *1/*37; TPMT *1/*1; UGT1A1 *1/*80 | 32 [46] |
| NA19648 (MXL) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*1; CYP2C19 *17/*17; CYP2C9 *1/*1; CYP3A5 *1/*3; DPYD Reference/Reference; NAT2 *5/*5; RYR1 Reference/Reference; SLCO1B1 *1/*14; TPMT *1/*1; UGT1A1 *1/*80 | 33 [41] |
| NA18530 (CHB) | ABCG2 rs2231142 reference (G)/rs2231142 variant (T); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*1; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *3/*3; DPYD Reference/Reference; NAT2 *4/*6; RYR1 Reference/Reference; SLCO1B1 *1/*37; TPMT *1/*1; UGT1A1 *1/*1 [ABCG2 rs2231142 reference (G)/rs2231142 variant (T); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*1; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *3/*3; DPYD Reference/Reference; NAT2 *4/*6; NUDT15 *1/*1; RYR1 Reference/Reference; SLCO1B1 *1/*37; TPMT *1/*1; UGT1A1 *1/*1] | 21 [32] |
| NA18939 (JPT) | ABCG2 rs2231142 reference (G)/rs2231142 variant (T); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *1/*1; CYP2C19 *1/*1; CYP2C9 *1/*1; CYP3A5 *1/*1; DPYD Reference/c.1627A>G (*5); NAT2 *4/*6; RYR1 Reference/Reference; SLCO1B1 *1/*37; TPMT *1/*1; UGT1A1 *1/*1 | 34 |
| NA20845 (GIH) | ABCG2 rs2231142 reference (G)/rs2231142 variant (T); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *9/*9; CYP2C19 *1/*38; CYP2C9 *2/*3; CYP3A5 *3/*3; DPYD Reference/c.85T>C (*9A); NAT2 *4/*7; RYR1 Reference/c.6178G>T; SLCO1B1 *1/*37; TPMT *1/*1; UGT1A1 *1/*80 | 28 |
| HG03007 (BEB) | ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *2/*9; CYP2C19 *1/*38; CYP2C9 *1/*3; CYP3A5 *3/*3; DPYD c.496A>G/c.85T>C (*9A); NAT2 *1/*16; RYR1 c.5360C>T/c.6178G>T; SLCO1B1 *1/*37; TPMT *1/*1; UGT1A1 *1/*1 [ABCG2 rs2231142 reference (G)/rs2231142 reference (G); CFTR ivacaftor non-responsive CFTR sequence/ivacaftor non-responsive CFTR sequence; CYP2B6 *2/*9; CYP2C19 *1/*38; CYP2C9 *1/*3; CYP3A5 *3/*3; DPYD c.496A>G/c.85T>C (*9A); NAT2 *1/*16; NUDT15 *1/*1; RYR1 c.5360C>T/c.6178G>T; SLCO1B1 *1/*37; TPMT *1/*1; UGT1A1 *1/*1] | 23 [31] |

### Haplogrupos

| Muestra | mt | y |
|---|---|---|
| HG00096 (GBR) | H [ok] | R-L21 [ok] |
| NA12878 (CEU) | H13 [ok] |  [female] |
| HG01500 (IBS) | H [ok] | R-L21 [ok] |
| NA18488 (YRI) | L3'4 [ok] |  [female] |
| NA19020 (LWK) | L3e2a [ok] | E-M4254 [ok] |
| HG02923 (ESN) | L3 [ok] | E-M4254 [ok] |
| HG01565 (PEL) | A [ok] | Q-M3 [ok] |
| NA19648 (MXL) | H [ok] |  [female] |
| NA18530 (CHB) | D5a2a1 [ok] | O-PAGE23 [ok] |
| NA18939 (JPT) | A5a [ok] |  [female] |
| NA20845 (GIH) | M5a2a [ok] | R-L294 [ok] |
| HG03007 (BEB) | L3'4 [ok] |  [female] |

### Tus rasgos en la historia

| Muestra | sin_leer | variantes |
|---|---|---|
| HG00096 (GBR) | 0 | 12 |
| NA12878 (CEU) | 0 | 12 |
| HG01500 (IBS) | 0 | 12 |
| NA18488 (YRI) | 0 | 12 |
| NA19020 (LWK) | 0 | 12 |
| HG02923 (ESN) | 0 | 12 |
| HG01565 (PEL) | 0 | 12 |
| NA19648 (MXL) | 0 | 12 |
| NA18530 (CHB) | 0 | 12 |
| NA18939 (JPT) | 0 | 12 |
| NA20845 (GIH) | 0 | 12 |
| HG03007 (BEB) | 0 | 12 |

### Riesgo poligénico

| Muestra | ascendencia_cercana | puntuaciones |
|---|---|---|
| HG00096 (GBR) | EUR | 32 |
| NA12878 (CEU) | EUR | 32 |
| HG01500 (IBS) | EUR | 32 |
| NA18488 (YRI) | AFR | 32 |
| NA19020 (LWK) | AFR | 32 |
| HG02923 (ESN) | AFR | 32 |
| HG01565 (PEL) | AMR | 32 |
| NA19648 (MXL) | EUR | 32 |
| NA18530 (CHB) | EAS | 32 |
| NA18939 (JPT) | EAS | 32 |
| NA20845 (GIH) | SAS | 32 |
| HG03007 (BEB) | SAS | 32 |

### Rasgos

| Muestra | eye | hair | sangre | skin |
|---|---|---|---|---|
| HG00096 (GBR) | blue | brown | abo b; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S+ s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor secretor [abo b; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S+ s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor secretor; p1 p1] | — [pale] |
| NA12878 (CEU) | blue | blond | abo a; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S+ s−; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor non_secretor | — |
| HG01500 (IBS) | brown | brown | abo o; fy Fy(a−b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S+ s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor non_secretor | — |
| NA18488 (YRI) | brown | black | abo a; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor non_secretor [abo a; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor non_secretor; p1 p1] | — [dark_black] |
| NA19020 (LWK) | brown | black | abo b; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b−); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor secretor | — |
| HG02923 (ESN) | brown | black | abo ab; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor | — |
| HG01565 (PEL) | brown | black | abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b−); mns_s S+ s−; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b−); co Co(a+b−); secretor secretor [abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b−); mns_s S+ s−; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b−); co Co(a+b−); secretor secretor; p1 p1] | — [dark] |
| NA19648 (MXL) | brown | brown | abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S+ s+; rh_e E+ e−; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b+); do Do(a+b−); co Co(a+b−); secretor secretor [abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S+ s+; rh_e E+ e−; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b+); do Do(a+b−); co Co(a+b−); secretor secretor; p1 p1] | — [intermediate] |
| NA18530 (CHB) | brown | black | abo b; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor weak_secretor [abo b; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor weak_secretor; p1 p2] | — [dark_black] |
| NA18939 (JPT) | brown | black | abo b; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor | — |
| NA20845 (GIH) | brown | brown | abo o; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor | — |
| HG03007 (BEB) | brown | black | abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor [abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor; p1 p2] | — [dark] |

### Salud

| Muestra | clásicos (≠ none) | hallazgos |
|---|---|---|
| HG00096 (GBR) | apoe=not_tested; f2_g20210a=not_tested; hfe_h63d=heterozygous; lactase=homozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=b | conflicting 3, other 46, protective 2, risk_factor 30 [conflicting 5, other 58, protective 4, risk_factor 33] |
| NA12878 (CEU) | apoe=not_tested; f2_g20210a=not_tested; bche_k=heterozygous; lactase=homozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=a | conflicting 5, other 56, risk_factor 37 |
| HG01500 (IBS) | apoe=not_tested; f2_g20210a=not_tested; bche_atypical=heterozygous; bche_k=homozygous; lactase=heterozygous; hla_dq8=not_tested; abo=o | conflicting 4, other 47, protective 1, risk_factor 31 |
| NA18488 (YRI) | apoe=not_tested; f2_g20210a=not_tested; g6pd_a_minus=heterozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=a | conflicting 3, other 38, protective 3, risk_factor 23 [conflicting 9, other 59, protective 5, risk_factor 26] |
| NA19020 (LWK) | apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=b | conflicting 4, other 50, pathogenic 1, protective 5, risk_factor 29 |
| HG02923 (ESN) | apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=ab | conflicting 5, other 44, pathogenic 2, protective 5, risk_factor 28 |
| HG01565 (PEL) | apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=o | conflicting 5, other 49, pathogenic 1, protective 2, risk_factor 29 [conflicting 6, other 73, pathogenic 1, protective 4, risk_factor 32] |
| NA19648 (MXL) | apoe=not_tested; f2_g20210a=not_tested; bche_k=heterozygous; hla_dq8=not_tested; abo=o | conflicting 5, other 46, protective 3, risk_factor 27 [conflicting 6, other 64, protective 8, risk_factor 29] |
| NA18530 (CHB) | apoe=not_tested; f2_g20210a=not_tested; bche_k=homozygous; hla_dq8=not_tested; abo=b | conflicting 6, other 43, pathogenic 1, protective 3, risk_factor 41 [conflicting 10, other 60, pathogenic 1, protective 5, risk_factor 46] |
| NA18939 (JPT) | apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=b | conflicting 2, other 32, protective 5, risk_factor 34 |
| NA20845 (GIH) | apoe=not_tested; f2_g20210a=not_tested; lactase=heterozygous; hla_dq8=not_tested; abo=o | conflicting 4, other 46, pathogenic 1, protective 2, risk_factor 38 |
| HG03007 (BEB) | apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=o | conflicting 4, other 42, pathogenic 1, protective 5, risk_factor 32 [conflicting 6, other 64, pathogenic 1, protective 7, risk_factor 36] |

## Tiempos (segundos, media por fichero)

| Apartado | leído | imputado |
|---|---|---|
| Salud | 18.3 | 33.2 |
| Fármacos | 8.5 | 13.8 |
| Riesgo poligénico | 26.4 | 27.3 |
| Rasgos | 2.4 | 3.2 |
| Ascendencia | 219.2 | 313.7 |
| Poblaciones antiguas | 4.4 | 8.0 |
| Tus rasgos en la historia | 3.2 | 7.5 |
| Neandertal y denisovano | 10.8 | 18.6 |
| Haplogrupos | 1.0 | 2.6 |
| Extras | 3.1 | 2.8 |
| (la imputación) | | 25.3 |

## Hallazgos automáticos

FALLO = resultado equivocado frente a lo conocido, error o texto sin traducir; SOSPECHOSO = distinto entre formatos con los mismos genotipos, o raro. Cada línea dice en qué ficheros sale (muestra: formatos; `+imp` = con imputación).

### Ascendencia

- **SOSPECHOSO** [ebc] continente principal europe, america solo 11 % (esperado america, MXL AMR) — NA19648: 23andme+imp, 23andme, vcf38
- **SOSPECHOSO** [hgdp] continente principal europe, america solo 6 % (esperado america, MXL AMR) — NA19648: 23andme+imp, 23andme, vcf38
- **SOSPECHOSO** [ho] continente principal europe, america solo 6 % (esperado america, MXL AMR) — NA19648: 23andme+imp
- **SOSPECHOSO** [ho] continente principal europe, america solo 7 % (esperado america, MXL AMR) — NA19648: 23andme, vcf38
- **SOSPECHOSO** [kg] continente principal europe, america solo 7 % (esperado america, MXL AMR) — NA19648: 23andme+imp, 23andme, vcf38
- **SOSPECHOSO** [kg] población más parecida IBS (EUR), la persona es MXL (AMR) — NA19648: 23andme+imp, 23andme, vcf38
- **SOSPECHOSO** [sgdp] continente principal middle_east, america solo 5 % (esperado america, MXL AMR) — NA19648: 23andme+imp, 23andme, vcf38

### Fármacos

- **SOSPECHOSO** fármacos.hallazgos: «15» frente a «21» en 23andMe (mismos genotipos) — NA18530: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «18» frente a «19» en 23andMe (mismos genotipos) — HG02923: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «21» frente a «26» en 23andMe (mismos genotipos) — NA19020: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «24» frente a «29» en 23andMe (mismos genotipos) — NA18488: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «26» frente a «32» en 23andMe (mismos genotipos) — HG01565: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «27» frente a «33» en 23andMe (mismos genotipos) — NA19648: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «29» frente a «28» en 23andMe (mismos genotipos) — NA20845: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «30» frente a «36» en 23andMe (mismos genotipos) — HG01500: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «32» frente a «34» en 23andMe (mismos genotipos) — NA18939: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «39» frente a «43» en 23andMe (mismos genotipos) — HG00096: vcf38
- **SOSPECHOSO** fármacos.hallazgos: «41» frente a «46» en 23andMe (mismos genotipos) — NA12878: vcf38

### Haplogrupos

- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da A2 (otra rama) — HG01565: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da A5a4 (otra rama) — NA18939: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da D5a (otra rama) — NA18530: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da H13a1a1a (otra rama) — NA12878: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da H16a1 (otra rama) — HG00096: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da H1ba (otra rama) — NA19648: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da H3c (otra rama) — HG01500: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da L3e2a (otra rama) — NA19020: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da L3e2b8 (otra rama) — NA18488: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da L3f1b1a (otra rama) — HG02923: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da M2b1 (otra rama) — HG03007: vcf37, vcf38
- **FALLO** mitocondria H2a2, la secuencia completa de 1000 Genomes da M5a2a (otra rama) — NA20845: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «A [ok]» en 23andMe (mismos genotipos) — HG01565: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «A5a [ok]» en 23andMe (mismos genotipos) — NA18939: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «D5a2a1 [ok]» en 23andMe (mismos genotipos) — NA18530: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «H [ok]» en 23andMe (mismos genotipos) — HG00096: vcf37, vcf38; HG01500: vcf37, vcf38; NA19648: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «H13 [ok]» en 23andMe (mismos genotipos) — NA12878: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «L3 [ok]» en 23andMe (mismos genotipos) — HG02923: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «L3'4 [ok]» en 23andMe (mismos genotipos) — HG03007: vcf37, vcf38; NA18488: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «L3e2a [ok]» en 23andMe (mismos genotipos) — NA19020: vcf37, vcf38
- **SOSPECHOSO** haplo.mt: «H2a2 [ok]» frente a «M5a2a [ok]» en 23andMe (mismos genotipos) — NA20845: vcf37, vcf38
- **SOSPECHOSO** mitocondria D5a2a1 más concreto que la secuencia completa (D5a) con solo las posiciones del chip — NA18530: 23andme+imp, 23andme, ancestrydna, livingdna, myheritage

### Rasgos

- **FALLO** sin traducir: base usada blood_groups: base_name.blood_groups o traits.base.blood_groups (falta en en, es) — HG00096: 23andme+imp, 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; HG01500: 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; HG01565: 23andme+imp, 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; HG02923: 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; HG03007: 23andme+imp, 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; NA12878: 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; NA18488: 23andme+imp, 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; NA18530: 23andme+imp, 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; NA18939: 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; NA19020: 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; NA19648: 23andme+imp, 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38; NA20845: 23andme, ancestrydna, ftdna, livingdna, myheritage, vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S+ s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor secretor; p1 p1» frente a «abo b; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S+ s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — HG00096: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor; p1 p1» frente a «abo o; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — NA20845: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S+ s−; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor non_secretor; p1 p1» frente a «abo a; fy Fy(a+b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S+ s−; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor non_secretor» en 23andMe (mismos genotipos) — NA12878: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor; p1 p1» frente a «abo b; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — NA18939: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor; p1 p1» frente a «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — HG03007: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b−); mns_s S+ s−; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b−); co Co(a+b−); secretor secretor; p1 p1» frente a «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b−); mns_s S+ s−; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b−); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — HG01565: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S+ s+; rh_e E+ e−; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b+); do Do(a+b−); co Co(a+b−); secretor secretor; p1 p1» frente a «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S+ s+; rh_e E+ e−; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b+); do Do(a+b−); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — NA19648: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor weak_secretor; p1 p1» frente a «abo b; fy Fy(a+b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a−b+); mns_s S− s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor weak_secretor» en 23andMe (mismos genotipos) — NA18530: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a−b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S+ s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor non_secretor; p1 p1» frente a «abo o; fy Fy(a−b+); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S+ s+; rh_e E+ e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor non_secretor» en 23andMe (mismos genotipos) — HG01500: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor non_secretor; p1 p1» frente a «abo a; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor non_secretor» en 23andMe (mismos genotipos) — NA18488: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor; p1 p1» frente a «abo ab; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b+); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a−b+); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — HG02923: vcf37, vcf38
- **SOSPECHOSO** rasgos.sangre: «abo o; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b−); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor secretor; p1 p1» frente a «abo b; fy Fy(a−b−); kel_k K− k+; kel_kp Kp(a−b+); kel_js Js(a−b+); jk Jk(a+b−); mns_s S− s+; rh_e E− e+; lu Lu(a−b+); di Di(a−b+); yt Yt(a+b−); do Do(a+b+); co Co(a+b−); secretor secretor» en 23andMe (mismos genotipos) — NA19020: vcf37, vcf38
- **SOSPECHOSO** rasgos.skin: «intermediate» frente a «—» en 23andMe (mismos genotipos) — HG01500: vcf37, vcf38; HG01565: vcf37, vcf38; HG02923: vcf37, vcf38; HG03007: vcf37, vcf38; NA18488: vcf37, vcf38; NA18530: vcf37, vcf38; NA18939: vcf37, vcf38; NA19020: vcf37, vcf38; NA20845: vcf37, vcf38
- **SOSPECHOSO** rasgos.skin: «pale» frente a «—» en 23andMe (mismos genotipos) — HG00096: vcf37, vcf38; NA12878: vcf37, vcf38; NA19648: vcf37, vcf38

### Salud

- **FALLO** ABO «o» con el alelo B leído (rs8176746 GT) — HG00096: vcf37, vcf38; NA18530: vcf37, vcf38; NA18939: vcf37, vcf38
- **FALLO** ABO «o» con el alelo B leído (rs8176746 TG) — HG02923: vcf37, vcf38; NA19020: vcf37, vcf38
- **SOSPECHOSO** salud.clásicos (≠ none): «apoe=not_tested; f2_g20210a=not_tested; bche_k=heterozygous; lactase=homozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=o» frente a «apoe=not_tested; f2_g20210a=not_tested; bche_k=heterozygous; lactase=homozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=a» en 23andMe (mismos genotipos) — NA12878: vcf37, vcf38
- **SOSPECHOSO** salud.clásicos (≠ none): «apoe=not_tested; f2_g20210a=not_tested; bche_k=homozygous; hla_dq8=not_tested; abo=o» frente a «apoe=not_tested; f2_g20210a=not_tested; bche_k=homozygous; hla_dq8=not_tested; abo=b» en 23andMe (mismos genotipos) — NA18530: vcf37, vcf38
- **SOSPECHOSO** salud.clásicos (≠ none): «apoe=not_tested; f2_g20210a=not_tested; g6pd_a_minus=heterozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=o» frente a «apoe=not_tested; f2_g20210a=not_tested; g6pd_a_minus=heterozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=a» en 23andMe (mismos genotipos) — NA18488: vcf37, vcf38
- **SOSPECHOSO** salud.clásicos (≠ none): «apoe=not_tested; f2_g20210a=not_tested; hfe_h63d=heterozygous; lactase=homozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=o» frente a «apoe=not_tested; f2_g20210a=not_tested; hfe_h63d=heterozygous; lactase=homozygous; hla_dq2_5=heterozygous; hla_dq8=not_tested; abo=b» en 23andMe (mismos genotipos) — HG00096: vcf37, vcf38
- **SOSPECHOSO** salud.clásicos (≠ none): «apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=o» frente a «apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=ab» en 23andMe (mismos genotipos) — HG02923: vcf37, vcf38
- **SOSPECHOSO** salud.clásicos (≠ none): «apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=o» frente a «apoe=not_tested; f2_g20210a=not_tested; hla_dq8=not_tested; abo=b» en 23andMe (mismos genotipos) — NA18939: vcf37, vcf38; NA19020: vcf37, vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 3, other 37, protective 3, risk_factor 23» frente a «conflicting 3, other 38, protective 3, risk_factor 23» en 23andMe (mismos genotipos) — NA18488: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 3, other 46, protective 2, risk_factor 31» frente a «conflicting 3, other 46, protective 2, risk_factor 30» en 23andMe (mismos genotipos) — HG00096: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 4, other 42, pathogenic 1, protective 5, risk_factor 34» frente a «conflicting 4, other 42, pathogenic 1, protective 5, risk_factor 32» en 23andMe (mismos genotipos) — HG03007: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 4, other 45, protective 1, risk_factor 32» frente a «conflicting 4, other 47, protective 1, risk_factor 31» en 23andMe (mismos genotipos) — HG01500: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 4, other 47, pathogenic 1, protective 2, risk_factor 40» frente a «conflicting 4, other 46, pathogenic 1, protective 2, risk_factor 38» en 23andMe (mismos genotipos) — NA20845: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 4, other 48, pathogenic 1, protective 5, risk_factor 29» frente a «conflicting 4, other 50, pathogenic 1, protective 5, risk_factor 29» en 23andMe (mismos genotipos) — NA19020: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 5, other 42, pathogenic 2, protective 5, risk_factor 28» frente a «conflicting 5, other 44, pathogenic 2, protective 5, risk_factor 28» en 23andMe (mismos genotipos) — HG02923: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 5, other 46, protective 3, risk_factor 28» frente a «conflicting 5, other 46, protective 3, risk_factor 27» en 23andMe (mismos genotipos) — NA19648: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 5, other 50, pathogenic 1, protective 2, risk_factor 31» frente a «conflicting 5, other 49, pathogenic 1, protective 2, risk_factor 29» en 23andMe (mismos genotipos) — HG01565: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 5, other 54, risk_factor 38» frente a «conflicting 5, other 56, risk_factor 37» en 23andMe (mismos genotipos) — NA12878: vcf38
- **SOSPECHOSO** salud.hallazgos: «conflicting 6, other 43, pathogenic 1, protective 3, risk_factor 42» frente a «conflicting 6, other 43, pathogenic 1, protective 3, risk_factor 41» en 23andMe (mismos genotipos) — NA18530: vcf38

Resultados leídos: 90 pasadas (6 con imputación). Bases al día: clinvar_grch37, clinvar_grch38, clingen_validity, gencc, clingen_actionability, genes_grch37, genes_grch38, liftover_grch36, liftover_grch38, thousand_genomes, gnomad_exomes, alphamissense_grch37, alphamissense_grch38, cadd_grch37, cadd_grch38, imputation_panel, cpic, dpwg, clinpgx_clinical, fda_pgx, orphanet_es, pgs_catalog, sprime, genetic_map, gwas_catalog, phylotree, yfull_ytree, ybrowse_snps, chain_grch37_38, aadr, hgdp, sgdp, aadr_ho, aadr_haplogroups, archaic_vindija, archaic_denisova, medlineplus_genetics, hpo, hpo_es, kg_haplogroups, estonian_biocentre.

## Cómo se pasa

```text
# Sin LTO el perfil release compila en pocos minutos (en desarrollo, Ascendencia tarda ~4 min por fichero)
set CARGO_PROFILE_RELEASE_LTO=false
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
# 1. Bajar lo necesario y escribir los ficheros (testdata/public/testbench/, fuera del git)
cargo run -p dna-testbench --release -- prepare
# 2. Pruebas automáticas (las que necesitan bases se saltan si no están instaladas)
cargo test -p dna-testbench                                         # rápidas: los ficheros contra 1000 Genomes
cargo test -p dna-testbench --release -- --ignored --test-threads=1  # todos los apartados (una prueba por apartado)
# 3. Este informe
cargo run -p dna-testbench --release -- run --except ancestry                         # todos los formatos
cargo run -p dna-testbench --release -- run --formats 23andme,vcf38 --sections ancestry
cargo run -p dna-testbench --release -- run --imputed --formats 23andme --people HG00096,NA18488
cargo run -p dna-testbench --release -- report
```

Las bases se leen en solo lectura desde la carpeta de datos del programa (`%LOCALAPPDATA%\com.javimentallab.offlinednaanalyzer\data` y las carpetas propias que diga su `manifest.json`, p. ej. `D:\dna-bbdd`), a través de una vista en `testdata/public/testbench/store-view` (un `manifest.json` propio que apunta a las carpetas reales; las SQLite se abren en solo lectura). `DNA_DATA_DIR` cambia la carpeta de datos y `DNA_TESTBENCH_DIR` la del banco.
