# Pueblos de la historia por épocas

En la pestaña «Pueblos de la historia», el selector de épocas de arriba cambia la mezcla: con una época elegida, la mezcla mundial y la de
cada una de las 11 zonas se calculan solo con la gente que vivió en esa época, y el globo pinta las zonas de esos pueblos en esa época (decidido
por el autor el 26-nov: «como MyHeritage: eliges una época y el mapa te los pinta»). El método y la regla de elección son los de siempre
(qpAdm por rotación, Harney et al. 2021), y la fiabilidad (Fiable / Con dudas / Poco fiable) sale igual que siempre del valor p.

«Todas las épocas» sigue siendo la mezcla de antes, sin ningún cambio: los mismos pueblos, las mismas personas y los mismos resultados
(comprobado comparando el informe entero antes y después en HG00124 y HG01631).

El código está en `crates/dna-ancient/src/eras.rs` (las épocas), `peoples.rs` (los pueblos, con sus artículos en los comentarios) y
`lib.rs` (`fit_by_era`).

Desde el 26-nov cada pueblo tiene una **zona de origen**, la de donde viene su ADN, y es candidato y se pinta allí, en «Todas las épocas» y
en cada época (ver «Zona de origen de cada pueblo», al final). Eso cambia los candidatos de dos zonas (Europa central y occidental, y Asia
oriental) también en «Todas las épocas».

## Las cuatro épocas

Cada persona de la AADR cuenta en la época de su fecha, con la cronología europea para todo el mundo, de modo que cada época es «quién vivía
entonces» en todas partes (los kushanos y los xiongnu en época romana, los mayas clásicos donde caen sus fechas):

| Época | Fechas | Incluye |
|---|---|---|
| Edad del Hierro | antes del 200 a. C. | también las épocas anteriores, que casi no tienen pueblos de la historia (Shang, Lapita, cultura de Tagar…) |
| Época romana | 200 a. C. a 400 d. C. | |
| Antigüedad tardía | 400 a 700 | |
| Edad Media | desde 700 | también la Edad Moderna (mayas coloniales, Ming…) |

Las personas sin fecha no cuentan en ninguna. Un mismo pueblo sale en cada época en la que la AADR instalada tiene al menos 5 personas
útiles suyas (las reglas de siempre: fuera las etiquetas de atípicos «-o…» y la calidad crítica o fallida; como mucho 20 por pueblo, por
turnos de cada etiqueta). Así, los britanos salen en la Edad del Hierro y en época romana; los galos, en las cuatro (en época romana y después
se llaman galorromanos); los ávaros, en época romana, en la Antigüedad tardía y en la Edad Media.

**Sin excepciones** (decidido por el autor el 26-nov): manda solo la fecha. Por eso los ávaros también salen en época romana: cinco
personas de la etiqueta `Austria_Avar` (MLE001 a MLE005) están fechadas en 350-400 d. C., aunque los ávaros llegaron a la cuenca de los
Cárpatos en 568 (a HG00124 le sale un 9 % de ávaros en época romana).

## Etiquetas solo para las épocas

Cada pueblo tiene sus etiquetas de siempre (`labels`) y, además, etiquetas que solo usan las mezclas por épocas (`later`): las de su misma
población en una época posterior (la Britania romana para los britanos) o, en los pueblos que solo tienen las épocas, todas. Las zonas
también tienen candidatos solo para las épocas (`AreaDef::later`). Las mezclas de todas las épocas no los usan.

### Pueblos ampliados (la misma población en épocas posteriores)

