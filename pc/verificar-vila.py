"""Confere a vila e o Expresso no disco USA fornecido, sem alterar recursos ou saves.

Na raiz do projeto execute python -B pc/verificar-vila.py.
"""
from pathlib import Path
import re
import runpy
import struct

PC = Path(__file__).resolve().parent


def conferir():
    fonte = runpy.run_path(str(PC / "exportar-campanha.py"))
    mapas = fonte["r"]["mapas"]
    eventos = fonte["eventos"]
    indices = fonte["indices"]
    # Cada registro da tabela de viagem tem área, entrada, flag e tarifa.
    disco = [struct.unpack_from("<BBHI", fonte["exe"], 0xA024C + k * 8)
             for k in range(6)]
    texto = (PC / "src/expresso.rs").read_text(encoding="utf8")
    padrao = r'Rota::nova\(\s*"[^"]+",\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+),?\s*\)'
    rotas = [tuple(map(int, v)) for v in re.findall(padrao, texto)]
    assert disco == rotas, (disco, rotas)
    origem = []
    for area, entrada, flag, bits in disco:
        sp, piso, _ = mapas[area]
        x, _, z, _ = sp[entrada, :4]
        if not any(sp[entrada, :4]):
            origem.append(area)
        assert piso[int(50 - z / 100), int(50 + x / 100)] != 128, area
        print(f"{area:3}/{entrada}   flag {flag}   {bits:4} Bits")
    assert origem == [79, 93, 119], origem

    # No evento de saída da praça o opcode 75 codifica a área no byte alto.
    # Para cada par casa/Expresso o roteiro testa Vegiemon, Palmon e Tanemon.
    _, codigo = fonte["script_externo"](163, 52)
    trecho = codigo[:codigo.index(254)]
    assert trecho[4:7] == (25, 1, 203)
    assert trecho[12:19] == (25, 0, 220, 64, 214, 74, (50 << 8) + 1)
    assert len(indices(trecho, (25, 0, 221))) == 2
    assert len(indices(trecho, (25, 0, 225))) == len(indices(trecho, (25, 0, 246))) == 4
    destinos = [x >> 8 for x, y in zip(trecho, trecho[1:]) if x % 256 == 75 and y == 65280]
    assert destinos == [204] + [168 + i + k for i in (0, 3, 6, 9) for k in (2, 1, 0)]
    for i in range(12):
        area = 168 + i
        assert fonte["r"]["names"][area] == f"TWNA{i+2:02}"
        _, piso, _ = mapas[area]
        assert (piso == 52).sum() == (9 if i >= 6 else 12), area
        assert (piso == 53).sum() == (6 if i % 6 >= 3 else 0), area
        assert (piso == 113).sum() == 8, area
        assert eventos(area)[52][4:11] == trecho[12:19]
        assert indices(eventos(area)[53], ((207 << 8) + 75, 65280))
    assert (mapas[207][1] == 81).sum() == 12
    for area, celula, flag in [(207, 81, 89), (131, 51, 190), (119, 51, 147), (93, 254, 351)]:
        assert indices(eventos(area)[celula], (28, flag)), (area, celula, flag)
    print("Disco conferido. 12 variantes, portas, balcão, seis tarifas e pontos de pouso.")


if __name__ == "__main__":
    conferir()
