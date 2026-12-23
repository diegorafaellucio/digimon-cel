"""Exporta a programação e as fichas da Arena da Cidade do disco USA local.

Uso com Python 3.10 ou mais recente: python -B pc/exportar-arena.py
Não lê cartões nem inicia o jogo. Os nomes das funções vêm de
https://github.com/jype0/dw_decomp/tree/main/config/us.
As quatro cópias das listas de espécies no DG.SCN são conferidas entre si.
O evento de entrega dos prêmios é independente da tabela de inscrições.
"""
import json
from pathlib import Path
import runpy
from struct import unpack_from
import sys

sys.dont_write_bytecode = True
PC = Path(__file__).resolve().parent
torneio = runpy.run_path(str(PC / "exportar-torneio.py"))
DISC, Disc, u16 = (torneio[k] for k in ("DISC", "Disc", "u16"))


def exigir(condicao, mensagem):
    if not condicao:
        raise ValueError(mensagem)


def tabela_cena(cenas, numero):
    """Lê os eventos 10 e 11 como getCupDataJumpTable, sem executar o roteiro."""
    ini, fim = unpack_from("<II", cenas, numero * 4)
    cena = cenas[ini:fim]
    eventos = dict(unpack_from("<HH", cena, i) for i in range(2, u16(cena, 0) - 2, 4))

    def salto(pos, indice):
        op, destino = unpack_from("<HH", cena, pos + indice * 4)
        exigir(op == 22 and destino < len(cena), f"Salto inválido na cena {numero}")
        return destino

    def lista(pos):
        exigir(u16(cena, pos) == 107, f"Esperava lista na cena {numero} em {pos:#x}")
        valores = []
        for x in cena[pos + 2:]:
            if x >= 254:
                return valores
            valores.append(x)
        raise ValueError(f"Lista sem terminador na cena {numero}")

    copas = []
    for i in range(22):  # 22 é a Beetle Cup, tratada à parte.
        entrada = salto(eventos[10], i)
        # A coluna 0 guarda a apresentação em texto. As demais são dados.
        campos = [lista(salto(entrada, j)) for j in range(1, 5)]
        requisitos, penalizados, permitidos, participantes = campos
        exigir(len(requisitos) == 3 and permitidos, f"Requisitos malformados na copa {i}")
        exigir(set(penalizados) <= set(permitidos), f"Penalidade inválida na copa {i}")
        for grupo in (penalizados, permitidos, participantes):
            exigir(len(grupo) == len(set(grupo)), f"ID repetido na copa {i}")
        # DGET_REL +0x7ec verifica o mínimo de flags 200+id entre os
        # participantes. O terceiro byte controla o requisito complementar.
        # 1 pede a flag 18, 2 usa a lista do evento 11. Valores maiores
        # contam o prefixo da lista até o primeiro id que excede o limite.
        # +0x77c e +0xa1c aplicam os bits de penalidade e de inscrição.
        copas.append(dict(requisitos=requisitos, penalizados=penalizados,
                          permitidos=permitidos, participantes=participantes))
    return copas, lista(eventos[11])


def ficha(jogo, escala, especie):
    # STD_initializeOpponent em 0x80056e2c. A base vem da copa selecionada.
    pos = 0x12ceb4 - 0x90000 + 52 * especie
    nivel = jogo[pos + 29]
    multi, divisor = escala[nivel]
    tecnicas = jogo[pos + 35:pos + 51]
    golpes = [g for g in tecnicas[:15] if g != 255 and not 58 <= g <= 112]
    final = next((g for g in tecnicas if 58 <= g <= 112), 255)
    exigir(golpes and all(g < 58 for g in golpes), f"Técnicas inválidas para ID {especie}")
    # A estrutura de Candidato é compartilhada com a Copa dos Besouros.
    # O zero nesta ficha neutra é substituído por copas[id].base na disputa.
    return dict(id=especie, nivel=nivel, base=0, multi=multi, divisor=divisor,
                golpes=golpes, finalizador=final)


