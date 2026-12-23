"""Audita combate.json contra o disco USA local, sem gerar recursos ou abrir saves.

Execute python -B pc/verificar-tecnicas.py. Requer as dependências de exportar-ilha.py.
"""

import json
from collections import Counter
from pathlib import Path
import runpy
import struct
import sys

PC = Path(__file__).resolve().parent
TOTAL = 122
AMOSTRAS = {37: "Poison Claw", 2: "Spit Fire", 3: "Red Inferno"}


def conferir(condicao, detalhe):
    if not condicao:
        raise ValueError(detalhe)


def verificar():
    # O nome padrão de run_path não ativa os blocos de exportação __main__.
    sys.dont_write_bytecode = True
    fonte = runpy.run_path(str(PC / "exportar-combate.py"))
    origem, _, _ = fonte["dados"]()
    destino = PC / "recursos/dados/combate.json"
    atual = json.loads(destino.read_text(encoding="utf8"))["golpes"]
    conferir(isinstance(atual, list), "A chave golpes deve conter uma lista.")
    conferir(len(origem) == len(atual) == TOTAL,
             f"Esperados {TOTAL} registros. Disco {len(origem)}, arquivo {len(atual)}.")

    # Comparar a representação JSON de cada campo inclui as listas de aprendizado
    # e distingue um booleano de 0 ou 1, que em Python seriam considerados iguais.
    for i, (esperado, salvo) in enumerate(zip(origem, atual)):
        conferir(esperado["id"] == i, f"ID inesperado no disco na posição {i}.")
        conferir(isinstance(salvo, dict) and salvo.keys() == esperado.keys(),
                 f"Campos ausentes ou adicionais na técnica {i}.")
        for chave, valor in esperado.items():
            conferir(json.dumps(valor) == json.dumps(salvo[chave]),
                     f"Técnica {i}, campo {chave}. Disco {valor!r}, arquivo {salvo[chave]!r}.")

    conferir([i for i, g in enumerate(atual) if any(g["aprendizado"])] == list(range(58)),
             "As técnicas aprendíveis devem ocupar os índices 0 a 57.")
    conferir([i for i, g in enumerate(atual) if g["especial"]] == list(range(58, 113)),
             "Os golpes finais devem ocupar os índices 58 a 112.")
    conferir([g["nome"] for g in atual[113:]] == ["Bubble"] * 8 + [""],
             "Esperadas oito variantes Bubble e uma entrada sem nome.")
    conferir(Counter(g["alcance"] for g in atual) == {0: 1, 1: 15, 2: 82, 3: 19, 4: 5},
             "Distribuição de classes de alcance divergente.")
    conferir(Counter(g["alcance"] for g in atual[:58]) == {1: 10, 2: 25, 3: 18, 4: 5},
             "Distribuição de alcance das técnicas aprendíveis divergente.")

    # Leitura independente do registro MOVE_DATA de 16 bytes para as amostras.
    campos = ("distancia2", "poder", "pm", "invulnerabilidade", "alcance", "tipo",
              "efeito", "acerto", "chance")
    for i, nome in AMOSTRAS.items():
        offset = 0x8012623C - fonte["base"] + i * 16
        bruto = list(struct.unpack_from("<ih7B3x", fonte["exe"], offset))
        bruto[2] *= 3
        conferir(atual[i]["nome"] == nome and [atual[i][k] for k in campos] == bruto,
                 f"Amostra divergente no registro {i} de MOVE_DATA.")

    print(f"Disco USA SLUS_010.32 e combate.json conferidos. {TOTAL}/{TOTAL} registros idênticos.")
    print("58 aprendíveis, 55 finais, 8 variantes Bubble e 1 entrada sem nome.")
    print("Entre as aprendíveis há 10 de contato, 25 à distância, 18 de área e 5 reforços.")
    print("Amostras para testar colisões. Distância² é o campo do disco, não um raio de impacto.")
    for i, nome in AMOSTRAS.items():
        g = atual[i]
        quadros = g["invulnerabilidade"]
        unidade = "quadro" if quadros == 1 else "quadros"
        print(f"  {i:02}  {nome}    alcance {g['alcance']}, distância² {g['distancia2']}, "
              f"invulnerabilidade {quadros} {unidade}, poder {g['poder']}, "
              f"PM {g['pm']}, tipo {g['tipo']}, acerto {g['acerto']}, "
              f"efeito {g['efeito']}, chance {g['chance']}.")


if __name__ == "__main__":
    try:
        verificar()
    except (OSError, ImportError, KeyError, AssertionError, ValueError, TypeError, struct.error) as erro:
        sys.exit(f"Falha ao conferir as técnicas. {erro or 'Verifique o disco USA e os dados do PC.'}")
