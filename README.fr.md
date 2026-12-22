# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · **Français** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![L’analyse Origines d’OfflineDNAAnalyzer : un globe avec les pays colorés selon la part du génome qui ressemble à chaque population](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer lit le fichier de données brutes que vous téléchargez après un test ADN grand public (23andMe, AncestryDNA, MyHeritage et d’autres) et l’interprète sur votre propre ordinateur. Votre fichier n’est envoyé nulle part : le programme ne se connecte à internet que pour télécharger les bases de données scientifiques publiques que vous choisissez, depuis leurs sources d’origine, et pour vérifier s’il en existe de nouvelles versions.

C’est un programme de bureau gratuit pour Windows et Linux, écrit en Rust avec [Tauri](https://tauri.app/). **Téléchargez-le sur [offlinednaanalyzer.com](https://offlinednaanalyzer.com/fr/download/)**, ou depuis les [versions publiées](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) de ce dépôt.

> [!IMPORTANT]
> **OfflineDNAAnalyzer n’est pas un dispositif médical et ses résultats ne constituent pas un diagnostic.** Sa finalité est uniquement informative. Les puces ADN grand public font des erreurs, surtout avec les variants rares. Tout ce qui pourrait compter pour votre santé doit être confirmé par un test clinique et discuté avec un médecin ou un conseiller en génétique avant d’agir. Le programme est fourni tel quel, sans aucune garantie, et ses auteurs déclinent toute responsabilité pour les décisions prises sur la base de ses résultats.

## Ce qu’il analyse

Le programme propose onze analyses.

| Analyse | Ce qu’elle montre | Sources principales |
|---|---|---|
| Santé | Les variants liés à des maladies, classés selon la fiabilité de chaque résultat (Fiable, Un doute, Peu fiable), et des marqueurs bien connus comme APOE, le facteur V Leiden, HFE, l’alpha-1 antitrypsine, la lactase et le groupe sanguin ABO, ainsi que des variants hérités des Néandertaliens dont l’effet sur la santé a été étudié (COVID-19 grave, diabète de type 2, douleur…). Un rapport peut être imprimé ou enregistré en PDF pour l’apporter à un médecin. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, liste de gènes ACMG SF v3.3 |
| Médicaments | Comment vos variants peuvent modifier la réponse aux médicaments (efficacité, dose et effets secondaires), telle que la décrivent les recommandations cliniques de pharmacogénétique. | CPIC, DPWG, ClinPGx, ClinVar |
| Risque polygénique | Comment vos variants s’additionnent pour 32 maladies et caractères courants, par comparaison avec les 2 504 personnes de 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Caractères | La couleur des cheveux et de la peau avec les modèles HIrisPlex-S, et des caractères qui dépendent de quelques gènes (caféine, alcool, goût amer, cérumen et autres), chacun avec la solidité de ses preuves. | HIrisPlex-S, GWAS Catalog |
| Néandertal et Denisova | Environ quelle part de votre ADN vient des Néandertaliens et des Denisoviens, les segments archaïques que vous portez et les variants archaïques étudiés avec leur effet (ceux qui concernent la santé sont dans Santé). | Résultats de Sprime, génomes de Vindija et de Denisova |
| Origines | La part de votre génome qui ressemble à chaque groupe de peuples actuels du monde, et les peuples qui vous ressemblent le plus, sur un globe. | 1000 Genomes, HGDP, SGDP |
| Populations anciennes | Vos parts de chasseurs-cueilleurs occidentaux, d’agriculteurs d’Anatolie et de pasteurs des steppes, et les groupes et personnes anciens dont l’ADN ressemble le plus au vôtre, avec leur date et leur lieu sur un globe. Se ressembler n’est pas descendre d’eux. | Allen Ancient DNA Resource (AADR) |
| Vos caractères dans l’histoire | Pour des variants bien étudiés avec un effet visible (yeux, peau, lactase, alimentation, immunité) : ce que vous portez, quand et avec quels peuples chaque allèle est arrivé dans chaque région du monde selon les articles, et sa fréquence à chaque période dans les génomes anciens. | AADR, 1000 Genomes, études publiées |
| Haplogroupes | Les lignées maternelle (mitochondriale) et paternelle (chromosome Y), quand le fichier contient ces marqueurs, avec l’endroit où chaque branche principale est apparue, sur un globe. | PhyloTree, YFull YTree, YBrowse |
| Famille et couple | Avec les fichiers d’autres personnes qui vous ont donné leur permission (votre conjoint, vos parents, frères et sœurs ou autres parents) : porteurs des mêmes maladies récessives, vos deux copies séparées, et la parenté et l’ADN que partage chaque paire. | ClinVar, ClinGen, GenCC |
| Extras | La consanguinité (segments d’homozygotie), les chromosomes sexuels, ce qu’apporte l’imputation et ce qui a changé pour vous dans une nouvelle version de ClinVar. | Les bases de données des autres analyses, carte génétique HapMap |

La plupart des analyses peuvent aussi s’exécuter avec **imputation**, qui déduit les positions que votre puce ne lit pas à partir des génomes de référence de 1000 Genomes. Elle est facultative et plus lente, et tout ce qui est déduit est signalé comme tel et compté comme peu fiable.

## Votre fichier

Le programme ouvre les fichiers de données brutes de 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA et LivingDNA, les fichiers VCF et de simples tableaux de quatre ou cinq colonnes : bruts, compressés avec gzip (`.gz`) ou dans un `.zip`, tels que vous les avez téléchargés. Il reconnaît le génome de référence du fichier (GRCh36, GRCh37 ou GRCh38) et, avec les tables de conversion de l’UCSC, convertit les positions vers GRCh37 lorsqu’une analyse en a besoin.

## Vie privée et connexion à internet

- Votre fichier ADN est lu sur votre ordinateur et n’est jamais envoyé nulle part. Il n’y a ni compte utilisateur, ni publicité, ni statistiques d’utilisation, ni télémétrie.
- Le programme ne se connecte à internet que pour télécharger les bases de données que vous choisissez et pour vérifier, quand vous le demandez, si elles ont de nouvelles versions. La fenêtre du programme elle-même n’a aucun accès au réseau.
- Si vous le souhaitez, le programme conserve le fichier ouvert et ses résultats entre deux sessions, pour que vous n’ayez pas à le réanalyser. Ils sont chiffrés avec un mot de passe de votre choix (Argon2id et XChaCha20-Poly1305), ou conservés sans chiffrement seulement si vous le demandez. Ouvrir un autre fichier, fermer celui-ci ou désactiver l’option les supprime.

Les [conditions d’utilisation](ui/src/legal/fr/terms.md) et la [politique de confidentialité](ui/src/legal/fr/privacy.md) se trouvent aussi dans le programme, dans toutes les langues.

## Bases de données

Aucune base de données n’est fournie avec le programme. Sur la page **Bases de données**, chaque analyse liste les bases de données publiques qu’elle utilise ; vous téléchargez chacune, depuis sa source d’origine, seulement quand vous voulez cette analyse, et le programme la traite sur votre ordinateur. Chaque base de données peut être conservée dans son propre dossier, sur n’importe quel disque.

Les tailles varient beaucoup. Les bases de données dont la plupart des analyses ont besoin sont petites, de quelques mégaoctets à quelques centaines. Le risque polygénique et l’imputation nécessitent les génomes de référence de 1000 Genomes, environ 15 Go à télécharger et 3 Go une fois traités. Les plus grandes bases de données facultatives (CADD, gnomAD et les génomes archaïques) pèsent de 50 à 85 Go chacune à télécharger, et beaucoup moins une fois traitées.

Certaines bases de données n’autorisent qu’un usage non commercial (CADD) ou interdisent de vendre leurs données (ClinPGx). Le programme l’indique avant chaque téléchargement. La licence de chaque base de données figure dans [NOTICE](NOTICE).

## Langues

L’interface est disponible en 26 langues. Elle suit la langue du système et peut être changée sur la première page. Certains textes des bases de données s’affichent en anglais.

## Compiler à partir des sources

Pour compiler le programme, il vous faut :

- Sous Windows : Windows 11 (qui inclut l’environnement Microsoft Edge WebView2) et les Microsoft C++ Build Tools (la charge de travail « Développement Desktop en C++ »).
- Sous Linux : les bibliothèques dont Tauri a besoin. Sous Debian, Ubuntu ou Mint : `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) via rustup : le dépôt fixe la version (1.99.0) dans `rust-toolchain.toml`, et rustup l’installe au premier usage.
- [Node.js](https://nodejs.org/) 22.12 ou plus récent.

Il a été testé sous Windows 11 et Linux Mint. Ensuite, depuis la racine du dépôt (dans PowerShell sous Windows) :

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

Sous Linux, `ui/node_modules/.bin/tauri dev`. Pour construire les installateurs (`src-tauri/tauri.conf.json` liste les cibles), utilisez `build` au lieu de `dev`.

## Dons

OfflineDNAAnalyzer est gratuit et ne contient pas de publicité. S’il vous est utile et que vous souhaitez aider à le maintenir, vous pouvez faire un don par [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) ou par [GitHub Sponsors](https://github.com/sponsors/javimentallab). Le don est volontaire et ne constitue pas le prix du programme : il ne donne droit à aucune fonctionnalité, assistance, mise à jour ni garantie supplémentaire.

## Contribuer et sécurité

Bogues, idées et modifications : voir [CONTRIBUTING.md](CONTRIBUTING.md). Ne joignez jamais votre fichier ADN ni vos résultats à un ticket : les tickets sont publics. Les problèmes de sécurité se signalent en privé via [SECURITY.md](SECURITY.md).

## Licence

OfflineDNAAnalyzer est un code source disponible sous la [PolyForm Noncommercial License 1.0.0](LICENSE) : vous pouvez l’utiliser, le modifier et le partager à toute fin non commerciale. Les licences des bibliothèques, données et bases de données qu’il utilise figurent dans [NOTICE](NOTICE), et les textes des licences des bibliothèques intégrées au programme se trouvent dans [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), que les installateurs incluent.