def extrair():
    # O exportador da Copa dos Besouros já identifica a revisão do jogo e
    # lê os três pares de multiplicadores nas instruções de STD_REL.BIN.
    besouros = torneio["extrair"]()
    escala = {f["nivel"]: (f["multi"], f["divisor"]) for f in besouros}
    exigir(set(escala) == {3, 4, 5}, "Escalas de nível ausentes")
    with DISC.open("rb") as arquivo:
        disco = Disc(arquivo)
        jogo = disco["SLUS_010.32"]
        cenas = disco["SCN/DG.SCN"]
        cabecalho = disco["SCN/MAPHEAD.SCN"]
        std = disco["STD_REL.BIN"]
        dget = disco["DGET_REL.BIN"]

    # ROOM13 e ROOM19 apontam para o mesmo roteiro da Arena da Cidade.
    for area in (208, 223):
        op, cena, indice = unpack_from("<HHH", cabecalho, u16(cabecalho, 4 * (area + 1)))
        exigir((op, cena, indice) == (251, 168, area), "Roteiro da arena inesperado")
    grupos, ultimates = tabela_cena(cenas, 168)
    for numero in (102, 209, 213):
        exigir(tabela_cena(cenas, numero) == (grupos, ultimates),
               f"Os registros da cena {numero} divergem da arena")

    # DGET_REL.BIN +0x74..0xf8 indexa 30 linhas de seis bytes a partir de
    # 0x80130198. Preservar a ordem dos cartões e o dia 30, sem evento.
    lui, addiu = unpack_from("<II", dget, 0x90)
    exigir((lui, addiu) == (0x3c028013, 0x24420198), "Calendário USA não reconhecido")
    calendario = []
    for dia in range(30):
        pos = 0x130198 - 0x90000 + dia * 6
        linha = jogo[pos:pos + 6]
        ids = list(linha.split(b"\xff", 1)[0])
        exigir(all(i < 22 for i in ids) and len(ids) == len(set(ids))
               and all(x == 255 for x in linha[len(ids):]), "Dia inválido no calendário")
        calendario.append(ids)
    agendadas = {i for dia in calendario for i in dia}
    exigir(agendadas == set(range(22)) - {5} and sum(map(len, calendario)) == 116
           and not calendario[-1], "Calendário inesperado para o disco USA")

    def texto(tabela, i):
        ptr, = unpack_from("<I", jogo, tabela - 0x90000 + i * 4)
        pos = ptr - 0x80090000
        exigir(0 <= pos < len(jogo), "Endereço de nome de torneio inválido")
        return jogo[pos:jogo.index(b"\0", pos)].decode("ascii")

    copas = []
    for i, grupo in enumerate(grupos):
        nome = texto(0x1300e0, i)
        letra = texto(0x13013c, i)
        base = u16(std, 0x799b4 - 0x52ae0 + i * 2)
        # Grade R consta na lista de nomes. Não aparece em nenhum dos
        # 30 dias e seu registro não tem base de atributos nem elenco fixo.
        exigir((i == 5) == (base == 0) == (not grupo["participantes"]),
               f"Base ou lista de candidatos inesperada na copa {i}")
        copas.append(dict(id=i, nome=nome, letra=letra, base=base, **grupo))

    # Após a pré-seleção no SLUS 0x800e6928, STD_tournamentMain troca
    # somente os IDs dos adversários. As flags de seleção usam os IDs de
    # origem. A identidade do jogador deve ser preservada por posição.
    substituicoes = []
    for pc in (0x57a0c, 0x57a28, 0x57a44):
        pos = pc - 0x52ae0
        origem, destino = u16(std, pos), u16(std, pos + 12)
        exigir((u16(std, pos + 2), u16(std, pos + 14)) == (0x2401, 0x2402),
               "Troca de participante não reconhecida")
        substituicoes.append([origem, destino])

    ids = {id_ for grupo in grupos for id_ in grupo["participantes"]}
    exigir(len(ids) == 102 and all(a in ids and b in ids for a, b in substituicoes),
           "Elenco incompleto")
    fichas = [ficha(jogo, escala, i) for i in sorted(ids)]
    por_id = {f["id"]: f for f in fichas}
    exigir(all(por_id[f["id"]] == dict(f, base=0) for f in besouros),
           "Fichas comuns às duas arenas divergentes")
    return dict(calendario=calendario, copas=copas, fichas=fichas,
                ultimates=ultimates, substituicoes=substituicoes)


if __name__ == "__main__":
    dados = extrair()
    saida = PC / "recursos" / "dados" / "arena.json"
    saida.parent.mkdir(parents=True, exist_ok=True)
    saida.write_text(json.dumps(dados, indent=2) + "\n", encoding="utf-8")
    print(f"{len(dados['calendario'])} dias, {len(dados['copas'])} copas, "
          f"{len(dados['fichas'])} fichas em {saida}")
