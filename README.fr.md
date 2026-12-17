# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Français**

OfflineDNAAnalyzer lit le fichier de données brutes que vous téléchargez après un test ADN grand public (23andMe, AncestryDNA, MyHeritage et d’autres) et l’interprète sur votre propre ordinateur. Votre fichier n’est envoyé nulle part : le programme ne se connecte à internet que pour télécharger les bases de données scientifiques publiques que vous choisissez, depuis leurs sources d’origine, et pour vérifier s’il en existe de nouvelles versions.

C’est un programme de bureau pour Windows, écrit en Rust avec [Tauri](https://tauri.app/). Une version pour Linux est prévue.

> [!IMPORTANT]
> **OfflineDNAAnalyzer n’est pas un dispositif médical et ses résultats ne constituent pas un diagnostic.** Les puces ADN grand public font des erreurs, surtout avec les variants rares. Tout ce qui pourrait compter pour votre santé doit être confirmé par un test clinique et discuté avec un médecin ou un conseiller en génétique avant d’agir. Le programme est fourni tel quel, sans aucune garantie, et ses auteurs déclinent toute responsabilité pour les décisions prises sur la base de ses résultats.

## Ce qu’il analyse

Le programme propose dix analyses.

| Analyse | État | Ce qu’elle montre | Sources principales |
|---|---|---|---|
| Santé | Disponible | Les variants liés à des maladies, classés selon la fiabilité de chaque résultat (Fiable, Un doute, Peu fiable), et des marqueurs bien connus comme APOE, le facteur V Leiden, HFE, l’alpha-1 antitrypsine, la lactase et le groupe sanguin ABO, ainsi que des variants hérités des Néandertaliens dont l’effet sur la santé a été étudié (COVID-19 grave, diabète de type 2, douleur…). Un rapport peut être imprimé ou enregistré en PDF pour l’apporter à un médecin. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, liste de gènes ACMG SF v3.3 |
| Médicaments | Disponible | Comment vos variants peuvent modifier la réponse aux médicaments (efficacité, dose et effets secondaires), telle que la décrivent les recommandations cliniques de pharmacogénétique. | CPIC, DPWG, ClinPGx, ClinVar |
| Risque polygénique | Disponible | Comment vos variants s’additionnent pour 32 maladies et caractères courants, par comparaison avec les 2 504 personnes de 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Caractères | Disponible | La couleur des yeux, des cheveux et de la peau avec les modèles HIrisPlex-S, et des caractères qui dépendent de quelques gènes (caféine, alcool, goût amer, cérumen et autres), chacun avec la solidité de ses preuves. | HIrisPlex-S, GWAS Catalog |
| Néandertal et Denisova | Disponible | Environ quelle part de votre ADN vient des Néandertaliens et des Denisoviens, les segments archaïques que vous portez et les variants archaïques étudiés avec leur effet (ceux qui concernent la santé sont dans Santé). | Résultats de Sprime, génomes de Vindija et de Denisova |
| Extras | Disponible | La consanguinité (segments d’homozygotie), les chromosomes sexuels, la parenté avec le fichier d’un parent, ce qu’apporte l’imputation et ce qui a changé pour vous dans une nouvelle version de ClinVar. | Les bases de données des autres analyses, carte génétique HapMap |
| Origines | Disponible | La part de votre génome qui ressemble à chaque groupe de peuples actuels du monde, et les peuples qui vous ressemblent le plus, sur un globe. | 1000 Genomes, HGDP, SGDP |
| Populations anciennes | Disponible | Vos parts de chasseurs-cueilleurs occidentaux, d’agriculteurs d’Anatolie et de pasteurs des steppes, et les groupes et personnes anciens dont l’ADN ressemble le plus au vôtre, avec leur date et leur lieu sur un globe. Se ressembler n’est pas descendre d’eux. | Allen Ancient DNA Resource (AADR) |
| Vos caractères dans l’histoire | Disponible | Pour des variants bien étudiés avec un effet visible (yeux, peau, lactase, alimentation, immunité) : ce que vous portez, quand et avec quels peuples chaque allèle est arrivé dans chaque région du monde selon les articles, et sa fréquence à chaque période dans les génomes anciens. | AADR, 1000 Genomes, études publiées |
| Haplogroupes | Disponible | Les lignées maternelle (mitochondriale) et paternelle (chromosome Y), quand le fichier contient ces marqueurs, avec l’endroit où chaque branche principale est apparue, sur un globe. | PhyloTree, YFull YTree, YBrowse |

Toutes les analyses sauf Haplogroupes peuvent aussi s’exécuter avec **imputation**, qui déduit les positions que votre puce ne lit pas à partir des génomes de référence de 1000 Genomes. Elle est facultative et plus lente, et tout ce qui est déduit est signalé comme tel et compté comme peu fiable.

## Votre fichier

Le programme ouvre les fichiers de données brutes de 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA et LivingDNA, les fichiers VCF et de simples tableaux de quatre ou cinq colonnes : bruts, compressés avec gzip (`.gz`) ou dans un `.zip`, tels que vous les avez téléchargés. Il reconnaît le génome de référence du fichier (GRCh36, GRCh37 ou GRCh38) et, avec les tables de conversion de l’UCSC, convertit les positions vers GRCh37 lorsqu’une analyse en a besoin.

## Vie privée et connexion à internet

- Votre fichier ADN est lu sur votre ordinateur et n’est jamais envoyé nulle part.
- Le programme ne se connecte à internet que pour télécharger les bases de données que vous choisissez et vérifier si elles ont de nouvelles versions. La fenêtre du programme elle-même n’a aucun accès au réseau.
- Si vous le souhaitez, le programme conserve le fichier ouvert et ses résultats entre deux sessions, pour que vous n’ayez pas à le réanalyser. Ils sont stockés sans chiffrement dans le dossier de réglages du programme. Ouvrir un autre fichier, fermer celui-ci ou désactiver l’option les supprime.

## Bases de données

Aucune base de données n’est fournie avec le programme. Sur la page **Bases de données**, chaque analyse liste les bases de données publiques qu’elle utilise ; vous téléchargez chacune, depuis sa source d’origine, seulement quand vous voulez cette analyse, et le programme la traite sur votre ordinateur. Chaque base de données peut être conservée dans son propre dossier, sur n’importe quel disque.

Les tailles varient beaucoup. Les bases de données dont la plupart des analyses ont besoin sont petites, de quelques mégaoctets à quelques centaines. Le risque polygénique et l’imputation nécessitent les génomes de référence de 1000 Genomes, environ 15 Go à télécharger et 3 Go une fois traités. Les plus grandes bases de données facultatives (CADD, gnomAD et les génomes archaïques) pèsent de 50 à 85 Go chacune à télécharger, et beaucoup moins une fois traitées.

Certaines bases de données n’autorisent qu’un usage non commercial (CADD) ou interdisent de vendre leurs données (ClinPGx, y compris pour les recommandations du DPWG qu’elle publie). Le programme l’indique avant chaque téléchargement. La licence de chaque base de données figure dans [NOTICE](NOTICE).

## Langues

L’interface est disponible en 26 langues. Elle suit la langue du système et peut être changée sur la première page. Certains textes des bases de données s’affichent en anglais.

## Compiler à partir des sources

Il n’existe pas encore d’installateurs prêts à l’emploi. Pour compiler le programme sous Windows, il vous faut :

- Windows 11 (le seul système testé jusqu’à présent), qui inclut l’environnement Microsoft Edge WebView2 ;
- les Microsoft C++ Build Tools (la charge de travail « Développement Desktop en C++ ») ;
- [Rust](https://rustup.rs/) via rustup : le dépôt fixe la version (1.99.0) dans `rust-toolchain.toml`, et rustup l’installe au premier usage ;
- [Node.js](https://nodejs.org/) 22.12 ou plus récent.

Ensuite, depuis la racine du dépôt, dans PowerShell :

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Pour lancer le programme en mode développement, également depuis la racine du dépôt :

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Pour construire l’installateur (`src-tauri/tauri.conf.json` liste les cibles) :

```powershell
ui\node_modules\.bin\tauri.cmd build
```

## Contribuer et sécurité

Bogues, idées et modifications : voir [CONTRIBUTING.md](CONTRIBUTING.md). Ne joignez jamais votre fichier ADN ni vos résultats à un ticket : les tickets sont publics. Les problèmes de sécurité se signalent en privé via [SECURITY.md](SECURITY.md).

## Licence

OfflineDNAAnalyzer est un code source disponible sous la [PolyForm Noncommercial License 1.0.0](LICENSE) : vous pouvez l’utiliser, le modifier et le partager à toute fin non commerciale. Les licences des bibliothèques, données et bases de données qu’il utilise figurent dans [NOTICE](NOTICE), et les textes des licences des bibliothèques intégrées au programme se trouvent dans [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), que les installateurs incluent.
