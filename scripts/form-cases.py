"""Write small rankings with Morpeko in Hangry Mode, in the format of custom-cases.py.

This form starts its battles with a move that is not in its pools. The move
keeps its damage from one battle to the next, so the order of the battles
changes the ratings. The form is not released: the script also writes a game
master that releases it.
"""
import json
import random
import sys

WITH = ["morpeko_full_belly", "aegislash_shield", "minior_core", "cramorant", "phanpy"]

random.seed(11)
source, count, target = sys.argv[1:]
with open(source, encoding="utf-8") as f:
    master = json.load(f)
species = {p["speciesId"]: p for p in master["pokemon"]}
species["morpeko_hangry"]["released"] = True
with open(target, "w", encoding="utf-8") as f:
    json.dump(master, f)
others = [i for i, p in species.items()
          if p["fastMoves"] and p["chargedMoves"] and p["released"] and "mega" not in p.get("tags", [])]


def entry(name):
    p = species[name]
    charged = random.sample(p["chargedMoves"], min(len(p["chargedMoves"]), random.choice([1, 2, 2, 2])))
    wheel = [m for m in p["chargedMoves"] if m.startswith("AURA_WHEEL")]
    if wheel and wheel[0] not in charged and random.random() < 0.8:
        charged[0] = wheel[0]
    moves = {"fastMoves": [{"moveId": random.choice(p["fastMoves"])}], "chargedMoves": [{"moveId": m} for m in charged]}
    return {"speciesId": name, "moves": moves}


for _ in range(int(count)):
    names = random.sample(others, random.randint(2, 7)) + random.sample(WITH, random.randint(0, 3)) + ["morpeko_hangry"]
    names = list(dict.fromkeys(names))
    print(random.choice([1500, 2500, 10000]), "*", ",".join(names), json.dumps([entry(n) for n in names]), sep="|")