| Pueblo | Se añade | Artículo |
|---|---|---|
| britanos | `England_Britannia_ImperialRoman` (Driffield Terrace, York), `England_Roman` (Dorset) | Martiniano et al. 2016, *Nat. Commun.* 7:10326, que los ve como los britanos de la Edad del Hierro; Cassidy et al. 2025, *Nature* |
| galos (galorromanos) | `France_GrandEst_LateAntiquity_ImperialRoman_Roman`, `France_GrandEst_LateAntiquity_Roman`, `France_Camp_du_Chateau_LateAntiquity`, `Belgium_Roman` (Tongeren, Galia Bélgica) | Antonio et al. 2024, *eLife*; McColl et al. 2026, *Nature* 659:1031 (preprint en bioRxiv, 2025); Veselka et al. 2024, *Antiquity* 98:1576 |
| romanos | el resto de la Italia romana (Pompeya, las Marcas, Cerdeña, Sicilia, Toscana) y la Italia de la Antigüedad tardía (`Italy_Lazio_LateAntiquity_Roman`, `Italy_Pesaro_LateAntiquity`, `Italy_Basilicata_LateAntiquity_Roman`) | Pilli et al. 2024; Antonio et al. 2024; Marcus et al. 2020; Ringbauer et al. 2025; Posth et al. 2021; Ravasini et al. 2024 |
| francos | `Germany_AltInden_EarlyMedieval` (cementerio merovingio de Renania) | Gretzinger et al. 2022, *Nature* 610:112 |
| otros germanos | `Slovakia_MigrationPeriod`, `Serbia_MigrationPeriod_Gepids`, `Czechia_Luzice_MigrationPeriod_Lombards`, `Germany_Altheim_EarlyMedieval` | Antonio et al. 2024; Olalde et al. 2023; McColl et al. 2026; Veeramah et al. 2018 |
| fineses y bálticos | `Lithuania_MigrationPeriod`, `Finland_Levanluhta` | Damgaard et al. 2018; Lamnidis et al. 2018 |
| sármatas | `Hungary_Kiskundorozsma_MigrationPeriod_Sarmatian`, `Hungary_Roman_Transtisza_Sarmatian`, `Ukraine_Liubivka_Classical_Sarmatian` | McColl et al. 2026; Gnecchi-Ruscone et al. 2022; Saag et al. 2025 |
| sakas | `China_Xinjiang_Hetian_Antiquity`, `China_Xinjiang_ShanpulaSampula_Antiquity` (reino saka de Jotán) | Kumar et al. 2022, *Science* 376:62 |
| fenicios de Levante (levantinos de época romana) | `Lebanon_Hellenistic`, `Lebanon_ImperialRoman`, `Lebanon_LateAntiquity_ImperialRoman_Roman` | Haber et al. 2019 y 2020, *AJHG* |
| anatolios | `Turkey_ImperialRoman`, `Turkey_ImperialRoman_Roman`, `Turkey_LateAntiquity_ImperialRoman` | Lazaridis et al. 2022; Wang et al. 2023 |
| Swat | `Pakistan_EarlyHistoric_H` | Narasimhan et al. 2019 |
| centro de Argentina | `Argentina_Cordoba_1600BP`, `_1700BP`, `_1800BP` | Maravall-López et al. 2025 |
| California | `USA_1500BP` (Carpinteria), `USA_1600BP` (isla de San Nicolás), `USA_California_1400BP`, `USA_California_1500BP` | Scheib et al. 2018; Nakatsuka et al. 2023 |
| andinos | `Peru_1600BP`, `Peru_EIP_1350BP`, `Peru_EIP_1450BP`, `Peru_EIP_Moche` | Lindo et al. 2018; Nakatsuka et al. 2020 |
| palauanos | `Palau_Ngkeklau_1400BP`, `Palau_OmedokelCave_1400BP` | Liu et al. 2026 |

`Poland_Roman_Wielbark` ya estaba en «otros germanos».

### Pueblos nuevos (solo en las épocas)

Cuando la historiografía da otro nombre a la población de esa época, es un pueblo nuevo:

