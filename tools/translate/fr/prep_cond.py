import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
keys = [l.split("\t")[0] for l in open(os.path.join(root, "crates/dna-health/data/conditions/es.tsv"), encoding="utf-8").read().split("\n") if l]
N = 400
for i in range(0, len(keys), N):
    open(os.path.join(here, f"cond_in_{i // N:02d}.txt"), "w", encoding="utf-8", newline="\n").write("\n".join(keys[i:i + N]) + "\n")
print(len(keys), (len(keys) + N - 1) // N)
