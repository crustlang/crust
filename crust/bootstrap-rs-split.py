import os
import sys

# Splits the converted crate (mod name { ... } at the top, one after another) back into name.rs files.
src, out = sys.argv[1], sys.argv[2]
lines = open(src).read().split("\n")
mods = {}
at = 0
while at < len(lines):
    line = lines[at]
    if line.startswith("mod ") and line.endswith(" {"):
        name = line[4:-2]
        body = []
        at += 1
        while lines[at] != "}":
            body.append(lines[at][4:] if lines[at].startswith("    ") else lines[at])
            at += 1
        mods[name] = "\n".join(body).rstrip("\n") + "\n"
    at += 1
for name, text in mods.items():
    open(os.path.join(out, name + ".rs"), "w").write(text)
    print(name, text.count("\n"))
