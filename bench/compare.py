#!/usr/bin/env python3
"""Compares the -json output of two runs, finding by finding."""
import json
import sys


def load(path):
    findings, errors, skipped = {}, {}, {}
    with open(path) as lines:
        for line in lines:
            r = json.loads(line)
            if "error" in r:
                errors[r["file"]] = r["error"]
            skipped[r["file"]] = r["skipped"]
            for f in r["findings"]:
                key = (r["file"], f["start"], f["end"], f["rule"])
                findings.setdefault(key, []).append(f)
    for group in findings.values():
        group.sort(key=lambda f: json.dumps(f, sort_keys=True))
    return findings, errors, skipped


def main():
    (fa, ea, sa), (fb, eb, sb) = load(sys.argv[1]), load(sys.argv[2])
    differences = [f"only in first:  {k}" for k in sorted(fa.keys() - fb.keys())]
    differences += [f"only in second: {k}" for k in sorted(fb.keys() - fa.keys())]
    differences += [f"differs: {k}\n  {fa[k]}\n  {fb[k]}" for k in sorted(fa.keys() & fb.keys()) if fa[k] != fb[k]]
    differences += [f"error status differs: {f}" for f in sorted(ea.keys() ^ eb.keys())]
    differences += [f"file set differs: {f}" for f in sorted(sa.keys() ^ sb.keys())]
    differences += [f"skipped differs: {f} {sa[f]} {sb[f]}" for f in sorted(sa.keys() & sb.keys()) if sa[f] != sb[f]]
    print("\n".join(differences[:40]))
    print(f"files {len(sa)}/{len(sb)} findings {sum(map(len, fa.values()))}/{sum(map(len, fb.values()))} skipped {sum(sa.values())}/{sum(sb.values())} "
          f"errors {len(ea)}/{len(eb)} differences {len(differences)}")
    return bool(differences)


if __name__ == "__main__":
    sys.exit(main())
