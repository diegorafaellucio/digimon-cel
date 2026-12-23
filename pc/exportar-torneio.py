"""Fichas da Beetle Cup, a partir do disco USA do jogador.

Os nomes das rotinas vêm dos mapas de símbolos de jype0/dw_decomp
(https://github.com/jype0/dw_decomp/tree/main/config/us). Dados e
imediatos de nível vêm dos arquivos locais. O exportador não executa o jogo.
"""
import json
from pathlib import Path
from struct import unpack_from
import sys

PC = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(PC.parent / "src" / "maps"))
from referencias import Disc, DISC


def u16(dados, pos):
    return unpack_from("<H", dados, pos)[0]


def participantes(cenas, copa):
    # getCupDataJumpTable(10,22) e getCupDataJumpTableEntry(entrada,4)
    # em startTournament (SLUS 800e6928), cena da área 106.
    ini, fim = unpack_from("<II", cenas, 102 * 4)
    cena = cenas[ini:fim]
    for i in range(2, len(cena), 4):
        tipo, tabela = unpack_from("<HH", cena, i)
        if tipo == 10:
            break
        if tipo == 0xffff:
            raise ValueError("Tabela das copas ausente no DG.SCN")
    else:
        raise ValueError("Cena do torneio inválida")

    def salto(pos, indice):
        tipo, destino = unpack_from("<HH", cena, pos + 4 * indice)
        if tipo != 22:
            raise ValueError("Salto inválido no roteiro da copa")
        return destino

    lista = salto(salto(tabela, copa), 4)
    if u16(cena, lista) != 107:
        raise ValueError("Lista de participantes desconhecida")
    ids = []
    for codigo in cena[lista + 2:]:
        if codigo >= 254:
            break
        ids.append(codigo)
    if len(set(ids)) != 8 or len(ids) != 8:
        raise ValueError("A lista da Beetle Cup difere da versão USA")
    return ids


def extrair():
    with DISC.open("rb") as arquivo:
        disco = Disc(arquivo)
        cenas = disco["SCN/DG.SCN"]
        std = disco["STD_REL.BIN"]
        jogo = disco["SLUS_010.32"]

    copa = 22
    if jogo[:8] != b"PS-X EXE" or jogo[0x9fdb4:0x9fdbf] != b"Beetle Cup\0":
        raise ValueError("Disco diferente de SLUS-01032 USA")
    # STD_OPPONENT_BASE_STATS[22]. O valor é multiplicado por 10 antes
    # do sorteio de PV e PM. Não há seis atributos fixos por espécie.
    base = u16(std, 0x799b4 - 0x52ae0 + 2 * copa)
    # STD_initializeOpponent escolhe o numerador (s1) e o divisor (s3).
    # Nível 3 copia o numerador para s3. Níveis 4 e 5 usam dois imediatos.
    def imediato(pc, reg):
        instr = unpack_from("<I", std, pc - 0x52ae0)[0]
        if instr >> 16 != 0x2400 + reg:
            raise ValueError("Instrução de multiplicador inesperada")
        return instr & 0xffff

    n3 = imediato(0x56f30, 17)
    escala = {
        3: (n3, n3),
        4: (imediato(0x56f44, 17), imediato(0x56f3c, 19)),
        5: (imediato(0x56f4c, 17), imediato(0x56f48, 19)),
    }
    fichas = []
    for especie in participantes(cenas, copa):
        pos = 0x12ceb4 - 0x90000 + 52 * especie
        nivel = jogo[pos + 29]
        multi, divisor = escala[nivel]
        tecnicas = jogo[pos + 35:pos + 51]
        # Mantém a ordem antes do filtro de custo de PM e do sorteio.
        golpes = [g for g in tecnicas[:15] if g != 255 and not 58 <= g <= 112]
        final = next((g for g in tecnicas if 58 <= g <= 112), 255)
        if not golpes or not all(0 <= g < 58 for g in golpes):
            raise ValueError(f"Lista de técnicas incompatível com a copa, ID {especie}")
        fichas.append(dict(id=especie, nivel=nivel, base=base, multi=multi,
                           divisor=divisor, golpes=golpes, finalizador=final))
    return fichas


if __name__ == "__main__":
    registros = extrair()
    saida = PC / "recursos" / "dados" / "torneio.json"
    saida.parent.mkdir(parents=True, exist_ok=True)
    saida.write_text(json.dumps(registros, indent=2) + "\n", encoding="utf-8")
    print(f"{len(registros)} fichas da Beetle Cup em {saida}")
