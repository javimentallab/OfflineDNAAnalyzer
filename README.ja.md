# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![OfflineDNAAnalyzerの「祖先」の解析: ゲノムが各集団にどのくらい似ているかで国を色分けした地球儀](web/static/app-ancestry.jpg)

OfflineDNAAnalyzerは、個人向けのDNA検査(23andMe、AncestryDNA、MyHeritageなど)からダウンロードした生のDNAファイルを読み込み、あなた自身のコンピューター上で解釈します。ファイルはどこにもアップロードされません。プログラムがインターネットに接続するのは、あなたが選んだ公開の科学データベースを元の提供元からダウンロードするときと、その新しいバージョンがあるか確認するときだけです。

Rustで書かれ、[Tauri](https://tauri.app/)を使った、WindowsとLinux用の無料のデスクトッププログラムです。**[offlinednaanalyzer.com](https://offlinednaanalyzer.com/ja/download/)からダウンロードしてください**。このリポジトリの[リリース](https://github.com/javimentallab/OfflineDNAAnalyzer/releases)からも入手できます。

> [!IMPORTANT]
> **OfflineDNAAnalyzerは医療機器ではなく、その結果は診断ではありません。** その目的は、情報提供のみです。一般向けのDNAチップは、とくにまれなバリアントで誤りを起こすことがあります。健康に関わりそうな結果は、行動に移す前に、必ず臨床検査で確認し、医師または遺伝カウンセラーに相談してください。このプログラムは現状のまま提供され、いかなる保証もありません。結果をもとにした判断について、作者は一切の責任を負いません。

## 何を解析するか

プログラムには、11の解析があります。

| 解析 | 示すもの | 主な情報源 |
|---|---|---|
| 健康 | 病気に関係するバリアントを、各結果の信頼性(信頼できる、やや疑わしい、信頼できない)で並べたもの。APOE、第V因子ライデン、HFE、α1アンチトリプシン、ラクターゼ、ABO式血液型などのよく知られたマーカー。健康への影響が研究されている、ネアンデルタール人から受け継いだバリアント(重症COVID-19、2型糖尿病、痛みなど)。レポートは、印刷またはPDFとして保存して、医師のところに持って行けます。 | ClinVar、ClinGen、Orphanet、AlphaMissense、CADD、gnomAD、1000 Genomes、ACMG SF v3.3の遺伝子リスト |
| 薬 | あなたのバリアントが、薬への反応(効果、用量、副作用)をどう変えるかを、臨床の薬理遺伝学ガイドラインの記述にもとづいて示します。 | CPIC、DPWG、ClinPGx、ClinVar |
| 多遺伝子リスク | 一般的な32の病気と形質について、あなたのバリアントがどう足し合わさるかを、1000 Genomesの2,504人と比べて示します。 | PGS Catalog、1000 Genomes |
| 形質 | HIrisPlex-Sモデルによる髪と肌の色と、少数の遺伝子に依存する形質(カフェイン、アルコール、苦味、耳あかなど)を、それぞれの根拠の強さとともに示します。 | HIrisPlex-S、GWAS Catalog |
| ネアンデルタール人とデニソワ人 | あなたのDNAのおおよそどのくらいがネアンデルタール人とデニソワ人に由来するか、あなたが持つ古代型の領域、そして影響が研究されている古代型バリアントとその影響(健康に関するものは「健康」にあります)。 | Sprimeの結果、ヴィンディヤとデニソワのゲノム |
| 祖先 | あなたのゲノムのどのくらいが、世界の現代の各民族グループに似ているか、そして最もよく似た民族を、地球儀上で示します。 | 1000 Genomes、HGDP、SGDP |
| 古代の集団 | 西ヨーロッパの狩猟採集民、アナトリアの農耕民、草原の牧畜民のあなたの割合と、あなたのDNAに最も似た古代のグループと人々を、年代と場所とともに地球儀上で示します。似ていることは、その子孫であることとは違います。 | Allen Ancient DNA Resource(AADR) |
| 歴史の中のあなたの形質 | 見た目に影響のある、よく研究されたバリアント(目、肌、ラクターゼ、食事、免疫)について、あなたが持つもの、論文によると各アレルがいつ、どの民族とともに世界の各地域に到達したか、古代ゲノムで各時代にどのくらい一般的だったかを示します。 | AADR、1000 Genomes、公表された研究 |
| ハプログループ | ファイルにそのマーカーがあれば、母系(ミトコンドリア)と父系(Y染色体)の系統と、各主要な枝がどこで生まれたかを、地球儀上で示します。 | PhyloTree、YFull YTree、YBrowse |
| 家族とパートナー | あなたに許可を与えたほかの人(パートナー、両親、きょうだい、その他の血縁者)のファイルを使って、共通して保因者である劣性遺伝の病気、あなたの2つのコピーを分けたもの、そして各ペアの血縁関係と共有するDNAを示します。 | ClinVar、ClinGen、GenCC |
| おまけ | 近親婚(ホモ接合領域)、性染色体、インピュテーションが加えるもの、新しいClinVarのリリースであなたにとって何が変わったか。 | ほかの解析のデータベース、HapMap遺伝地図 |

ほとんどの解析は、**インピュテーション**を使って実行することもできます。これは、チップが読み取らない位置を、1000 Genomesの参照ゲノムから推定するものです。任意で、時間がかかり、推定されたものはすべてそう印が付き、信頼できないものとして数えられます。

## あなたのファイル

プログラムは、23andMe、AncestryDNA、MyHeritage、FamilyTreeDNA、LivingDNAの生データファイル、VCFファイル、4列または5列の単純な表を開きます。通常のファイル、gzip(`.gz`)で圧縮したもの、`.zip`に入ったもののいずれも、ダウンロードしたままで使えます。ファイルの参照ゲノム(GRCh36、GRCh37、GRCh38)を認識し、UCSCの変換表を使って、解析に必要な場合は、位置をGRCh37に移します。

## プライバシーとインターネット接続

- あなたのDNAファイルは、あなたのコンピューター上で読み込まれ、どこにも送信されません。ユーザーアカウント、広告、アクセス解析、テレメトリーはありません。
- プログラムがインターネットに接続するのは、あなたが選んだデータベースをダウンロードするときと、あなたが求めたときに、その新しいバージョンがあるか確認するときだけです。プログラムのウィンドウ自体には、ネットワークへのアクセスがありません。
- ご希望であれば、プログラムは、開いているファイルとその結果をセッションの間も保持するため、もう一度解析する必要がありません。それらは、あなたが選んだパスワードで暗号化されます(Argon2idとXChaCha20-Poly1305)。暗号化せずに保存されるのは、あなたがそう指定した場合だけです。別のファイルを開くか、このファイルを閉じるか、このオプションをオフにすると、削除されます。

[利用規約](ui/src/legal/ja/terms.md)と[プライバシーポリシー](ui/src/legal/ja/privacy.md)は、プログラムの中にも、すべての言語で用意されています。

## データベース

プログラムには、データベースは付属していません。**データベース**のページに、各解析が使う公開データベースが一覧表示されます。その解析を使いたいときにだけ、それぞれを元の提供元からダウンロードし、プログラムがあなたのコンピューター上で処理します。各データベースは、それぞれ専用のフォルダーに、どのディスクにでも保存できます。

サイズは大きく異なります。ほとんどの解析に必要なデータベースは小さく、数メガバイトから数百メガバイトです。多遺伝子リスクとインピュテーションには、1000 Genomesの参照ゲノムが必要で、ダウンロードは約15 GB、処理後は3 GBです。最大の任意のデータベース(CADD、gnomAD、古代型ゲノム)は、ダウンロードが各50〜85 GBで、処理後ははるかに小さくなります。

一部のデータベースは、非商用の利用だけを許可していたり(CADD)、そのデータの販売を禁じていたり(ClinPGx)します。プログラムは、各ダウンロードの前にそれを表示します。すべてのデータベースのライセンスは、[NOTICE](NOTICE)に一覧があります。

## 言語

インターフェースは26言語に対応しています。システムの言語を使い、最初のページで変更できます。データベースの一部のテキストは英語で表示されます。

## ソースからのビルド

プログラムをビルドするには、次のものが必要です。

- Windowsの場合: Windows 11(Microsoft Edge WebView2ランタイムが含まれています)と、Microsoft C++ Build Tools(「C++ によるデスクトップ開発」ワークロード)。
- Linuxの場合: Tauriが必要とするライブラリ。Debian、Ubuntu、Mintでは: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`。
- rustup経由の[Rust](https://rustup.rs/)。リポジトリは、`rust-toolchain.toml`でバージョン(1.99.0)を固定しており、rustupが初回の使用時にそれをインストールします。
- [Node.js](https://nodejs.org/) 22.12以降。

Windows 11とLinux Mintで動作を確認しています。そのあと、リポジトリのルートで(WindowsではPowerShellから)次を実行します。

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

開発モードでプログラムを実行するには、同じくリポジトリのルートで次を実行します。

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Linuxでは、`ui/node_modules/.bin/tauri dev`です。インストーラーをビルドするには(`src-tauri/tauri.conf.json`に対象が記載されています)、`dev`の代わりに`build`を使います。

## 寄付

OfflineDNAAnalyzerは無料で、広告はありません。役に立ったと感じ、維持を支えたい場合は、[PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU)または[GitHub Sponsors](https://github.com/sponsors/javimentallab)で寄付できます。寄付は任意であり、プログラムの代金ではありません。追加の機能、サポート、アップデート、保証を受ける権利は生じません。

## 貢献とセキュリティ

バグ、アイデア、変更については、[CONTRIBUTING.md](CONTRIBUTING.md)を参照してください。あなたのDNAファイルや結果は、決してissueに添付しないでください。issueは公開されます。セキュリティの問題は、[SECURITY.md](SECURITY.md)を通じて、非公開で報告してください。

## ライセンス

OfflineDNAAnalyzerは、[PolyForm Noncommercial License 1.0.0](LICENSE)の下で公開されているソースコードです。非商用の目的であれば、使用、変更、共有ができます。使用しているライブラリ、データ、データベースのライセンスは、[NOTICE](NOTICE)に一覧があり、プログラムに組み込まれたライブラリのライセンス文は、インストーラーに含まれる[THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt)にあります。
