# Pueblos de la historia por épocas

En la pestaña «Pueblos de la historia», el selector de épocas de arriba cambia la mezcla: con una época elegida, la mezcla mundial y la de
cada una de las 11 zonas se calculan solo con la gente que vivió en esa época, y el globo pinta las zonas de esos pueblos en esa época (decidido
por el autor el 26-nov: «como MyHeritage: eliges una época y el mapa te los pinta»). El método y la regla de elección son los de siempre
(qpAdm por rotación, Harney et al. 2021), y la fiabilidad (Fiable / Con dudas / Poco fiable) sale igual que siempre del valor p.

«Todas las épocas» sigue siendo la mezcla de antes, sin ningún cambio: los mismos pueblos, las mismas personas y los mismos resultados
(comprobado comparando el informe entero antes y después en HG00124 y HG01631).

El código está en `crates/dna-ancient/src/eras.rs` (las épocas), `peoples.rs` (los pueblos, con sus artículos en los comentarios) y
`lib.rs` (`fit_by_era`).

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
| galos (galorromanos) | `France_GrandEst_LateAntiquity_ImperialRoman_Roman`, `France_GrandEst_LateAntiquity_Roman`, `France_Camp_du_Chateau_LateAntiquity`, `Belgium_Roman` (Tongeren, Galia Bélgica) | Antonio et al. 2024, *eLife*; McColl et al. 2025, bioRxiv; Veselka et al. 2024, *Antiquity* |
| romanos | el resto de la Italia romana (Pompeya, las Marcas, Cerdeña, Sicilia, Toscana) y la Italia de la Antigüedad tardía (`Italy_Lazio_LateAntiquity_Roman`, `Italy_Pesaro_LateAntiquity`, `Italy_Basilicata_LateAntiquity_Roman`) | Pilli et al. 2024; Antonio et al. 2024; Marcus et al. 2020; Ringbauer et al. 2025; Posth et al. 2021; Ravasini et al. 2024 |
| francos | `Germany_AltInden_EarlyMedieval` (cementerio merovingio de Renania) | Gretzinger et al. 2022, *Nature* 610:112 |
| otros germanos | `Slovakia_MigrationPeriod`, `Serbia_MigrationPeriod_Gepids`, `Czechia_Luzice_MigrationPeriod_Lombards`, `Germany_Altheim_EarlyMedieval` | Antonio et al. 2024; Olalde et al. 2023; McColl et al. 2025; Veeramah et al. 2018 |
| fineses y bálticos | `Lithuania_MigrationPeriod`, `Finland_Levanluhta` | Damgaard et al. 2018; Lamnidis et al. 2018 |
| sármatas | `Hungary_Kiskundorozsma_MigrationPeriod_Sarmatian`, `Hungary_Roman_Transtisza_Sarmatian`, `Ukraine_Liubivka_Classical_Sarmatian` | McColl et al. 2025; Gnecchi-Ruscone et al. 2022; Saag et al. 2025 |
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
| nórdicos antes de los vikingos | 19 etiquetas de Dinamarca, Escania y Noruega de la Edad del Hierro romana y de las migraciones (Alken Enge, Simonsborg, Sandby borg…) | islas británicas, Europa central y occidental, norte de Europa | McColl et al. 2025; Margaryan et al. 2020; Rodríguez-Varela et al. 2023 |
| sajones del continente | 8 etiquetas «Saxon» de Baja Sajonia y los Países Bajos | las mismas tres | Gretzinger et al. 2022; Akbari et al. 2026 |
| frisones y otros pueblos del delta del Rin | `Netherlands_ValkenburgMarktveld_Roman` (y `_EarlyRoman`), `Netherlands_Roman`, `Netherlands_Hogebeintum_IA_Frisian`, `Netherlands_Oosterbeintum_IA_Frisian` | las mismas tres | McColl et al. 2025; Patterson et al. 2022 |
| armenios de la Antigüedad | `Armenia_Beniamin_Antiquity`, `Armenia_Aghitu_Antiquity`, `Armenia_Sarukhan_Antiquity`, `Armenia_Beniamin_EarlyMedieval` | Oriente Próximo | Lazaridis et al. 2022; Antonio et al. 2024 |
| kangju | `Kazakhstan_Kangju`, `Kazakhstan_LIA` (el mismo yacimiento, Konyrtobe) | Irán y Asia central | Damgaard et al. 2018; Gnecchi-Ruscone et al. 2021 |
| cultura de Riazán-Oka | `Russia_Roman_RyazanOka` | Europa del Este | Peltola et al. 2023 |
| pueblos arcaicos de Cuba | `Cuba_PreCeramic` | América | Nägele et al. 2020 |
| gente del altiplano de Bogotá (periodo Herrera) | `Colombia_LagunadeLaHerrera_Formative` | América | Krettek et al. 2025 |

Para el pueblo de Valkenburg no hay un nombre seguro (el poblado está en tierra de cananefates, no de frisones), por eso el nombre es
descriptivo. A la cultura de Riazán-Oka se la suele relacionar con los fineses del Volga, pero el nombre es el de la cultura.

### Etiquetas que se quedan fuera

- `England_EarlyMedieval` (32 personas de la Antigüedad tardía): mezcla de britanos y anglosajones sin atribución propia.
- `Kyrgyzstan_TianShan_Kenkol` (18, Damgaard et al. 2018) y `Ukraine_Classical` (10, Járkov; Saag et al. 2025): no he comprobado a qué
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