| Pueblo | Etiquetas | Zonas | Artículos |
|---|---|---|---|
| hispanorromanos | `Spain_LateAntiquity_ImperialRoman`, `Spain_LateAntiquity`, `Spain_EarlyMedieval`, `Spain_LateAntiquity_Christian` (Las Gobas), `Portugal_Roman`, `Portugal_LateAntiquity_ImperialRoman_Roman`, `Portugal_EarlyMedieval` | Iberia | Olalde et al. 2019; Roca-Rada et al. 2025; Antonio et al. 2024; Rodríguez-Varela et al. 2024 |
| romanos de los Balcanes | 15 etiquetas imperiales y tardoantiguas de Serbia, Croacia, Eslovenia y Montenegro (Viminacio, Sirmio, Dalmacia, Doclea…) | Balcanes | Olalde et al. 2023, *Cell* 186:5472; Antonio et al. 2024; Freilich et al. 2021; Zagorc et al. 2024 |
| nórdicos antes de los vikingos | 19 etiquetas de Dinamarca, Escania, Öland y Noruega de la Edad del Hierro romana y de las migraciones (Alken Enge, Simonsborg, Sandby borg…) | islas británicas, Europa central y occidental, norte de Europa | McColl et al. 2026; Margaryan et al. 2020; Rodríguez-Varela et al. 2023 |
| sajones del continente | 8 etiquetas «Saxon» de Baja Sajonia y los Países Bajos | las mismas tres | Gretzinger et al. 2022; Akbari et al. 2026 |
| frisones y otros pueblos del delta del Rin | `Netherlands_ValkenburgMarktveld_Roman` (y `_EarlyRoman`), `Netherlands_Roman`, `Netherlands_Hogebeintum_IA_Frisian`, `Netherlands_Oosterbeintum_IA_Frisian` | las mismas tres | McColl et al. 2026; Patterson et al. 2022 |
| armenios de la Antigüedad | `Armenia_Beniamin_Antiquity`, `Armenia_Aghitu_Antiquity`, `Armenia_Sarukhan_Antiquity`, `Armenia_Beniamin_EarlyMedieval` | Oriente Próximo | Lazaridis et al. 2022; Antonio et al. 2024 |
| kangju | `Kazakhstan_Kangju`, `Kazakhstan_LIA` (Konyrtobe y Kok-Mardan, en Otrar) | Irán y Asia central | Damgaard et al. 2018; Gnecchi-Ruscone et al. 2021 |
| cultura de Riazán-Oka | `Russia_Roman_RyazanOka` | Europa del Este | Peltola et al. 2023 |
| pueblos arcaicos de Cuba | `Cuba_PreCeramic` | América | Nägele et al. 2020 |
| gente del altiplano de Bogotá (periodo Herrera) | `Colombia_LagunadeLaHerrera_Formative` | América | Krettek et al. 2025 |

Para el pueblo de Valkenburg no hay un nombre seguro (el poblado está en tierra de cananefates, no de frisones), por eso el nombre es
descriptivo. A la cultura de Riazán-Oka se la suele relacionar con los fineses del Volga, pero el nombre es el de la cultura.

### Etiquetas que se quedan fuera

- `England_EarlyMedieval` (32 personas de la Antigüedad tardía): mezcla de britanos y anglosajones sin atribución propia.
- `Kyrgyzstan_TianShan_Kenkol` (18, Damgaard et al. 2018) y `Ukraine_Classical` (10, de las provincias de Cherkasy, Chernivtsi, Járkov y Poltava; Saag et al. 2025): no he comprobado a qué
  pueblo los atribuyen sus artículos (Kenkol podría ir con los hunos), así que se quedan fuera hasta comprobarlo.
- `Norway_JoaNamsosM_IA_LateGermanic` y `Norway_VikKlepp_IA_LateGermanic`: fechadas en la Edad Media, junto a los vikingos; habrían hecho de
  los nórdicos anteriores un pueblo medieval repetido.
- Las subetiquetas de grupos ya usados («-1», «-2», «-3»: `Hungary_Lombards-1`, `Finland_Levanluhta-2`…), como ya hacía la lista de siempre.
- Grupos con menos de 5 personas en cualquier época (Bahréin sasánida, Austria y Eslovaquia romanas, `Lebanon_ImperialRoman` solo…).

## Pueblos de cada época (AADR v66)

Personas útiles en cada época; con asterisco, los pueblos nuevos:

- **Edad del Hierro (30):** íberos 13, galos 102, celtas de Europa central 89, britanos 212, etruscos 55, griegos 43, púnicos 107, fineses y
  bálticos 8, ilirios 22, tracios 17, escitas 47, sármatas 21, sakas 35, tumbas de losas 14, Sagly 14, Tagar 8, fenicios 25, anatolios 25,
  urarteos 34, iraníes 18, persas 6, Swat 110, Himalaya 21, Shang y Zhou 46, Yunnan 15, Tíbet 19, pastores del este de África 20,
  cazadores-recolectores del sur de África 7, arcaicos de Cuba* 5, lapita 10.
