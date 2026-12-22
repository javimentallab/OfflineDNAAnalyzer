# Builds the public website of OfflineDNAAnalyzer (offlinednaanalyzer.com) into web/dist/: static
# pages in every language, with nothing loaded from anywhere else (no fonts, scripts or images of
# third parties: the privacy policy of the site says it has no cookies, analytics or tracking).
#
#   python -I -X utf8 web/build.py
#
# Sources:
#   web/content/<lang>.json      the texts of the pages
#   web/legal/<lang>/*.md        the legal notice and the privacy policy of the site
#   ui/src/legal/<lang>/*.md     the terms of use and the privacy policy of the program
#   web/config.json              the downloads (with their SHA-256) and the PayPal link
#   web/static/                  style sheet and images, copied as they are
# The icons are the program's own (Lucide, ISC licence), read from ui/node_modules and drawn
# inline. A language without its own file of something falls back to English, then Spanish.
import html, json, math, re, shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent
DIST = ROOT / "dist"
ICONS = REPO / "ui" / "node_modules" / "lucide-react" / "dist" / "esm" / "icons"
DOMAIN = "https://offlinednaanalyzer.com"
VERSION = "1.0.2"

# Same order and names as the language list of the README.
LANGS = {
    "en": "English", "es": "Español", "pt": "Português", "fr": "Français", "de": "Deutsch", "it": "Italiano",
    "nl": "Nederlands", "pl": "Polski", "ru": "Русский", "uk": "Українська", "zh-CN": "简体中文", "ja": "日本語",
    "ko": "한국어", "th": "ไทย", "hi": "हिन्दी", "nb": "Norsk bokmål", "sv": "Svenska", "da": "Dansk",
    "fi": "Suomi", "cs": "Čeština", "hu": "Magyar", "tr": "Türkçe", "vi": "Tiếng Việt", "id": "Bahasa Indonesia",
    "ar": "العربية", "he": "עברית",
}
RTL = {"ar", "he"}

# Page slug → source of a legal text, or None for a page built from content.
PAGES = {
    "": None,
    "download": None,
    "donate": None,
    "legal-notice": ("web", "legal-notice"),
    "privacy": ("web", "privacy"),
    "terms": ("app", "terms"),
    "app-privacy": ("app", "privacy"),
}

# The icon of each section: the same as in the program's menu (ui/src/App.tsx).
SECTION_ICONS = {
    "ancestry": "globe-2", "health": "activity", "drugs": "pill", "polygenic": "line-chart", "traits": "sparkles",
    "ancient": "landmark", "history": "history", "archaic": "footprints", "haplogroups": "users",
    "family": "heart-handshake", "extras": "flask-conical",
}
FORMATS = ["23andMe", "AncestryDNA", "MyHeritage", "FamilyTreeDNA", "LivingDNA", "VCF", ".gz", ".zip", "GRCh36", "GRCh37", "GRCh38"]


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else None


def content(lang):
    """The texts of `lang`, with English and then Spanish filling what it lacks."""
    out = {}
    for l in ("es", "en", lang):
        d = load_json(ROOT / "content" / f"{l}.json")
        if d:
            out.update(d)
    return out


def legal_file(kind, doc, lang):
    base = ROOT / "legal" if kind == "web" else REPO / "ui" / "src" / "legal"
    for l in (lang, "en", "es"):
        p = base / l / f"{doc}.md"
        if p.exists():
            return p
    raise FileNotFoundError(f"{kind}/{doc}")


_icons = {}


def icon(name, cls="icon"):
    """A Lucide icon as inline SVG, from the files of the package the program uses."""
    if name not in _icons:
        src = (ICONS / f"{name}.mjs").read_text(encoding="utf-8")
        alias = re.search(r"export \{ default \} from '\./([\w-]+)\.mjs'", src)
        if alias:
            return icon(alias.group(1), cls)
        parts = []
        # Short elements come on one line and long ones spread over several.
        for tag, attrs in re.findall(r'\[\s*"(\w+)",\s*\{([^}]*)\}\s*\]', src):
            a = " ".join(
                f'{re.sub(r"([A-Z])", lambda m: "-" + m.group(1).lower(), k)}="{v}"'
                for k, v in re.findall(r'(\w+):\s*"([^"]*)"', attrs)
                if k != "key"
            )
            parts.append(f"<{tag} {a}/>")
        _icons[name] = "".join(parts)
    return (
        f'<svg class="{cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" '
        f'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{_icons[name]}</svg>'
    )


