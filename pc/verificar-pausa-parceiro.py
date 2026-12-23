"""Confere as pausas do parceiro em Your Call, na entrada de MAYO00 (USA).

Usa as 32 variações de sementes.py, sem o caso de controle 0. Amostra
o ciclo inicial de cada luta e todas as entradas em espera de 80 ciclos.
Não infere outras decisões pela ausência de um ataque visível.
Sem opções grava o TSV. --verificar compara os bytes sem gravar arquivos.
"""

import argparse
import csv
import hashlib
import struct
import zlib
from pathlib import Path

PC = Path(__file__).resolve().parent
REF = PC.parent / "local/pc/referencia-luta"
TSV = PC / "testes/pausa-parceiro.tsv"
CABECALHO = "caso ciclo semente_anterior sorteio pausa espera".split()
# sementes.py, na ordem das leituras. Contador u16, rand u32, duas
# entidades de 84 bytes, dois lutadores de 60, quatro contatos e 8 bytes.
TAM = 414
PARCEIRO = 6
LUTADOR = PARCEIRO + 2 * 84


def exigir(condicao, mensagem):
    if not condicao:
        raise ValueError(mensagem)


def inteiro(dados, pos):
    return struct.unpack_from("<I", dados, pos)[0]


def pesos_parceiro(ram):
    # battle_main.c, BTL_selectPartnerMove e BTL_calculateElementBonus.
    # Modo 0, apenas Spit Fire utilizável. O quarto espaço é o especial.
    ator = inteiro(ram, 0x12f348) & 0x1fffff
    golpes = ram[ator + 68:ator + 72]
    exigir(inteiro(ram, ator) == 3 and ram[ator + 86] == 0
           and list(golpes) == [46, 255, 255, 53], "Parceiro ou modo de carga inesperado")
    agumon = 0x12ceb4 + 52 * 3
    tecnica = ram[agumon + 35 + golpes[0] - 46]
    tipo = ram[0x12623c + 16 * tecnica + 9]
    afinidade = ram[agumon + 30]  # O rival também é Agumon.
    fator = ram[0x125f70 + 7 * tipo + afinidade]
    bonus = {20: 10, 15: 7, 10: 5, 5: 3, 2: 1}[fator]
    prioridade = ram[0x1346ec]  # YOUR_CALL_POWER_PRIO, primeiro por potência
    pesos = (prioridade + bonus, 5, 5)
    exigir(tecnica == 2 and fator == 10 and pesos == (55, 5, 5),
           "Pesos de Spit Fire e espaços vazios diferentes dos esperados")
    return pesos


def avancar(estado):
    return (estado * 1103515245 + 12345) & 0xffffffff


def primeiro_sorteio(anterior, posterior, total):
    # randomLimit, SLUS 800A36D4. O parceiro decide antes do rival.
    # Confirmar que o fluxo de chamadas do ciclo alcança o RNG registrado.
    primeiro = avancar(anterior)
    estado = primeiro
    for _ in range(100):
        if estado == posterior:
            return ((primeiro >> 16) & 0x7fff) * total >> 15
        estado = avancar(estado)
    raise ValueError("O gerador não atingiu o estado registrado no ciclo")


def reconstruir():
    ram = (REF / "29.ram").read_bytes()
    pesos = pesos_parceiro(ram)
    with (REF / "sementes.tsv").open(encoding="utf8", newline="") as arquivo:
        casos = {int(l["caso"]): l for l in csv.DictReader(arquivo, delimiter="\t")}
    exigir(set(casos) == set(range(33)), "Faltam casos da captura original")
    exigir(hashlib.sha256(ram).hexdigest() == casos[0]["sha256_ram"], "RAM inicial divergente")
    linhas = ["\t".join(CABECALHO)]
    iniciais, pausas = [], 0
    for caso in range(1, 33):
        dados = zlib.decompress((REF / f"semente-{caso:02}-duelo.zlib").read_bytes())
        ref = casos[caso]
        exigir(len(dados) == TAM * int(ref["duracao_ciclos"])
               and hashlib.sha256(dados).hexdigest() == ref["sha256"],
               f"Captura divergente no caso {caso}")
        anterior = int(ref["semente"])
        exigir(anterior == (inteiro(ram, 0x846c) + caso * 0x1e3779b9) & 0x7fffffff,
               f"Semente divergente no caso {caso}")
        espera_anterior = 0
        for pos in range(0, len(dados), TAM):
            ciclo, posterior = struct.unpack_from("<HI", dados, pos)
            exigir(ciclo == 1 + pos // TAM and inteiro(dados, pos + PARCEIRO + 84) == 3,
                   f"Ciclo ou rival inesperado no caso {caso}")
            espera, = struct.unpack_from("<h", dados, pos + LUTADOR + 40)
            pausa = int(espera == 80 and espera_anterior != 80)
            if ciclo == 1 or pausa:
                sorteio = primeiro_sorteio(anterior, posterior, sum(pesos))
                exigir((sorteio >= pesos[0]) == pausa,
                       f"Decisão divergente no caso {caso}, ciclo {ciclo}")
                if ciclo == 1:
                    if pausa:
                        iniciais.append(caso)
                    else:
                        exigir(espera == 0 and dados[pos + PARCEIRO + 46] == 46,
                               f"Spit Fire inicial ausente no caso {caso}")
                pausas += pausa
                linha = (caso, ciclo, anterior, sorteio, pausa, espera)
                linhas.append("\t".join(map(str, linha)))
            anterior, espera_anterior = posterior, espera
    exigir(iniciais == [4, 8, 17, 21, 30] and pausas == 62 and len(linhas) == 90,
           "Contagem inesperada de decisões de Your Call")
    print("Pesos 55, 5, 5 confirmados em 32/32 decisões iniciais e 62/62 inícios de pausa.")
    print("89 registros distintos. 27 ataques e 5 pausas no ciclo 1. Casos em pausa", *iniciais)
    return ("\n".join(linhas) + "\n").encode("ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verificar", action="store_true", help="Confere o TSV sem regravá-lo.")
    args = parser.parse_args()
    conteudo = reconstruir()
    if args.verificar:
        exigir(TSV.read_bytes() == conteudo, "O TSV diverge das capturas")
        print("TSV conferido.", TSV.name)
    else:
        TSV.write_bytes(conteudo)
        print("TSV gravado.", TSV.name)
