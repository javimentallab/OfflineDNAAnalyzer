import os, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
src = os.path.join(root, "crates/dna-health/data/fda/es.tsv")
keys = [l.split("\t")[0] for l in open(src, encoding="utf-8").read().split("\n") if l]
fr = [l for l in open(os.path.join(here, "fda_out.txt"), encoding="utf-8").read().split("\n") if l]
print(len(keys), len(fr))
if len(keys) != len(fr):
    # show where it drifts: print en/fr pairs every 20
    for i in range(0, min(len(keys), len(fr)), 15):
        print(i, keys[i][:60], "|", fr[i][:60])
    sys.exit(1)
if "--check" in sys.argv:
    for i in range(0, len(keys), 25):
        print(i, keys[i][:70], "|", fr[i][:70])
else:
    open(os.path.join(root, "crates/dna-health/data/fda/fr.tsv"), "w", encoding="utf-8", newline="\n").write(
        "".join(f"{k}\t{v}\n" for k, v in zip(keys, fr)))
    print("written")