def helix():
    """A double helix that turns: each rung flips around its middle, a little later than the one above."""
    rungs, n, step, w = [], 22, 22, 150
    pairs = [("a", "t"), ("c", "g"), ("t", "a"), ("g", "c")]
    for i in range(n):
        y = 20 + i * step
        delay = -(i * 0.42) % 6
        left, right = pairs[(i * 7 + i // 3) % 4]
        rungs.append(
            f'<g class="rung" style="animation-delay:{delay:.2f}s">'
            f'<line x1="{100 - w / 2}" y1="{y}" x2="{100 + w / 2}" y2="{y}"/>'
            f'<circle class="b-{left}" cx="{100 - w / 2}" cy="{y}" r="6"/>'
            f'<circle class="b-{right}" cx="{100 + w / 2}" cy="{y}" r="6"/></g>'
        )
    h = 40 + (n - 1) * step
    return f'<svg class="helix" viewBox="0 0 200 {h}" aria-hidden="true">{"".join(rungs)}</svg>'


# ---------------------------------------------------------------- Markdown (the little the texts use)

INLINE = re.compile(r"(\*\*[^*]+\*\*|\[[^\]]+\]\([^)]+\)|https?://[A-Za-z0-9\-._~:/?#@!$&+=%]+|www\.[A-Za-z0-9\-._~:/?#@!$&+=%]+)")


def inline(text):
    out = []
    for part in INLINE.split(text):
        if part.startswith("**") and part.endswith("**") and len(part) > 4:
            out.append(f"<strong>{inline(part[2:-2])}</strong>")
        elif m := re.fullmatch(r"\[([^\]]+)\]\(([^)]+)\)", part):
            out.append(f'<a href="{html.escape(m.group(2))}">{html.escape(m.group(1))}</a>')
        elif re.match(r"(https?://|www\.)", part):
            url = part.rstrip(".,;:")
            rest = part[len(url):]
            target = url if url.startswith("http") else f"https://{url}"
            out.append(f'<a href="{html.escape(target)}" dir="ltr">{html.escape(url)}</a>{html.escape(rest)}')
        else:
            out.append(html.escape(part))
    return "".join(out)


def markdown(text):
    out, items, title = [], [], ""

    def flush():
        if items:
            out.append("<ul>" + "".join(f"<li>{inline(i)}</li>" for i in items) + "</ul>")
            items.clear()

    for raw in text.splitlines():
        line = raw.strip()
        if line.startswith("- "):
            items.append(line[2:])
            continue
        flush()
        if not line:
            continue
        if line.startswith("## "):
            out.append(f"<h2>{inline(line[3:])}</h2>")
        elif line.startswith("# "):
            title = line[2:]
            out.append(f"<h1>{html.escape(title)}</h1>")
        elif re.fullmatch(r"\*[^*].*\*", line):
            out.append(f'<p class="date">{html.escape(line[1:-1])}</p>')
        else:
            out.append(f"<p>{inline(line)}</p>")
    flush()
    return title, "\n".join(out)


# ---------------------------------------------------------------- pages

def href(lang, slug):
    return f"/{lang}/{slug + '/' if slug else ''}"


def esc(s):
    return html.escape(s)


def layout(lang, slug, t, title, body):
    direction = "rtl" if lang in RTL else "ltr"
    alternates = "\n".join(f'<link rel="alternate" hreflang="{l}" href="{DOMAIN}{href(l, slug)}">' for l in LANGS)
    alternates += f'\n<link rel="alternate" hreflang="x-default" href="{DOMAIN}{href("en", slug)}">'
    here = ' aria-current="page"'
    nav = "".join(
        f'<a href="{href(lang, s)}"{here if s == slug else ""}>{esc(t[k])}</a>'
        for s, k in (("", "nav_home"), ("download", "nav_download"), ("donate", "nav_donate"))
    )
    chosen = ' aria-current="true"'
    langs = "".join(
        f'<li><a href="{href(l, slug)}" lang="{l}"{chosen if l == lang else ""}>{esc(n)}</a></li>' for l, n in LANGS.items()
    )
    legal = "".join(
        f'<a href="{href(lang, s)}">{esc(t[k])}</a>'
        for s, k in (("legal-notice", "foot_legal"), ("privacy", "foot_privacy"), ("terms", "foot_terms"), ("app-privacy", "foot_app_privacy"))
    )
    page_title = "OfflineDNAAnalyzer" if not slug else f"{title} · OfflineDNAAnalyzer"
    return f"""<!doctype html>
<html lang="{lang}" dir="{direction}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="dark">
<meta name="theme-color" content="#060a13">
<title>{esc(page_title)}</title>
<meta name="description" content="{esc(t["meta_description"])}">
<link rel="canonical" href="{DOMAIN}{href(lang, slug)}">
{alternates}
<link rel="icon" href="/icon.png" type="image/png">
<link rel="stylesheet" href="/style.css">
</head>
<body>
<div class="bg" aria-hidden="true"></div>
<header class="top">
  <div class="wrap top-inner">
    <a class="brand" href="{href(lang, "")}"><img src="/icon.png" alt="" width="30" height="30"><span>Offline<b>DNA</b>Analyzer</span></a>
    <nav>{nav}</nav>
    <details class="langs"><summary>{icon("languages")}<span>{esc(LANGS[lang])}</span></summary><ul>{langs}</ul></details>
  </div>
</header>
<main>
{body}
</main>
<footer>
  <div class="wrap">
    <div class="foot-top">
      <a class="brand" href="{href(lang, "")}"><img src="/icon.png" alt="" width="24" height="24"><span>Offline<b>DNA</b>Analyzer</span></a>
      <nav class="foot-links">{legal}</nav>
    </div>
    <p class="fine">{esc(t["foot_note"])}</p>
    <p class="fine">{esc(t["foot_icons"])}</p>
  </div>
</footer>
</body>
</html>
"""


def home(lang, t):
    stats = "".join(f'<div class="stat"><b>{esc(n)}</b><span>{esc(label)}</span></div>' for n, label in t["stats"])
    cards = "".join(
        f'<article class="card"><div class="card-icon">{icon(SECTION_ICONS[key])}</div>'
        f"<h3>{esc(name)}</h3><p>{esc(desc)}</p></article>"
        for key, name, desc in t["sections"]
    )
    flow_icons = ["file-text", "laptop", "database"]
    flow = "".join(
        f'<div class="node{" node-main" if i == 1 else ""}">{icon(flow_icons[i])}<h3>{esc(a)}</h3><p>{esc(b)}</p></div>'
        + (f'<div class="link link-{i}">{icon("arrow-right")}<span>{esc(t["flow_links"][i])}</span></div>' if i < 2 else "")
        for i, (a, b) in enumerate(t["flow_nodes"])
    )
    privacy = "".join(
        f'<li>{icon(name, "icon check")}<span>{inline(p)}</span></li>'
        for name, p in zip(["shield-check", "wifi-off", "cloud-off", "lock"], t["privacy_points"])
    )
    formats = "".join(f"<code>{esc(f)}</code>" for f in FORMATS)
    return t["hero_title"], f"""
<section class="hero wrap">
  <div class="hero-text">
    <p class="kicker"><span class="dot"></span>{esc(t["hero_kicker"])}</p>
    <h1>{esc(t["hero_title_a"])} <span class="grad">{esc(t["hero_title_b"])}</span></h1>
    <p class="lead">{esc(t["hero_lead"])}</p>
    <p class="actions">
      <a class="button" href="{href(lang, "download")}">{icon("download")}{esc(t["hero_download"])}</a>
      <a class="button ghost" href="{href(lang, "donate")}">{icon("heart")}{esc(t["hero_donate"])}</a>
    </p>
    <p class="meta">{esc(t["hero_meta"].format(version=VERSION))}</p>
  </div>
  <div class="hero-art">{helix()}</div>
</section>

<section class="wrap stats">{stats}</section>

<section class="wrap block shot">
  <p class="eyebrow">{esc(t["shot_eyebrow"])}</p>
  <h2>{esc(t["shot_title"])}</h2>
  <figure class="window">
    <img src="/app-ancestry.jpg" width="1400" height="1021" alt="{esc(t["shot_alt"])}" loading="lazy">
    <figcaption>{esc(t["shot_caption"])}</figcaption>
  </figure>
</section>

<section class="wrap">
  <aside class="notice">{icon("activity", "icon notice-icon")}<p>{inline(t["notice"])}</p></aside>
</section>

<section class="wrap block">
  <p class="eyebrow">{esc(t["flow_eyebrow"])}</p>
  <h2>{esc(t["flow_title"])}</h2>
  <div class="flow">{flow}</div>
  <p class="flow-caption">{esc(t["flow_caption"])}</p>
</section>

<section class="wrap block">
  <p class="eyebrow">{esc(t["what_eyebrow"])}</p>
  <h2>{esc(t["what_title"])}</h2>
  <div class="cards">{cards}</div>
  <p class="aside-text">{icon("sparkles", "icon inline-icon")}{esc(t["what_imputation"])}</p>
</section>

<section class="wrap block two">
  <div>
    <p class="eyebrow">{esc(t["file_eyebrow"])}</p>
    <h2>{esc(t["file_title"])}</h2>
    <p>{esc(t["file_text"])}</p>
    <div class="chips">{formats}</div>
  </div>
  <div>
    <p class="eyebrow">{esc(t["privacy_eyebrow"])}</p>
    <h2>{esc(t["privacy_title"])}</h2>
    <ul class="checks">{privacy}</ul>
  </div>
</section>

<section class="wrap block">
  <p class="eyebrow">{esc(t["bases_eyebrow"])}</p>
  <h2>{esc(t["bases_title"])}</h2>
  <p class="wide">{esc(t["bases_text"])}</p>
</section>

<section class="wrap block">
  <div class="cta">
    <div>
      <h2>{esc(t["free_title"])}</h2>
      <p>{inline(t["free_text"].format(donate=href(lang, "donate")))}</p>
    </div>
    <p class="actions">
      <a class="button" href="{href(lang, "download")}">{icon("download")}{esc(t["hero_download"])}</a>
      <a class="button ghost" href="{href(lang, "donate")}">{icon("heart")}{esc(t["hero_donate"])}</a>
    </p>
  </div>
</section>
"""


# One card per system (decided by the author, 22-dic): Windows, and Linux with its two formats.
SYSTEMS = (("windows", "Windows", "monitor"), ("linux", "Linux", "terminal"))


def download(lang, t, files):
    def option(f, first):
        # Inside the Linux card, "Linux: Debian…" says "Linux" twice: the card title says it already.
        label = re.sub(r"^\s*Linux\s*[:：]\s*", "", t[f["label"]]) if f["os"] == "linux" else ""
        label = label[:1].upper() + label[1:]
        return f"""<div class="dl-option">
  {f'<h4>{esc(label)}</h4>' if label else ''}
  <p class="dl-name" dir="ltr">{esc(f["name"])} · {esc(f["size"])}</p>
  <a class="button{'' if first else ' ghost'}" href="{esc(f["url"])}">{icon("download")}{esc(t["download_button"])}</a>
  <p class="hash" dir="ltr"><span>SHA-256</span>{f["sha256"]}</p>
</div>"""

    rows = "".join(
        f"""<article class="dl">
  <div class="dl-head"><div class="card-icon">{icon(ic)}</div><h3>{name}</h3></div>
  {"".join(option(f, i == 0) for i, f in enumerate(x for x in files if x["os"] == key))}
</article>"""
        for key, name, ic in SYSTEMS
        if any(f["os"] == key for f in files)
    )
    reqs = "".join(f"<li>{icon('arrow-right', 'icon bullet')}<span>{inline(r)}</span></li>" for r in t["download_req"])
    return t["download_title"], f"""
<section class="wrap page-head">
  <p class="eyebrow">{esc(t["download_eyebrow"].format(version=VERSION))}</p>
  <h1>{esc(t["download_title"])}</h1>
  <p class="lead">{esc(t["download_intro"].format(version=VERSION))}</p>
</section>
<section class="wrap">
  <div class="downloads">{rows}</div>
  <aside class="notice">{icon("file-text", "icon notice-icon")}<p>{inline(t["download_terms"].format(terms=href(lang, "terms"), privacy=href(lang, "app-privacy")))}</p></aside>
</section>
<section class="wrap block two">
  <div>
    <h2>{esc(t["download_req_title"])}</h2>
    <ul class="plain">{reqs}</ul>
  </div>
  <div>
    <h2>{esc(t["download_check_title"])}</h2>
    <p>{inline(t["download_check"])}</p>
    <pre dir="ltr"><code>Get-FileHash .\\OfflineDNAAnalyzer_{VERSION}_x64-setup.exe
sha256sum OfflineDNAAnalyzer_{VERSION}_amd64.AppImage</code></pre>
  </div>
</section>
"""


def donate(lang, t, paypal):
    paras = "".join(f"<p>{inline(p.format(privacy=href(lang, 'privacy')))}</p>" for p in t["donate_text"])
    return t["donate_title"], f"""
<section class="wrap page-head">
  <p class="eyebrow">{esc(t["donate_eyebrow"])}</p>
  <h1>{esc(t["donate_title"])}</h1>
</section>
<section class="wrap">
  <div class="cta donate">
    <div class="donate-icon">{icon("heart")}</div>
    <div>{paras}
      <p class="actions"><a class="button" href="{esc(paypal)}" rel="noopener">{icon("heart")}{esc(t["donate_paypal"])}</a></p>
      <p class="fine">{inline(t["donate_note"].format(terms=href(lang, "terms")))}</p>
    </div>
  </div>
</section>
"""


def legal(body):
    return f'<section class="wrap"><article class="legal">{body}</article></section>'


def main():
    config = load_json(ROOT / "config.json") or {}
    files = config.get("downloads", [])
    paypal = config.get("paypal", "<ENLACE_PAYPAL>")
    # Empty the folder, not remove it: a local server may be running inside it.
    DIST.mkdir(exist_ok=True)
    for old in DIST.iterdir():
        shutil.rmtree(old) if old.is_dir() else old.unlink()
    shutil.copytree(ROOT / "static", DIST, dirs_exist_ok=True)
    for lang in LANGS:
        t = content(lang)
        for slug, source in PAGES.items():
            if source:
                title, body = markdown(legal_file(*source, lang).read_text(encoding="utf-8"))
                body = legal(body)
            elif slug == "":
                title, body = home(lang, t)
            elif slug == "download":
                title, body = download(lang, t, files)
            else:
                title, body = donate(lang, t, paypal)
            out = DIST / lang / slug / "index.html"
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_text(layout(lang, slug, t, title, body), encoding="utf-8", newline="\n")
    # The root sends each visitor to their language (no cookie: the choice is in the address).
    codes = json.dumps(list(LANGS))
    (DIST / "index.html").write_text(f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>OfflineDNAAnalyzer</title>
<meta name="color-scheme" content="dark"><style>html{{background:#060a13}}</style>
<link rel="canonical" href="{DOMAIN}/en/">
<meta http-equiv="refresh" content="2; url=/en/">
<script>
const codes = {codes};
const pick = (navigator.languages || [navigator.language]).map((l) => codes.find((c) => c.toLowerCase() === l.toLowerCase()) || codes.find((c) => c.split("-")[0] === l.split("-")[0])).find(Boolean);
location.replace("/" + (pick || "en") + "/");
</script></head>
<body><p><a href="/en/">OfflineDNAAnalyzer</a></p></body></html>
""", encoding="utf-8", newline="\n")
    print(f"web/dist: {len(LANGS)} idiomas × {len(PAGES)} páginas")


if __name__ == "__main__":
    main()
