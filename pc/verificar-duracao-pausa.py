"""Verifica as pausas do parceiro de MAYO00 a partir das capturas USA.

Os ciclos são absolutos, começam em 1 e seguem o contador de batalha.
inicio é o sorteio de slot vazio (espera 80). ultimo_ciclo_reacao é o
ciclo em que o PS1 limpa o sinal de reação ainda no clipe, ou zero se
não houve reação. fim_pausa já tem espera zero. proxima_decisao é o
novo sorteio, que pode resultar em outra pausa. reacoes lista apenas
inícios ciclo:clipe, separados por vírgula. tecnicas registra na mesma
ordem o golpe do rival. Sem eventos as duas colunas contêm '-'.

Sem opções gera o TSV. --verificar lê e compara, sem executar o jogo.
"""

import argparse
import csv
import hashlib
import struct
import zlib
from collections import Counter
from pathlib import Path

PC = Path(__file__).resolve().parent
REF = PC.parent / "local/pc/referencia-luta"
SAIDA = PC / "testes/duracao-pausa.tsv"
CABECALHO = ("caso inicio ultimo_ciclo_reacao fim_pausa proxima_decisao "
             "reacoes tecnicas").split()
# Layout de sementes.py, um registro por ciclo. Duas entidades de 84 bytes,
# seguidas de dois lutadores de 60 e da fila de quatro objetos de ataque.
TAM, PARCEIRO, RIVAL, LUTADOR, CONTATOS = 414, 6, 90, 174, 294
EM_PAUSA = 0x800
EM_REACAO = 0x10 | 0x80  # dano ou defesa


def exigir(condicao, mensagem):
    if not condicao:
        raise ValueError(mensagem)


def ler_caso(caso, ref):
    dados = zlib.decompress((REF / f"semente-{caso:02}-duelo.zlib").read_bytes())
    exigir(hashlib.sha256(dados).hexdigest() == ref["sha256"]
           and len(dados) == TAM * int(ref["duracao_ciclos"]),
           f"Captura divergente no caso {caso}")
    # Índice zero reservado para o estado anterior ao primeiro ciclo.
    registros = [None]
    for base in range(0, len(dados), TAM):
        ciclo, = struct.unpack_from("<H", dados, base)
        exigir(ciclo == len(registros), f"Contador fora de ordem no caso {caso}")
        registros.append(memoryview(dados)[base:base + TAM])
    return registros


def espera(registro):
    return struct.unpack_from("<h", registro, LUTADOR + 40)[0]


def flags(registro):
    return struct.unpack_from("<H", registro, LUTADOR + 52)[0]


def golpe(anterior):
    # Contato no ciclo anterior, destino entidade 1, origem entidade 4.
    for pos in range(CONTATOS, CONTATOS + 112, 28):
        destino, origem = struct.unpack_from("<i20xi", anterior, pos)
        if (destino, origem) == (1, 4):
            return {46: 2, 51: 43}[anterior[RIVAL + 46]]
    raise ValueError("Reação sem contato do rival na fila de ataques")


def conferir_decisao(anterior, novo, contexto):
    # BTL_selectPartnerMove, Your Call de Agumon, pesos 55, 5 e 5.
    # A decisão é identificada pela fila ou pela pausa, não pelo início
    # da animação de ataque, que pode aguardar o ajuste de distância.
    rng, = struct.unpack_from("<I", anterior, 2)
    seguinte, = struct.unpack_from("<I", novo, 2)
    primeiro = (rng * 1103515245 + 12345) & 0xffffffff
    sorteio = ((primeiro >> 16) & 0x7fff) * 65 >> 15
    acao = flags(novo) & 0x8e0
    if sorteio >= 55:
        ok = espera(novo) == 80 and acao == EM_PAUSA
    else:
        ok = espera(novo) == 0 and acao in (0x40, 0x60) and novo[LUTADOR + 56] == 46
    exigir(rng != seguinte and ok, f"{contexto}, próxima decisão divergente")


