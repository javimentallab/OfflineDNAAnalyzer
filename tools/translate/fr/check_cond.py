import glob, os, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
keys = [l.split("\t")[0] for l in open(os.path.join(root, "crates/dna-health/data/conditions/es.tsv"), encoding="utf-8").read().split("\n") if l]
N = 400
done = {}
bad = []
for f in sorted(glob.glob(os.path.join(here, "cond_out_*.txt"))):
    n = int(os.path.basename(f)[9:11])
    src = keys[n * N:(n + 1) * N]
    out = [l for l in open(f, encoding="utf-8").read().split("\n") if l.strip()]
    if len(out) != len(src):
        bad.append((n, len(src), len(out)))
        continue
    for k, v in zip(src, out):
        v = v.strip()
        if v == "=H":
            # «HEMOGLOBIN ABRAHAM LINCOLN» -> «Hémoglobine Abraham Lincoln»: the name of the variant is kept
            import re as _re
            rest = k.split(" ", 1)[1]
            def tc(m):
                w = m.group(0)
                return w if len(w) < 3 and w != "ST" else (w.capitalize() if w != "ST" else "St")
            rest = _re.sub(r"[A-ZÀ-Ý]+", tc, rest)
            v = "Hémoglobine " + rest
        elif v == "=P":
            import re as _re
            first, rest = k.split(" ", 1)
            rest = _re.sub(r"[A-ZÀ-Ý]+", lambda m: m.group(0).capitalize() if len(m.group(0)) >= 3 else m.group(0), rest)
            v = first + " " + rest
        elif v == "=K":
            v = k
        done[k] = v
print("chunks bad:", bad, "done:", len(done), "of", len(keys))
if bad:
    sys.exit(1)
if "--write" in sys.argv:
    miss = [k for k in keys if k not in done]
    if miss:
        print("missing", len(miss)); sys.exit(1)
    open(os.path.join(root, "crates/dna-health/data/conditions/fr.tsv"), "w", encoding="utf-8", newline="\n").write(
        "".join(f"{k}\t{done[k]}\n" for k in keys))
    print("written")
