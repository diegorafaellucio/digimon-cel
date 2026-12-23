"""Lê os elencos alternativos que o catálogo de encontros comuns não distingue."""
import json
from pathlib import Path
import runpy

base = Path(__file__).resolve().parent
g = runpy.run_path(str(base / "exportar-campanha.py"))
linhas = []
for area, tipos in {
    116: [91,91,91,89,89,101,101], 117: [168,80,80,80,91,91,80,80],
    118: [80,89,91,106,106], 121: [89,89,89,80,80,89,96,96],
    138: [67,67,67,110,110,110], 139: [67,67,110,110,109,110,110,110],
    141: [119,110,110,110],
}.items():
    total = g["un"]("H",g["r"]["get"](area)[-2],120)[0]
    assert total == len(tipos)
    for i, esperado in enumerate(tipos):
        n, v = g["npc"](area,i)
        assert n["id"] == esperado and n["indice"] == i and n["evento"] == i+5
        ficha = dict(zip(("pv","pm","atq","def","vel","int","bits"),v[13:20]))
        ficha.update(golpes=v[22:26],pesos=v[26:30])
        linhas.append(json.dumps(dict(pos=n,ficha=ficha),ensure_ascii=False,separators=(",",":")))
(base/"recursos/dados/pantano.json").write_text("[\n"+",\n".join(linhas)+"\n]\n",encoding="utf-8")
print(f"{len(linhas)} atores do pântano e da floresta.")
