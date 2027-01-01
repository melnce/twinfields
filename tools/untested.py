#!/usr/bin/env python3
"""Lists scripted cards that no test in engine/tests names. Usage: python3 tools/untested.py [id prefix]"""
import glob, json, os, sys
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "engine")
tests = "".join(open(f, encoding="utf-8").read() for f in glob.glob(os.path.join(root, "tests", "*.rs")))
cards = [c for c in json.load(open(os.path.join(root, "data", "cards.json"), encoding="utf-8")) if c["rest"] and c["id"].startswith(sys.argv[1] if len(sys.argv) > 1 else "")]
left = [c for c in cards if '"' + c["name"] + '"' not in tests]
for c in left: print(f'{c["id"]} {c["name"]} [{c["ty"]} {c["e"]}/{len(c["p"])} {c["m"]}] {c["text"].strip()!r}')
print(f"{len(left)} of {len(cards)} scripted cards have no test", file=sys.stderr)