- **Época romana (33):** hispanorromanos* 12, galos 20, celtas de Europa central 13, britanos 149, romanos 74, romanos de los Balcanes* 97,
  otros germanos 94, frisones* 32, nórdicos antes de los vikingos* 98, fineses y bálticos 8, Riazán-Oka* 8, sármatas 21, ávaros 5, hunos 12, sakas 17,
  kangju* 8, xiongnu 37, Sargat 11, levantinos 7, anatolios 19, armenios* 14, persas 6, bactrianos 22, kushanos 5, Swat 7, Yunnan 39, Tíbet 27,
  Taiwán 8, Tailandia 35, pastores del este de África 6, arcaicos de Cuba* 21, periodo Herrera* 9, centro de Argentina 7.
- **Antigüedad tardía (24):** hispanorromanos* 32, galos 5, romanos 26, romanos de los Balcanes* 34, francos 16, otros germanos 81,
  anglosajones 70, sajones* 13, frisones* 9, nórdicos antes de los vikingos* 24, fineses y bálticos 8, bizantinos 22, ávaros 121, alanos 9,
  hunos 25, Himalaya 12, Corea 8, Taiwán 37, taínos 5, arcaicos de Cuba* 15, mayas 5, andinos 5, California 17, Palaos 12.
- **Edad Media (40):** hispanorromanos* 33, galos 6, romanos 13, romanos de los Balcanes* 14, visigodos 8, francos 6, anglosajones 87,
  sajones* 56, vikingos 238, eslavos 79, bereberes 25, andalusíes 32, bizantinos 24, ávaros 755, húngaros 22, turcos 10, nómadas de Kazajistán 6,
  mongoles 44, Antiguo Mar de Bering 13, socotríes 35, Roopkund 23, sur de China 14, suajilis 71, nubios 60, bantúes 7,
  cazadores-recolectores del sur de África 6, taínos 203, arcaicos de Cuba* 10, mayas 62, noroeste de México 19, Panamá 8, andinos 28,
  centro de Argentina 101, antiguos pueblo 5, California 33, aleutianos 10, chamorros 120, papúes 27, aborígenes australianos 8, micronesios 8.

Algunas cosas que salen solas de la regla por fecha: los romanos y los hispanorromanos llegan a la Edad Media por personas fechadas después del
700 (Venosa, Las Gobas); los visigodos son sobre todo medievales porque la mayoría de sus fechas son de finales del siglo VII y del VIII. Ninguna
zona pasa de 11 candidatos en una época (como mucho, 11 en América en la Edad Media).

## Resultados de prueba (personas de 1000 Genomas en la AADR)

HG00124 (británico, GBR), mundial / islas británicas:

- Edad del Hierro: galos 88 % + sármatas 12 % (p = 0,85, Fiable) / britanos 100 % (p = 0,49, Fiable).
- Época romana: galorromanos 91 % + ávaros 9 % (p = 0,18, Fiable) / britanos 76 % + galorromanos 24 % (p = 0,40, Fiable). Sin los ávaros
  de 350-400 d. C. (antes de quitar la excepción) salía galorromanos 52 % + britanos 48 % (p = 0,33).
- Antigüedad tardía: nórdicos antes de los vikingos 59 % + galorromanos 41 % (p = 0,33, Fiable) / sajones del continente 59 % + frisones 41 %
  (p = 0,53, Fiable).
- Edad Media: francos 86 % + hispanorromanos 14 % (p = 0,13, Fiable) / vikingos 93 % + galorromanos 7 % (p = 0,08, Fiable).

HG01631 (español, IBS), mundial / Iberia:

- Edad del Hierro: íberos 81 % + persas 19 % (p = 0,036, Con dudas) / griegos 69 % + íberos 31 % (p = 0,074, Fiable).
- Época romana: galorromanos 65 % + romanos 35 % (p = 0,24, Fiable) / hispanorromanos 65 % + galorromanos 35 % (p = 0,084, Fiable).
- Antigüedad tardía: hispanorromanos 61 % + francos 39 % (p = 0,31, Fiable) / galorromanos 61 % + romanos 39 % (p = 0,039, Con dudas).
- Edad Media: hispanorromanos 65 % + romanos de los Balcanes 35 % (p = 0,66, Fiable) / hispanorromanos 81 % + romanos 19 % (p = 0,45, Fiable).

