# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · **简体中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![OfflineDNAAnalyzer 的“祖源”分析：一个地球仪，各国按基因组与各人群的相似程度着色](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer 读取你从消费级 DNA 检测（23andMe、AncestryDNA、MyHeritage 等）下载的原始 DNA 数据文件，并在你自己的电脑上对其进行解读。你的文件不会被上传到任何地方：程序只在下载你选择的公共科学数据库（从其原始来源下载）以及检查这些数据库是否有新版本时才连接互联网。

它是一款适用于 Windows 和 Linux 的免费桌面程序，用 Rust 和 [Tauri](https://tauri.app/) 编写。**请从 [offlinednaanalyzer.com](https://offlinednaanalyzer.com/zh-CN/download/) 下载**，或从本仓库的[发行版](https://github.com/javimentallab/OfflineDNAAnalyzer/releases)下载。

> [!IMPORTANT]
> **OfflineDNAAnalyzer 不是医疗器械，其结果不是诊断。** 其用途仅限于提供信息。消费级 DNA 芯片会出错，罕见变异尤其如此。任何可能关系到你健康的结果，都必须先通过临床检测确认，并在采取行动之前与医生或遗传咨询师讨论。本程序按“现状”提供，不作任何担保，对于依据其结果所做的决定，作者不承担任何责任。

## 它分析什么

程序有十一项分析。

| 分析 | 显示内容 | 主要来源 |
|---|---|---|
| 健康 | 与疾病相关的变异，按每个结果的可靠程度（可靠、有疑问、不可靠）排序；以及 APOE、凝血因子 V Leiden、HFE、α1-抗胰蛋白酶、乳糖酶和 ABO 血型等众所周知的标记，还有从尼安德特人遗传而来、对健康的影响已被研究过的变异（重症 COVID-19、2 型糖尿病、疼痛……）。可以打印报告或另存为 PDF，带去给医生看。 | ClinVar、ClinGen、Orphanet、AlphaMissense、CADD、gnomAD、1000 Genomes、ACMG SF v3.3 基因清单 |
| 药物 | 你的变异可能如何改变对药物的反应（疗效、剂量和副作用），依据临床药物遗传学指南的描述。 | CPIC、DPWG、ClinPGx、ClinVar |
| 多基因风险 | 你的变异对 32 种常见疾病和性状如何叠加，并与 1000 Genomes 的 2 504 人比较。 | PGS Catalog、1000 Genomes |
| 性状 | 用 HIrisPlex-S 模型得出的头发和皮肤颜色，以及取决于少数几个基因的性状（咖啡因、酒精、苦味、耳垢等），每项都附有其证据的强度。 | HIrisPlex-S、GWAS Catalog |
| 尼安德特人和丹尼索瓦人 | 你的 DNA 中大约有多少来自尼安德特人和丹尼索瓦人、你携带的古人类片段，以及已研究的古人类变异及其影响（与健康有关的在“健康”中）。 | Sprime 结果、Vindija 和 Denisova 基因组 |
| 祖源 | 你的基因组中有多少与世界各地现代民族的各个群体相似，以及与你最相似的民族，显示在地球上。 | 1000 Genomes、HGDP、SGDP |
| 古代人群 | 你来自西部狩猎采集者、安纳托利亚农民和草原牧民的份额，以及 DNA 与你最相似的古代群体和个人，附其年代和在地球上的位置。相似不等于是他们的后代。 | 艾伦古 DNA 资源（AADR） |
| 你的性状在历史中 | 对研究充分且有可见效应的变异（眼睛、皮肤、乳糖酶、饮食、免疫），显示你携带什么、根据文章每个等位基因何时随哪些民族抵达世界各地区，以及它在古代基因组中各个时期有多常见。 | AADR、1000 Genomes、已发表的研究 |
| 单倍群 | 母系（线粒体）和父系（Y 染色体）谱系（当文件中有这些标记时），并在地球上显示每个主要分支起源于何处。 | PhyloTree、YFull YTree、YBrowse |
| 家族与伴侣 | 利用已给予你许可的其他人（你的伴侣、父母、兄弟姐妹或其他亲属）的文件：相同隐性疾病的携带者、分开你的两个拷贝，以及每对人之间的亲缘关系和共享的 DNA。 | ClinVar、ClinGen、GenCC |
| 附加功能 | 近亲（纯合片段）、性染色体、填补推断带来的补充，以及新版 ClinVar 中对你发生的变化。 | 其他分析所用的数据库、HapMap 遗传图谱 |

大多数分析还可以用**填补推断**运行，它会根据 1000 Genomes 参考基因组，推断你的芯片没有读取的位置。它是可选的，速度较慢，所有推断的内容都会被标记，并算作不可靠。

## 你的文件

程序可以打开 23andMe、AncestryDNA、MyHeritage、FamilyTreeDNA 和 LivingDNA 的原始数据文件、VCF 文件，以及简单的四列或五列表格：纯文本、用 gzip 压缩（`.gz`）或放在 `.zip` 中，均按你下载时的原样使用。它会识别文件的参考基因组（GRCh36、GRCh37 或 GRCh38），并在某项分析需要时，用 UCSC 转换表将位置转换到 GRCh37。

## 隐私与互联网连接

- 你的 DNA 文件在你的电脑上读取，绝不会发送到任何地方。没有用户账户、广告、统计分析或遥测。
- 程序只在下载你选择的数据库，以及在你要求时检查它们是否有新版本时，才连接互联网。程序的窗口本身没有网络访问权限。
- 如果你愿意，程序会在两次使用之间保留已打开的文件及其结果，这样你就不必重新分析。它们用你选择的密码加密（Argon2id 和 XChaCha20-Poly1305），只有在你明确选择时才以未加密方式保存。打开另一个文件、关闭此文件或关闭该选项会将其删除。

[使用条款](ui/src/legal/zh-CN/terms.md)和[隐私政策](ui/src/legal/zh-CN/privacy.md)也包含在程序中，提供所有语言的版本。

## 数据库

程序不附带任何数据库。在**数据库**页面中，每项分析都会列出其使用的公共数据库；只有当你想要该项分析时，才从其原始来源下载每一个，程序会在你的电脑上处理它。每个数据库都可以保存在它自己的文件夹中，位于任意磁盘上。

大小差异很大。大多数分析所需的数据库都很小，从几兆字节到几百兆字节不等。多基因风险和填补推断需要 1000 Genomes 参考基因组，需下载约 15 GB，处理后约 3 GB。最大的可选数据库（CADD、gnomAD 和古人类基因组）每个需下载 50 到 85 GB，处理后要小得多。

有些数据库只允许非商业使用（CADD），或禁止出售其数据（ClinPGx）。程序会在每次下载前说明这一点。每个数据库的许可证列在 [NOTICE](NOTICE) 中。

## 语言

界面提供 26 种语言。默认使用系统语言，也可以在首页更改。数据库中的部分文本以英语显示。

## 从源代码构建

要构建本程序，你需要：

- 在 Windows 上：Windows 11（其中包含 Microsoft Edge WebView2 运行时）和 Microsoft C++ 生成工具（“使用 C++ 的桌面开发”工作负载）。
- 在 Linux 上：Tauri 所需的库。在 Debian、Ubuntu 或 Mint 上：`sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`。
- 通过 rustup 安装的 [Rust](https://rustup.rs/)：仓库在 `rust-toolchain.toml` 中固定了版本（1.99.0），rustup 会在首次使用时安装它。
- [Node.js](https://nodejs.org/) 22.12 或更高版本。

本程序已在 Windows 11 和 Linux Mint 上测试过。然后，在仓库的根目录下（Windows 上在 PowerShell 中）运行：

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

要在开发模式下运行程序，同样在仓库的根目录下：

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

在 Linux 上，使用 `ui/node_modules/.bin/tauri dev`。要构建安装程序（`src-tauri/tauri.conf.json` 列出了目标），请用 `build` 代替 `dev`。

## 捐赠

OfflineDNAAnalyzer 免费且不含广告。如果它对你有用，而你又想帮助维护它，可以通过 [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) 或 [GitHub Sponsors](https://github.com/sponsors/javimentallab) 捐赠。捐赠出于自愿，并非本程序的价款：捐赠不使你有权获得额外的功能、支持、更新或担保。

## 贡献与安全

错误、想法和修改：见 [CONTRIBUTING.md](CONTRIBUTING.md)。切勿把你的 DNA 文件或结果附在 issue 中：issue 是公开的。安全问题请通过 [SECURITY.md](SECURITY.md) 私下报告。

## 许可证

OfflineDNAAnalyzer 是依据 [PolyForm Noncommercial License 1.0.0](LICENSE) 提供的源代码：你可以将其用于任何非商业目的，并可以修改和分享。它所使用的库、数据和数据库的许可证列在 [NOTICE](NOTICE) 中，程序内置库的许可证文本在 [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) 中，安装程序会包含该文件。
