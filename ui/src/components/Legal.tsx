// The terms of use and the privacy policy of the program, as reviewed by the jurist (third
// version, approved on 21-dic-2026), in every language: `ui/src/legal/<lang>/<doc>.md`, loaded the
// first time they are shown. The notice at first launch links to both and opens them inside the
// program; Settings links to them too. The Markdown is the little the texts use: `#` and `##`
// headings, `- ` lists, `**bold**`, a whole line in `*italics*` (the date), and links.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";

export type LegalDoc = "terms" | "privacy";

const FILES = import.meta.glob<string>("../legal/*/*.md", { query: "?raw", import: "default" });
const loaded: Record<string, string> = {};

/// The file of `doc` in `lang`, or in its language without the region, or in English.
function fileOf(lang: string, doc: LegalDoc): string {
  for (const l of [lang, lang.split("-")[0], "en"]) {
    const f = `../legal/${l}/${doc}.md`;
    if (f in FILES) return f;
  }
  return `../legal/es/${doc}.md`;
}

function useLegalText(doc: LegalDoc): string | null {
  const { i18n } = useTranslation();
  const file = fileOf(i18n.language, doc);
  const [, loadedNow] = React.useReducer((n: number) => n + 1, 0);
  React.useEffect(() => {
    if (loaded[file]) return;
    let live = true;
    FILES[file]()
      .then((t) => {
        loaded[file] = t;
        if (live) loadedNow();
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [file]);
  return loaded[file] ?? null;
}

// An address is only ASCII: in Japanese, Chinese or Thai the next word comes right after it, with no space.
const INLINE = /(\*\*[^*]+\*\*|https?:\/\/[A-Za-z0-9\-._~:/?#@!$&+=%]+|www\.[A-Za-z0-9\-._~:/?#@!$&+=%]+)/g;

/// Bold and links inside a line. A link opens in the person's browser, never in the program.
function inline(text: string): React.ReactNode[] {
  return text.split(INLINE).map((part, i) => {
    if (part.startsWith("**") && part.endsWith("**")) return <strong key={i}>{part.slice(2, -2)}</strong>;
    if (/^(https?:\/\/|www\.)/.test(part)) {
      // A full stop or comma after the address ends the sentence, not the address.
      const url = part.replace(/[.,;:]+$/, "");
      const rest = part.slice(url.length);
      const href = url.startsWith("www.") ? `https://${url}` : url;
      return (
        <React.Fragment key={i}>
          <button type="button" dir="ltr" className="break-all text-primary underline underline-offset-2" onClick={() => void openUrl(href)}>
            {url}
          </button>
          {rest}
        </React.Fragment>
      );
    }
    return part;
  });
}

export function LegalText({ doc, hideTitle = false }: { doc: LegalDoc; hideTitle?: boolean }) {
  const text = useLegalText(doc);
  if (text === null) return null;
  const out: React.ReactNode[] = [];
  let list: string[] = [];
  const flush = () => {
    if (list.length)
      out.push(
        <ul key={out.length} className="list-disc space-y-1 ps-6">
          {list.map((l, i) => (
            <li key={i}>{inline(l)}</li>
          ))}
        </ul>,
      );
    list = [];
  };
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (line.startsWith("- ")) {
      list.push(line.slice(2));
      continue;
    }
    flush();
    if (!line) continue;
    if (line.startsWith("## ")) out.push(<h3 key={out.length} className="pt-2 font-semibold">{inline(line.slice(3))}</h3>);
    else if (line.startsWith("# ")) {
      if (!hideTitle) out.push(<h2 key={out.length} className="text-xl font-semibold">{line.slice(2)}</h2>);
    } else if (/^\*[^*].*\*$/.test(line)) out.push(<p key={out.length} className="text-muted-foreground italic">{line.slice(1, -1)}</p>);
    else out.push(<p key={out.length}>{inline(line)}</p>);
  }
  flush();
  return <div className="space-y-3">{out}</div>;
}

export function LegalPage({ doc }: { doc: LegalDoc }) {
  return (
    <div className="mx-auto max-w-3xl space-y-6 p-8 text-sm leading-relaxed">
      <LegalText doc={doc} />
    </div>
  );
}