Los márgenes de error son grandes (de ±5 a ±40 puntos): son pueblos muy parecidos entre sí.

## Tiempo

Medido con `tests_world.rs` (`world_of_aadr_people`, personas de la AADR, versión optimizada):

- Antes: lectura 5,6-5,7 s y mezclas por periodos 8,6-12,5 s.
- Ahora: lectura 4,3-4,6 s (las etiquetas se buscan con un índice y la AADR se lee con 8 lectores en vez de 4, aunque se cuentan unos 100 grupos
  más) y mezclas por épocas 2,1-6,2 s (las cuatro épocas a la vez, cada una en sus hilos; los pueblos cuyas personas son las de «Todas las
  épocas» reutilizan sus recuentos).

## Zona de origen de cada pueblo (26-nov)

**La regla** (decidida por el autor el 26-nov): cada pueblo va en la zona de donde viene su ADN, su origen genético, y nunca en la del lugar
donde se hallaron sus personas si no son de allí. Vale para las dos cosas:

- **Candidato**: un pueblo es siempre candidato en la mezcla de la zona de su origen. Las demás zonas que ya lo tenían de candidato siguen
  igual: son las de la gente que puede llevar algo suyo (los romanos en Iberia, los vikingos en las islas británicas), no su zona.
- **Mapa y globo**: el pueblo se pinta en su zona de origen, con sus personas halladas allí o, si no tiene ninguna allí, con los grupos de la
  AADR de los que viene (`ORIGIN_SITES`).

La tabla está en `peoples.rs` (`ORIGINS`, con los artículos en los comentarios) y cada informe guarda las regiones de origen de cada pueblo
(`zones`).

**Cómo se ha decidido.** Con la genética de sus propias personas y con lo que dicen sus artículos, no con la historia escrita sin más.
`dna-testbench accuracy ancient origins` escribe, para cada pueblo, dónde se hallaron sus personas y, para cada una de las que usa la mezcla,
la región del grupo de la AADR más parecido (entre los componentes principales) de al menos 300 años antes. Cambia de zona cuando sus
artículos dicen que su gente llegó de otra parte poco antes y sus personas se parecen a la gente de allí. No cambia por una ascendencia de
miles de años antes (la de los agricultores de Irán en el valle del Swat, la de los paleoesquimales en los aleutianos, la del Mediterráneo
oriental en la Roma imperial): esos pueblos se formaron donde se hallaron. Si no está claro, se queda la del hallazgo, marcada «sin
decidir».

### Pueblos que cambian de zona

«Antes»: las regiones donde se hallaron sus personas (donde se pintaba el pueblo y la zona que le daba la medida de aciertos).

