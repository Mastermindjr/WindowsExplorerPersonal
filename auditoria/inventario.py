"""Combina los resultados locales de Cargo y RustSec, sin rutas ni credenciales."""
import json
import sys
from pathlib import Path

work = Path(__file__).resolve().parents[1] / "target"

def load(name):
    return json.loads((work / name).read_text("utf-8-sig"))

meta = load("meta.json")
report = load("audit.json")
tree = {}
for line in (work / "tree.txt").read_text("utf-8-sig").splitlines():
    name, version, *features = line.split()
    key = name, version.removeprefix("v")
    tree[key] = sorted(set(tree.get(key, [])) | {
        f for field in features if field != "(*)" and not field.startswith("(")
        for f in field.split(",") if f and ":" not in f and "\\" not in f
    })

packages = {(p["name"], p["version"]): p for p in meta["packages"]}
if not tree or not tree.keys() <= packages.keys():
    raise ValueError("Árbol de paquetes incompleto")
rows = []
for key in sorted(tree):
    p = packages[key]
    kinds = {k for target in p["targets"] for k in target["kind"]}
    rows.append(dict(name=key[0], version=key[1], features=tree[key],
                     build_script="custom-build" in kinds, proc_macro="proc-macro" in kinds))

findings = []
def record(item, category):
    a = item["advisory"]
    key = item["package"]["name"], item["package"]["version"]
    findings.append(dict(id=a["id"], kind=category, name=key[0], version=key[1],
                         windows=key in tree, patched=item["versions"]["patched"]))

for item in report["vulnerabilities"]["list"]:
    record(item, "advisory")
for category, items in report["warnings"].items():
    for item in items:
        record(item, category)

print(len(rows), "packages", sum(p["build_script"] for p in rows), "build scripts",
      sum(p["proc_macro"] for p in rows), "proc macros")
print("Windows:", [a["id"] for a in findings if a["windows"]])
result = dict(target="x86_64-pc-windows-msvc", lock_count=report["lockfile"]["dependency-count"],
              advisories=findings, packages=rows)
name = "inventario-personal.json" if "--personal" in sys.argv else "inventario.json"
Path(__file__).with_name(name).write_text(json.dumps(result, indent=2) + "\n", encoding="utf8")
