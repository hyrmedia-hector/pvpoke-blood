"""Write small custom rankings, one per line: CP|scenario|species|moves.

The moves are ranking entries, or move overrides after "!". Many rows select
Focus Blast with Zap Cannon, because this pair changes moves for good.
"""
import json
import random
import sys

PAIR = ["FOCUS_BLAST", "ZAP_CANNON"]
THIRD = ["BLIZZARD", "FLASH_CANNON", "HYPER_BEAM", "THUNDER", "STONE_EDGE", "EARTHQUAKE", "THUNDER_PUNCH",
         "SUPER_POWER", "ICE_BEAM", "POWER_UP_PUNCH", "DRAGON_PULSE", "ROCK_SLIDE"]
SCENARIOS = ["closers", "leads", "switches", "chargers", "attackers", "*"]

random.seed(7)
with open(sys.argv[1], encoding="utf-8") as f:
    pokemon = [p for p in json.load(f)["pokemon"] if p["fastMoves"] and len(p["chargedMoves"]) > 1]
both = [p for p in pokemon if set(PAIR) <= {*p["chargedMoves"], *p.get("eliteMoves", [])}]


def override(p, charged):
    return {"speciesId": p["speciesId"], "fastMove": random.choice(p["fastMoves"]), "chargedMoves": charged}


def entry(row):
    moves = {
        "fastMoves": [{"moveId": row["fastMove"]}],
        "chargedMoves": [{"moveId": x} for x in row["chargedMoves"][:2]],
        "extraChargedMoves": [{"moveId": x} for x in row["chargedMoves"][2:]],
    }
    return {"speciesId": row["speciesId"], "moves": moves}


def pair_row(p, third):
    charged = random.sample(PAIR, 2)
    if random.random() < third:
        charged.insert(random.choice([0, 1, 2, 2, 2, 2]), random.choice(THIRD))
    return override(p, charged)


def write(cp, scenario, species, moves, overrides):
    mark = "!" if overrides else ""
    print(cp, scenario, ",".join(dict.fromkeys(species)), mark + json.dumps(moves), sep="|")


registeel = {"speciesId": "registeel", "fastMove": "LOCK_ON", "chargedMoves": [*PAIR, "BLIZZARD"]}
for overrides in (False, True):
    moves = [registeel] if overrides else [entry(registeel)]
    write(1500, "closers", ["charmander", "baxcalibur", "registeel"], moves, overrides)
for n in range(int(sys.argv[2])):
    others = random.sample(pokemon, random.randint(2, 10))
    overrides = n % 8 != 0
    # An override with a third move outside the pool often stops the ranking.
    marked = [pair_row(p, 0.25 if overrides else 0.7) for p in random.sample(both, random.randint(1, 4))]
    rows = [override(p, random.sample(p["chargedMoves"], 2)) for p in others]
    species = [p["speciesId"] for p in others] + [x["speciesId"] for x in marked]
    # In some cases the other species get their moves automatically.
    chosen = marked if n % 4 == 0 else rows + marked
    moves = chosen if overrides else [entry(x) for x in chosen]
    write(random.choice([1500, 1500, 2500, 10000]), random.choice(SCENARIOS), species, moves, overrides)