| Pueblo | Antes | Ahora | Por qué |
|---|---|---|---|
| húngaros de la conquista | Europa central y occidental (Hungría) | Europa del Este (Volga y Urales) | De sus 20 personas, 15 se parecen más a gente de las estepas de Kazajistán, Siberia y Mongolia que a la de la cuenca de los Cárpatos y los Balcanes (3); los grupos de su época más cercanos son los jázaros de Samara y la gente medieval de Baskortostán. Sus artículos los hacen venir de la región del Volga y los Urales, de la cultura de Kushnarénkovo (Csáky et al. 2020, *Sci. Rep.* 10:19137; Szeifert et al. 2022, *Hum. Mol. Genet.* 31:3266); Maróti et al. 2022 (*Curr. Biol.* 32:2858) ven su núcleo inmigrante como una mezcla de mansis, sármatas antiguos y xiongnu tardíos. Ya eran candidatos de Europa del Este. Se pintan sobre los grupos de Karayakúpovo y Kushnarénkovo de Baskortostán, Tartaristán y Cheliábinsk. |
| anglosajones | islas británicas | Europa central y occidental | De sus 40 personas, 30 se parecen más a gente del continente (Dinamarca, norte de Alemania, Países Bajos) que a la de Britania (10): hasta tres cuartas partes de su ADN viene del norte de Alemania y los Países Bajos (Gretzinger et al. 2022, *Nature* 610:112). Ya eran candidatos allí y siguen siéndolo de las islas británicas. Se pintan sobre los sajones de Baja Sajonia y los Países Bajos. |
| lapita | Oceanía (Vanuatu, Tonga) | Asia oriental | Sus 10 personas se parecen más a los agricultores neolíticos de Fujian (sudeste de China) que a nadie: los primeros pobladores de Oceanía remota venían de Taiwán y el sudeste de China, sin ascendencia papú (Skoglund et al. 2016, *Nature* 538:510). Nuevo candidato de Asia oriental; sigue siéndolo de Oceanía. Se pintan sobre Fujian. |
| Nepal (Mustang) | Asia del sur | Asia oriental | Sus 33 personas se parecen más a gente antigua del Tíbet y Qinghai: la gente de los valles altos del Himalaya tiene un origen en las altas tierras de Asia oriental (Jeong et al. 2016, *PNAS* 113:7485). Nuevo candidato de Asia oriental; sigue siéndolo de Asia del sur. Se pintan sobre el Tíbet y Qinghai. |
| bantúes de la Edad del Hierro | África oriental y austral | África occidental y central | La expansión bantú salió de la frontera entre Camerún y Nigeria (Skoglund et al. 2017, *Cell* 171:59; Patin et al. 2017, *Science* 356:543); 4 de sus 8 personas se parecen más a gente de allí. Esa región no tiene mezcla propia: siguen de candidatos en África oriental y austral. Sin genomas antiguos de allí, se pintan sobre los lemande de Camerún (gente de hoy de lengua bantú). |
| bereberes | Iberia (las Canarias, que la AADR pone en España) y norte de África | norte de África | 22 de sus 25 personas se parecen más al Neolítico de Marruecos. El norte de África no tiene mezcla propia: siguen de candidatos en Iberia e Italia. Se pintan sobre Argelia (las Canarias cuentan como Iberia por su país en la AADR). |
| griegos | Italia (Hímera), Iberia (Ampurias), Europa del Este (Quersoneso) y Balcanes | Balcanes | Colonos: de sus 21 personas, 10 se parecen más a gente de los Balcanes y el Egeo, y ningún otro sitio pasa de 4. Se pintan sobre Macedonia del Norte. |
| sármatas | Europa del Este, Europa central (Hungría), Irán y Asia central (Kazajistán) y el Cáucaso | Europa del Este | Pueblo de las estepas entre el Volga y los Urales: 33 de sus 40 personas se parecen más a gente de las estepas, del mar Negro a Siberia, y los de Hungría, sobre todo a los escitas de Ucrania. Se pintan sobre Rusia. |
| sakas | Irán y Asia central, Asia oriental (Xinjiang) y Siberia (Tuvá) | Irán y Asia central | Pueblo de las estepas de Kazajistán y el Tian Shan; los de Jotán (Xinjiang) son de su misma gente (Kumar et al. 2022, *Science* 376:62). Se pintan sobre Kazajistán y Kirguistán. |
| escitas | Europa del Este y Europa central (Hungría) | Europa del Este | Pueblo de las estepas del mar Negro (40 de 50 personas). |
| tracios | Balcanes y Europa del Este (Ucrania) | Balcanes | 16 de sus 17 personas se parecen más a gente de los Balcanes. |
| tarand (fineses y bálticos) | norte de Europa y Europa del Este (Ingria) | norte de Europa | Cultura del Báltico oriental (16 de 24 personas). |
| otros germanos | Europa central, Italia y Balcanes (longobardos), Europa del Este (godos de Crimea) | Europa central y occidental | Pueblos llegados del centro y el norte de Europa. Dudoso entre Europa central y el norte de Europa: 25 de sus 40 personas se parecen más a la gente de Escandinavia de la Edad del Hierro. |
| persas | Irán, Oriente Próximo (Turquía) y sin país (aqueménidas) | Irán y Asia central | 10 de sus 12 personas. |
| turcos | Siberia y Mongolia, Irán y Asia central | Siberia y Mongolia | El primer jaganato túrquico es de Mongolia. |
| Sargat | Siberia y Mongolia, Europa del Este | Siberia y Mongolia | Cultura de la estepa boscosa del oeste de Siberia (11 de 14 personas halladas allí). |
| urarteos | Cáucaso (Armenia) y Oriente Próximo (Turquía) | Cáucaso | 19 de sus 20 personas. Región sin mezcla propia: siguen de candidatos en Oriente Próximo. |
| romanos de los Balcanes | Balcanes y Europa central (Eslovenia) | Balcanes | |
| chamorros (latte) | Oceanía y Norteamérica (las Marianas del Norte, que la AADR pone en EE. UU.) | Oceanía | |
| Antiguo Mar de Bering | Europa del Este (error de la tabla de regiones con el meridiano 180) | Siberia y Mongolia | Arreglado en la tabla (`world_regions.tsv`), no es un cambio de la regla. |

