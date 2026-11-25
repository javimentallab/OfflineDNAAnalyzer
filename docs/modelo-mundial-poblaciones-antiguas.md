# Modelos mundiales de Poblaciones antiguas

En Poblaciones antiguas hay dos modelos hechos por el programa, no publicados, que juntan lo que la sección ya tenía:

- **Modelo mundial de fuentes antiguas** (pestaña AADR): las fuentes de los 11 modelos publicados (sin los europeos actuales, CEU) y ocho
  fuentes antiguas que añade el programa (cuatro indígenas de Mesoamérica y los Andes y cuatro del sur de Europa de la Edad del Hierro y de época
  romana), todas a la vez.
- **Pueblos de la historia, mundial** (pestaña «Pueblos de la historia»): los 81 pueblos de la Edad del Hierro a la Edad Media, todos a la vez
  (los que tienen al menos 5 personas útiles en la AADR instalada: 77 en la v66).

El método sí es publicado: qpAdm por rotación (Harney et al. 2021, *Genetics* 217:iyaa045, doi:10.1093/genetics/iyaa045). Cada fuente
cita el artículo del modelo del que viene. Los modelos regionales (11 y 17 zonas) siguen calculándose igual y se pueden elegir en el
selector. El código está en `crates/dna-ancient/src/world_model.rs`; la rotación y la regla de elección, en `peoples.rs` (`Search`).

## Dos tandas: primero las fuentes profundas

Los grupos de la Edad del Hierro y de época romana del sur de Europa (íberos, Iberia romana, Roma imperial y su componente del Mediterráneo
oriental) son buenos sustitutos de buena parte de Europa occidental: llevan ascendencia de estepa, de agricultores y de cazadores-recolectores.
Con ellos entre las candidatas, un británico salía como «íberos de la Edad del Hierro y estepa» en vez de con las fuentes profundas que lo
explican. Por eso la rotación va en dos tandas (decidido por el autor el 25-nov: «profundas primero»):

1. **Tanda 1:** la bolsa sin esos cuatro grupos (las fuentes indígenas de Mesoamérica y los Andes sí están). Si alguna combinación no se rechaza
   (el mismo «encaja» de la regla de elección: p ≥ 0,01 y porcentajes entre 0 y 100; una mezcla o, si no hay, el modelo más sencillo que encaja), es el
   resultado, elegido con la regla de siempre.
2. **Tanda 2:** solo si nada encaja, otra vez con la bolsa entera (preselección incluida). Su resultado es el que se enseña, y la tarjeta dice que
   hicieron falta las fuentes de la Edad del Hierro y de época romana (campo `stage` = 2 del informe; hay un tooltip corto en el selector y en el nombre
   del modelo).

Los tiempos de las dos tandas se suman.

## Regla de elección (la misma que «Pueblos de la historia»)

1. Se prueban todas las combinaciones de 1 a 3 fuentes (4 solo si no encaja ninguna de 1 a 3). Las candidatas que no entran en la
   combinación pasan a la derecha, junto con los outgroups fijos.
2. Encaja el modelo con p ≥ 0,01 y porcentajes entre 0 y 100 %.
3. Siempre una mezcla cuando alguna encaja: la de menos fuentes (2, luego 3, luego 4), con al menos el 5 % cada parte; a igual tamaño, la
   de mayor p.
4. Una sola fuente solo si no encaja ninguna mezcla, y se dice. Si no encaja nada, se enseña la que más se acerca, como Poco fiable.
5. El nivel (Fiable / Con dudas / Poco fiable) sale solo del p: ≥ 0,05, de 0,01 a 0,05 y < 0,01. La imprecisión va como motivo.

## Bolsa de fuentes (33)

Las 25 fuentes distintas (por etiquetas AADR) de los 11 modelos de `models.rs`, sin CEU, y las 8 que añade el programa (más abajo):