def medir(caso, inicio, dados, duracoes):
    contexto = f"Caso {caso}, pausa {inicio}"
    fim = next(t for t in range(inicio + 1, len(dados)) if espera(dados[t]) == 0)
    reacoes, tecnicas = [], []
    ultimo = 0
    ativa = None
    # battle_main.c, BTL_tickPartnerAI e BTL_tickFighterStates. A espera
    # desce até 1 mesmo em reação. Só BTL_tickChargeState pode zerá-la.
    for t in range(inicio, fim + 1):
        reg = dados[t]
        esperado = max(1, 80 - (t - inicio)) if t != fim else 0
        exigir(espera(reg) == esperado and bool(flags(reg) & EM_PAUSA) == (t < fim),
               f"{contexto}, contador ou sinal divergente no ciclo {t}")
        clipe = reg[PARCEIRO + 46]
        estado = flags(reg) & EM_REACAO
        if estado and ativa is None:
            # O quadro 1 da defesa é mantido por vários ciclos. A borda
            # do sinal registra um único início durante esse intervalo.
            exigir((estado, clipe) in ((0x80, 37), (0x10, 40), (0x10, 41))
                   and reg[PARCEIRO + 28] == 1, f"{contexto}, início de reação inválido")
            tecnica = golpe(dados[t - 1])
            reacoes.append(f"{t}:{clipe}")
            tecnicas.append(str(tecnica))
            ativa = (t, clipe, tecnica)
        if ativa is not None:
            comeco, tipo, tecnica = ativa
            exigir(clipe == tipo, f"{contexto}, troca de clipe dentro da reação")
            if not estado:
                duracoes[tipo, tecnica, t - comeco] += 1
                ultimo = t
                ativa = None
    exigir(ativa is None and fim == max(inicio + 79, ultimo + 1),
           f"{contexto}, término inesperado no ciclo {fim}")
    conferir_decisao(dados[fim], dados[fim + 1], contexto)
    return (caso, inicio, ultimo, fim, fim + 1, ",".join(reacoes) or "-", ",".join(tecnicas) or "-")


def reconstruir():
    with (REF / "sementes.tsv").open(encoding="utf8", newline="") as arq:
        casos = {int(l["caso"]): l for l in csv.DictReader(arq, delimiter="\t")}
    linhas, duracoes = [], Counter()
    for caso in range(1, 33):
        dados = ler_caso(caso, casos[caso])
        for t in range(1, len(dados)):
            if espera(dados[t]) == 80 and (t == 1 or espera(dados[t - 1]) != 80):
                linhas.append(medir(caso, t, dados, duracoes))
    contagem = Counter(l[3] - l[1] for l in linhas)
    exigir(contagem == {79: 57, 82: 1, 90: 1, 92: 1, 107: 1, 119: 1},
           "Distribuição diferente das 62 pausas esperadas")
    exigir(duracoes == {(37, 2, 12): 14, (37, 43, 17): 3, (40, 2, 42): 8,
                        (40, 43, 42): 1, (41, 2, 42): 1, (41, 43, 42): 6},
           "Durações observadas das reações divergentes")
    print("62/62 pausas conferidas. 57 decisões após 80 ciclos e 5 adiadas pela reação.")
    print("33 reações. 14 defesas de chama, 3 defesas de soco e 16 recuos por dano.")
    return "".join("\t".join(map(str, linha)) + "\n" for linha in [CABECALHO, *linhas]).encode("ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verificar", action="store_true", help="Compara o TSV sem gravar.")
    args = parser.parse_args()
    conteudo = reconstruir()
    if args.verificar:
        exigir(SAIDA.read_bytes() == conteudo, "TSV diferente das capturas")
        print("TSV conferido.", SAIDA.name)
    else:
        SAIDA.write_bytes(conteudo)
        print("TSV gravado.", SAIDA.name)
