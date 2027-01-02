"""Compare two outputs. Only a number after "~" can differ.

It is the bit pattern of a score that depends on pow. The limit is 4 units in
the last place.
"""
import re
import sys

LIMIT = 4
SCORE = re.compile(r"~(\d+)")

lines = []
for path in sys.argv[1:3]:
    with open(path, encoding="utf-8") as f:
        lines.append(f.readlines())
first, second = lines
if len(first) != len(second):
    sys.exit(f"{len(first)} lines and {len(second)} lines")
close = 0
for n, (a, b) in enumerate(zip(first, second), 1):
    if a == b:
        continue
    pairs = zip(SCORE.findall(a), SCORE.findall(b))
    if SCORE.sub("~", a) != SCORE.sub("~", b) or any(abs(int(x) - int(y)) > LIMIT for x, y in pairs):
        sys.exit(f"line {n} differs:\n< {a}> {b}")
    close += 1
print(f"{len(first)} lines match. In {close} of them, the last bits of a score differ.")
