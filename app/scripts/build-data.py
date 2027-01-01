"""Slim the card data down to what the screen needs. Run: python3 -I scripts/build-data.py path/to/cards.json"""
import json, pathlib, sys
out = pathlib.Path(__file__).resolve().parent.parent / "src" / "data"
cards = json.load(open(sys.argv[1]))["cards"]
slim = []
for c in cards:
    pc = c.get("powerCost") or {}
    power = ["/".join(pc["anyOf"])] * pc["amount"] if "anyOf" in pc else [d for d, n in pc.items() for _ in range(n)]
    slim.append({"id": c["id"].upper(), "name": c["name"], "type": c["type"], "supertype": c.get("supertype"),
                 "domains": c["domains"], "energy": c["energy"], "power": power, "might": c["might"],
                 "text": c["text"] or "", "image": c["image"], "tags": c["tags"]})
(out / "cards.json").write_text(json.dumps(slim, ensure_ascii=False, separators=(",", ":")))
print(len(slim), "cards")