### Sin decidir (se quedan donde se hallaron)

- **ávaros** (Europa central y occidental, y Balcanes): su élite del siglo VI venía de Mongolia (Gnecchi-Ruscone et al. 2022, *Cell*
  185:1402), pero de las 45 personas que usa la mezcla solo 2 se parecen más a gente de Mongolia; las demás, a gente de la cuenca de los
  Cárpatos y los Balcanes (31) o de las estepas del mar Negro (7). Su ADN en la referencia es sobre todo de allí. Nuevo candidato de Europa
  central y occidental; siguen siéndolo de los Balcanes y Europa del Este. Si se quiere su origen en Mongolia, serían candidatos de
  Siberia y Mongolia (12 candidatos allí).
- **hunos** (Europa central y occidental, e Irán y Asia central): de sus 32 personas, 7 se parecen más a gente de Mongolia y el Altái, 6 a
  la de Kazajistán, 8 a la de las estepas del mar Negro y 9 a la de Europa central (Maróti et al. 2022). Nuevo candidato de Europa
  central y occidental.
- **eslavos** (Europa central y occidental, y Balcanes): sus artículos los hacen venir del este de Europa, pero los componentes no los
  separan de los germanos de su época y la AADR no tiene genomas de su tierra de origen para pintarlos allí.
- **púnicos** (Italia, norte de África, Iberia): su ADN es sobre todo el de Sicilia y el Egeo, con poco de Levante (Ringbauer et al. 2025,
  *Nature*): un pueblo de todo el Mediterráneo central.
- **xianbei** (Asia oriental y Siberia y Mongolia): con menos de 5 personas en la AADR v66, no salen.

### Candidatos nuevos

- **Europa central y occidental**: ávaros y hunos (hallados en Hungría; antes su pueblo no podía salir en la mezcla de su zona).
- **Asia oriental**: Nepal (Mustang) y lapita.

Las zonas sin mezcla propia (Cáucaso, norte de África, África occidental y central) no ganan ni pierden candidatos.

Europa central y occidental pasa de 9 a 11 candidatos en «Todas las épocas» (9 y 10 en época romana y en la Antigüedad tardía); Asia
oriental lista 12, de los que 10 tienen bastantes personas en la AADR v66. Ninguna zona pasa de 11 candidatos con bastantes personas, en
ninguna época (lo cuenta `accuracy ancient origins`). El análisis tarda lo mismo (ver docs/aciertos-origen.md, «Tiempo y descargas»).

**Efecto en la medida de aciertos** (docs/aciertos-origen.md, 2.3; 119 personas antiguas apartadas, con el chip): con la mezcla de su
época y su zona, el pueblo con más parte es el suyo el 74 % de las veces (antes, 67 %; las Fiables, 74 % frente a 68 %), y su pueblo es
candidato siempre (antes faltaba en el 6 %); con la de todas las épocas, el 59 % (antes, 54 %). Las mezclas mundiales no cambian.

### Lo que sigue igual

Los pueblos que se formaron donde se hallaron siguen allí aunque sus personas se parezcan a gente de otra zona por una ascendencia mucho más
antigua: los romanos (los componentes los acercan al Mediterráneo oriental, por la inmigración a Roma; Antonio et al. 2019), Swat y
Roopkund (agricultores de Irán y gente de la estepa de hace miles de años), los bactrianos y kushanos, los aleutianos, los pastores del
este de África, Tailandia, Dong Son, Palaos y los saudeleur (pobladores de hace miles de años de esas tierras).

Dos cosas de la AADR que hacen que una parte de un pueblo no se pinte: las Canarias figuran como España (Iberia) y las Marianas del Norte
como EE. UU. (Norteamérica).