| Fuente | Modelos de los que viene |
|---|---|
| WHG (cazadores-recolectores de Europa occidental) | Europa, Europa y norte de África |
| Agricultores de Anatolia | Europa, Europa y norte de África |
| Yamnaya (estepa) | Europa, Europa y norte de África |
| Iberomaurusiense (Taforalt) | Europa y norte de África |
| Andamaneses (AASI) | Asia del Sur |
| Indus Periphery (I8726) | Asia del Sur |
| Estepa del Bronce medio-tardío | Asia del Sur |
| Agricultores del río Amarillo | Asia oriental |
| Liangdao | Asia oriental, Sudeste asiático |
| Boshan | Sudeste asiático |
| Hòabìnhienses | Sudeste asiático |
| Neolítico del Levante | Oriente Medio, África oriental |
| Neolítico de Irán | Oriente Medio |
| EHG (cazadores-recolectores de Europa oriental) | Oriente Medio |
| Mota | Oriente Medio, África oriental |
| Cazadores-recolectores del sur de África | África meridional |
| Mende | África meridional |
| Luxmanda | África meridional |
| Indígenas del Caribe (Edad Cerámica) | América |
| YRI | América |
| Ami | Oceanía |
| Papúes | Oceanía |
| Puerta del Diablo (Devil's Gate) | Siberia |
| Afanasievo | Siberia |
| Kolyma | Siberia |

Hay fuentes profundas (cazadores-recolectores, primeros agricultores, estepa) y próximas (YRI, Mende, Ami, papúes, el Caribe): con la
rotación, una persona de población mezclada puede salir con fuentes de varios continentes.

**CEU queda fuera del todo** (ni de candidata ni a la derecha): Europa ya tiene fuentes antiguas, y un grupo actual europeo se llevaba a todos los
europeos («CEU 100 %»). El modelo publicado de América sigue con CEU, tal como es en el artículo. YRI, Mende, Ami y papúes se quedan.

### Fuentes que añade el programa

Cuatro indígenas de América (decididas el 25-nov) y cuatro del sur de Europa (añadidas después, al quitar CEU).

No son fuente de ninguno de los 11 modelos. El Caribe de la Edad Cerámica era la única fuente indígena de América y representaba a toda la
ascendencia indígena; se añaden grupos de la AADR instalada (v66.p1) con gente suficiente y buena cobertura, de artículos que los estudian
(`EXTRA` en `world_model.rs`):

| Fuente | Etiquetas AADR | Personas | Artículo |
|---|---|---|---|
| Mayas de Chichén Itzá (Mesoamérica) | `Mexico_LateClassic` | 53 (se usan 40) | Barquera et al. 2024, *Nature* 630:912–919, doi:10.1038/s41586-024-07509-7 |
| Indígenas del centro de México | `Mexico_Medieval` (Querétaro, Guanajuato, Michoacán y una cueva de Chihuahua) | 11 | Villa-Islas et al. 2023, *Science* 380:eadd6142, doi:10.1126/science.add6142 |
| Cazadores-recolectores arcaicos de Belice (linaje profundo de Mesoamérica) | `Belize_Archaic_4000BP_Maya` … `Belize_5600BP_Archaic_Maya` (6 etiquetas) | 17 | Kennett et al. 2022, *Nature Communications* 13:1530, doi:10.1038/s41467-022-29158-y |
| Indígenas de los Andes (últimos 1.700 años, de Tiahuanaco a la época inca) | 14 etiquetas de Perú y Bolivia (`Peru_LIP*`, `Peru_900BP`, `Peru_ChinchaValley_LateHorizon`, `Peru_1600BP`, `Peru_MHorizon_LIP_Lambayeque`, `Bolivia_*`) | unas 50 (se usan 40) | Nakatsuka et al. 2020, *Cell* 181:1131–1145, doi:10.1016/j.cell.2020.04.015; Bongers et al. 2020, *PNAS* 117:18359–18368, doi:10.1073/pnas.2005965117; Posth et al. 2018, *Cell* 175:1185–1197, doi:10.1016/j.cell.2018.10.027; Lindo et al. 2018, *Science Advances* 4:eaau4921, doi:10.1126/sciadv.aau4921; Popović et al. 2021, *Science Advances* 7:eabg7261, doi:10.1126/sciadv.abg7261 |

No hace falta ningún outgroup nuevo: el linaje profundo de los nativos americanos (USR1, MA1 y Yana) ya está entre los fijos, y la rotación
manda a la derecha las fuentes indígenas que no entran en el modelo, que es lo que separa al Caribe de Mesoamérica y de los Andes. Los grupos
de Posth et al. 2018 con muy poca gente (`Peru_8600BP`, 3 personas; Belice de 7.400 y 9.400 años, 2 cada uno) se dejaron fuera.

Sur de Europa, de la Edad del Hierro y de época romana (como en Olalde et al. 2019 y Antonio et al. 2019). Sin un grupo actual europeo en la
bolsa, quien tenía ascendencia de Iberia o de Italia se quedaba sin ninguna fuente que lo explicara (p = 0,001):

| Fuente | Etiquetas AADR | Personas | Artículo |
|---|---|---|---|
| Íberos de la Edad del Hierro (costa levantina y Cataluña) | `Spain_IA` (los dos celtíberos de La Hoya, `Spain_IA_CeltIberian`, se dejan fuera para que la fuente sea ibera) | 16 | Olalde et al. 2019, *Science* 363:1230–1234, doi:10.1126/science.aav4040 |
| Iberia romana | `Spain_LateAntiquity_ImperialRoman` (Granada y Tarragona), `Portugal_Roman` (Idanha-a-Velha) | 5 + 6 | Olalde et al. 2019 (doi:10.1126/science.aav4040); Roca-Rada et al. 2025, *Genome Biology* 26:248, doi:10.1186/s13059-025-03707-2 |
| Romanos de la Roma imperial (Lacio) | `Italy_Lazio_ImperialRoman_Roman`, `Italy_Lazio_LateAntiquity_ImperialRoman_Roman` | 25 + 22 | Antonio et al. 2019, *Science* 366:708–714, doi:10.1126/science.aay6826; Antonio et al. 2024, *eLife* 12:RP79714, doi:10.7554/eLife.79714 |
| Gente de Roma del Mediterráneo oriental | `Italy_Lazio_ImperialRoman_Roman-oLevant`, `…-oAnatoliaCaucasus` (los atípicos que el artículo marca de ascendencia del Levante o de Anatolia y el Cáucaso) | 7 | Antonio et al. 2019 (doi:10.1126/science.aay6826) |

Las etiquetas con `-o` son las que la AADR marca como atípicas de su grupo: aquí se usan a propósito porque el artículo las separa precisamente por
su ascendencia del Mediterráneo oriental. No hace falta ningún outgroup nuevo.

Efecto de tenerlos todos juntos (antes de separar las tandas): el británico salía con íberos de la Edad del Hierro (73 %) y estepa (26 %),
porque con ellos entre las candidatas el modelo profundo (Afanásievo, agricultores de Anatolia y WHG) quedaba rechazado. De ahí las dos tandas.

## Outgroups profundos fijos (10)

Elegidos entre los `right` de los 11 modelos. Siguen a Harney et al. 2021 en lo que importa para una rotación: un conjunto base de
outgroups profundos, igual de lejanos de todas las fuentes, con Mbuti de base, al que la rotación suma las candidatas que quedan fuera.

| Outgroup | Por qué |
|---|---|
| Mbuti (base) | Base africana profunda. |
| Ust'-Ishim | Euroasiático muy antiguo, antes de la separación de oeste y este. |
| Kostenki 14 | Paleolítico superior del oeste de Eurasia: separa a los europeos de los asiáticos orientales. |
| MA1 | Paleolítico superior de Siberia, emparentado con europeos y con nativos americanos. |
| Tianyuan | Asiático oriental antiguo. |
| Yana | Siberianos del Norte antiguos. |
| USR1 (beringiano antiguo) | Base de los nativos americanos. |
| Cazadores-recolectores del Cáucaso | Separa la ascendencia de Irán y de la estepa. |
| Natufienses | Separa el Levante y el norte de África de los demás. |
| Denisovano | Señal de Oceanía. |

Se han dejado fuera a propósito:

- Los grupos que son fuente de algún modelo (papúes, andamaneses, Mota, Neolítico del Levante y de Irán, EHG, WHG): un grupo no puede ser
  fuente y outgroup a la vez.
- Los actuales que representan un continente (Han, Karitiana, Mixe, Yakut, Yoruba, Chukchi, Dai…): serían parientes cercanos de alguna fuente
  de la bolsa y rechazarían cualquier modelo que la tuviera.
- El Mirón y Vestonice 16: los usa el modelo de Europa, pero son personas sueltas con pocas posiciones leídas (la mitad de las del chip de
  600.000). Con ellos las posiciones comunes de la bolsa y los outgroups bajan de unas 98.000 a unas 76.000 en la muestra pública, para casi
  nada: Kostenki y MA1 ya separan a los WHG.

## Preselección (para que no tarde)

Probar de 2 a 4 de 33 fuentes (o de 77 pueblos) con todo lo demás a la derecha tardaría minutos. Se hace así:

1. **Una sola vez** se suman, por bloque del jackknife, los productos de frecuencias alélicas de ti, de todos los grupos de la bolsa (o de los
   pueblos) y de Mbuti, en las posiciones que comparten (el `Gram` de `peoples.rs`).
2. De esos productos salen, sin ajustar nada, dos puntuaciones de cada candidata: el f3 de salida `f3(Tú; S, Mbuti)` (la deriva que compartes con
   ella; no depende de cuánta gente tenga el grupo) y unos mínimos cuadrados no negativos de tus frecuencias sobre toda la bolsa, con la
   diagonal corregida por la varianza de muestreo de cada grupo. El f3 por sí solo pondría por debajo de todos los europeos a una
   ascendencia menor (un 10 % africano en alguien casi europeo); la regresión la encuentra.
3. Se quedan las que tienen parte en la regresión (≥ 1 %) y, hasta 16, las de mayor f3. Las otras 17 (de la bolsa) o 61 (de los pueblos) quedan
   fuera de la rotación (ni a la derecha): son las menos parecidas a ti.
4. La rotación corre sobre esas 16 (hasta 16 + 120 + 560 combinaciones, y 1.820 de cuatro solo si ninguna de 1 a 3 encaja), en todos los núcleos,
   con las estadísticas f4 de cada modelo sumadas por bloque desde los mismos productos.

Los dos modelos usan las posiciones que comparten las 16 candidatas y los 10 outgroups (de 160.000 a 415.000 con una persona de
1000 Genomas; unas 190.000 con la muestra pública, de chip).

## Medidas (25-nov-2026, AADR v66.p1, con CEU fuera, las ocho fuentes añadidas y las dos tandas)

Tiempo del análisis completo de Poblaciones antiguas con la muestra pública (chip de 600.000 posiciones, cadena 36 → 37; PC del autor): 7,5 s
antes de los modelos mundiales y 13,1-13,6 s después (dos medidas). Los modelos mundiales suman de 1 a 10 s según la persona: 1-3 s si encaja una
combinación de pocas fuentes, unos 6 s cuando hace falta la tanda de cuatro fuentes (1.820 combinaciones) o la segunda tanda. Con 20 candidatas en
vez de 16 el peor caso subía a 18 s y los resultados no mejoraban, así que se quedan 16.

Diez personas de 1000 Genomas (GBR, IBS, MXL, PUR, PEL, ASW, ACB, CHB, JPT y GIH; cada una se deja fuera de todos los grupos), con las dos tandas:

- **Tanda 1** (fuentes profundas e indígenas de América): GBR, PEL, ASW, ACB, CHB, JPT y GIH, así como la muestra pública. El británico sale con
  pastores de Afanásievo, agricultores de Anatolia y WHG (p = 0,064).
- **Tanda 2** (hicieron falta las fuentes de la Edad del Hierro y de época romana): IBS (íberos 70 % y Roma imperial 30 %, p = 0,41), MXL (Iberia romana
  53 % y centro de México 47 %, p = 0,026) y PUR (Iberia romana 87 % y Caribe 13 %, p = 0,025).
- Encajan (p ≥ 0,05) GBR, IBS, ASW, CHB, JPT y GIH, más la muestra; quedan «Con dudas» MXL, PUR, PEL y ACB (p = 0,010-0,037). Ninguna sale «Poco fiable».
  El modelo publicado de su región encaja en 5 de 10 (y en dos de ellos, ASW y ACB, el de América dice que no es para ellos).
- Los latinoamericanos conservan las fuentes indígenas: el Caribe (PUR), el centro de México (MXL) y los Andes (PEL).

## Límites

- Parecerse a un grupo no es descender de él. Con grupos tan parecidos entre sí la rotación suele aceptar varios modelos: se muestran los
  mejores en «Otros modelos que también encajan».
- Las fuentes actuales que quedan (YRI, Mende, Ami, papúes) absorben a la gente de su misma población: es lo esperable de pedir que compitan
  con las antiguas.
- Los íberos de la Edad del Hierro y los romanos, que son buenas fuentes para casi toda Europa occidental, solo entran si con las fuentes
  profundas no encaja nada (segunda tanda); entonces se llevan también la parte europea de los latinoamericanos. Lo que cuenta es el encaje, no que
  el nombre de la fuente sea el del sitio de la persona.
- El Caribe de la Edad Cerámica sigue marcado «con dudas» (el modelo de América lo marca así): el modelo mundial lo repite como aviso en esa
  fuente, sin tocar el nivel (que sale solo del p). Las fuentes indígenas de Mesoamérica y los Andes lo acompañan, pero cada una cubre solo una
  parte de la ascendencia indígena de América (no hay, por ejemplo, ninguna de Norteamérica ni de la Amazonia).
