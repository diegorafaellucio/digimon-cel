"""Audita o Torneio dos Besouros no disco USA local, sem gerar recursos.

python -B pc/verificar-torneio.py [--falas]
As datas exibidas começam em 1. O interpretador usa 0..29. A grade é
indexada por linha e coluna. Os deslocamentos dos textos são bytes de DG.SCN.
"""
import argparse
from operator import eq, ne, ge, le, gt, lt
from pathlib import Path
import runpy
import struct

import numpy as np


def verificar(falas=False):
    g = runpy.run_path(str(Path(__file__).with_name("exportar-campanha.py")))
    scn, exe, un = g["scn"], g["exe"], g["un"]
    inicio, eventos = g["inicio"], g["eventos"]
    de, cab = g["ativar"](106)
    assert (de, cab) == (0x1812, (251, 102, 106, 30, 245, 6493, 28486, 28487, 0, 254))
    assert g["nomes"][106] == "BETL02"
    mapa = g["r"]["terrenos"][106]
    ator, bruto = g["npc"](106, 0)
    assert (ator["id"], ator["evento"], bruto[2:5]) == (111, 5, (580, 0, 630))
    assert ator["p"] == [534.581, 306.986] and ator["ang"] == -1.36594
    print(f"BETL02 (106), MAPHEAD.SCN 0x{de:X}. Tentomon 111 em {ator['p']}.")
    for chave, n in [(81, 15), (51, 20), (82, 0)]:
        celulas = np.argwhere(mapa.grade == chave)
        assert len(celulas) == n
        if n:
            # Célula real mais próxima da média, mesmo se a forma for côncava.
            y, x = celulas[np.argmin(((celulas - celulas.mean(axis=0)) ** 2).sum(1))]
            xy = g["ponto"](106, int(100*x - 4950), int(4950 - 100*y))
            print(f"  Evento {chave}, {n} células. Exemplo {xy}.")
    assert np.allclose(mapa.spawn[3], [436.186, 297.371], rtol=0, atol=0.001)
    recuo = g["ponto"](106, -126, 546)
    assert recuo == [428.975, 310.156] and mapa.grade[44, 48] == 0
    print(f"  Recuo {recuo}. Retorno 3 em {tuple(round(v,3) for v in mapa.spawn[3])}, evento 82 sem célula.")

    # Comandos de sistema. As palavras verificadas são instruções MIPS do
    # executável do disco. O identificador da função está no byte alto de 64.
    def codigo(addr, *esperado):
        assert un(f"{len(esperado)}I", exe, addr-0x80090000) == esperado, hex(addr)

    # scriptCompareValue, ordem dos códigos 0..5; op. 25 liga por E/OU.
    codigo(0x801154C4, 0x801066EC, 0x801066F8, 0x80106704, 0x80106710, 0x8010671C, 0x80106724)
    codigo(0x80115694, 0x8010425C)                  # função 33
    codigo(0x8010425C, *(w for flag in (37,38,39) for w in (0x0C041970,0x24040000+flag)))
    codigo(0x80104274, 0x878293D8, 0x24010016)     # dia interno
    codigo(0x80104284, 0x24020095)                 # 21 | 0x80 até a virada do dia
    codigo(0x800FC470, 0x30A2007F)                 # limpa o bit alto
    codigo(0x801042A0, 0x24040002, 0x24040003, 0x0C04191D, 0x24050016)
    codigo(0x801042B8, 0x24040004, 0x0C04191D)     # espécie inscrita
    codigo(0x801042C4, 0x10000326, 0)              # retorna sem cobrar
    codigo(0x800E6D64, 0x0C04197F, 0x24040025)     # mudou de espécie
    codigo(0x800E6DA0, 0x2E210000+720)             # lembretes às 12h e 20h
    codigo(0x800E6E58, 0x2E210000+1200)
    codigo(0x800E6DAC, 0x2E210000+1381)            # expira às 23h01
    codigo(0x80103450, 0x24010038)                 # ADD_TIME em minutos
    codigo(0x80103464, 0x02021021)
    codigo(0x80102D28, 0x20440001)                 # aleatório 0..máximo inclusive
    codigo(0x800E6C28, 0x0C04197F, 0x24040025)     # encerra inscrição
    codigo(0x800E6C48, 0x24020003)                 # três vitórias
    codigo(0x800E6C8C, 0x2242000F, 0x0C041970)     # campeão marca 15 + modalidade
    codigo(0x800E6CE8, 0x240400FF)                 # vitórias em PStat 255

    # DG.SCN, seção 102. Os eventos 10/11 são listas encadeadas por saltos.
    base, fim = un("2I", scn, cab[1]*4)
    assert base == 0x46000
    s = un(f"{(fim-base)//2}H", scn, base)
    assert [inicio(106,k) for k in (254,81,51,82,10,11)] == [
        0x46020,0x469E4,0x46786,0x469EA,0x46E66,0x488C8
    ]
    assert eventos(106)[81] == (22,0x22,254)
    codigo(0x800E6998, 0x24010016, 0x12410018)     # 22 ignora flags da cidade
    codigo(0x800E6B78, 0x0C028DB5)                 # sorteio no restante da lista
    codigo(0x800E6BCC, 0x240200FF, 0xA2020000)     # remove a escolha
    p = inicio(106,10)
    for n in (22,4):
        op, rel = un("2H", scn, p+4*n)
        assert op == 22
        p = base+rel
    assert p == 0x48D24 and un("H",scn,p)[0] == 107
    rivais = tuple(scn[p+2:scn.index(b"\xfe", p+2)])
    assert rivais == (67,74,102,111,19,32,51,60)
    especies = rivais[-4:]
    print("Torneio 22. Sete sorteados sem reposição após excluir o parceiro.")
    print("  " + ", ".join(f"{k} {g['catalogo'][k]}" for k in rivais))

    # Seguir só os desvios usados no balcão e portão. Nunca executar código
    # do jogo. A resposta são os endereços das falas e o estado da inscrição.
    textos = {}
    def seguir(evento, dia, hora, parceiro, inscrito=False, escolhas=()):
        i = (inicio(106,evento)-base)//2
        dados = {103:parceiro,106:dia-1,107:hora}
        roteiro = []
        escolhas = iter(escolhas)
        for _ in range(64):
            w = s[i]
            if w == 254:
                return (roteiro, inscrito)
            if w == 25:
                i += 1
                cond = False
                while s[i] != 24:
                    modo, arg = s[i:i+2]
                    i += 2
                    if modo & 8:
                        valor = (eq,ne,ge,le,gt,lt)[modo&7](dados[arg&255],arg>>8)
                    else:
                        assert (modo,arg)==(1,37)
                        valor = not inscrito
                    if modo & 128:
                        cond = cond and valor
                    elif modo & 64:
                        cond = cond or valor
                    else:
                        cond = valor
                assert s[i+2] == 25
                i = i+3 if cond else s[i+1]//2
            elif w == 22:
                i = s[i+1]//2
            elif w == 26:
                roteiro.append(base+2*i)
                textos.setdefault(base+2*i, g["fala"](s,i))
                i = s.index(0,i+1)+1
            elif w == 0x210:
                assert s[i+3] == 26 and s[s.index(0,i+4)+1] == 18
                textos.setdefault(base+2*(i+3), g["fala"](s,i+3))
                i = s[i+1+next(escolhas)]//2
            elif w == 0x2164:
                inscrito = True
                i += 1
            elif w == 29:
                assert s[i+1]==37
                inscrito = False
                i += 2
            elif w == 0xFD4E:
                assert s[i+1:i+5] == (0xFF82,546,1,0xFD4A)
                i += 5
            elif w == 30:
                assert s[i:i+11] == (30,0x05FE,0x0664,0x6925,0x6938,360,0,0x6937,0x6A4B,0x5203,254)
                return ("luta",inscrito)
            elif w in (76,103):
                i += 2
            else:
                assert w in (0x6925,0x6722,0x051B,0xFD1B), (hex(base+2*i), hex(w))
                i += 1
        raise AssertionError("ciclo no roteiro")

    for dia in range(1,31):
        for hora in range(24):
            inscricao = dia==21 or dia==22 and hora<10
            for id_ in (*especies,3):
                _,ok = seguir(81,dia,hora,id_,False,(1,0))
                assert ok == (inscricao and id_ in especies)
            for inscrito in (False,True):
                resultado,_ = seguir(51,dia,hora,19,inscrito)
                motivo = (0x467A2 if dia!=22 else 0x46806 if not inscrito
                          else 0x46886 if hora<10 else 0x46950 if hora>=23 else None)
                assert resultado == ([motivo] if motivo else "luta"), (dia,hora,inscrito)
    assert seguir(81,22,9,32,False,(0,0)) == (
        [0x4627C,0x462FE,0x46390,0x463E6,0x4647A,0x46764],True)
    assert seguir(81,21,8,51,False,(1,1)) == ([0x4627C,0x46726],False)
    assert seguir(81,22,10,51,True,(0,)) == ([0x46632,0x46726],True)
    assert seguir(81,22,10,51,True,(1,)) == ([0x46632,0x46706],False)
    # O texto de torneio encerrado não encerra o script do inscrito.
    assert seguir(81,22,23,19,True,(0,)) == ([0x465D0,0x46632,0x46726],True)
    assert seguir(81,23,8,19,True) == ([0x46548],True)
    print("Inscrição gratuita do dia 21 à 0h até o dia 22 às 09h59. Admite 19, 32, 51, 60.")
    print("Portão no dia 22, 10h00–22h59 com flag 37. Avanço de 360 minutos, mesmo na derrota.")

    premio = eventos(106)[82]
    assert premio[:18] == (29,37,25,8,0x03FF,24,0x9FE,25,22,0xB1C,25,8,0x02FF,24,0xA0E,25,22,0xC36)
    assert premio[153:162] == (25,8,0x1603,24,0xC36,25,42,5000,0)
    assert premio[291:307] == (23,204,51,36,0x016E,25,8,0x1603,0x88,0x006E,24,0xD54,25,42,2000,0)
    assert premio[437:448] == (25,8,0x1603,0x88,0x016E,24,0xE64,25,42,2000,0)
    assert premio[401:405] == (40,0x157,28,346)
    for item in (39,112,87,88):
        primeiro,segundo = g["indices"](premio,(40,256+item))
        assert premio[segundo-4:segundo]==(28,3,0x64,0x0D64) and primeiro<segundo
    # Divergência do próprio roteiro. Os diálogos do ginásio usam a flag
    # 346 como histórico de torneio, mas só o ramo de vice com 87 a grava.
    assert scn.find(struct.pack("<HH",28,346)) == scn.rfind(struct.pack("<HH",28,346)) == 0x46D10
    assert eventos(107)[6][165:171] == (25,0,346,24,0x608,25)
    assert eventos(108)[6][:6] == (25,0,346,24,0x588,25)
    assert eventos(108)[6][279:289] == (0x6722,25,8,0x1367,72,0x2067,72,0x3367,72,0x3C67)
    # Depois do título, a rotina compartilhada com a arena avalia o histórico.
    # Os grupos abaixo são índices do cenário, diferentes dos IDs de lutadores.
    origem, medalhas = g["script_externo"](204, 51)
    assert origem == 0xA500E
    for pos, flag, salto, condicao in (
        (0,   364, 180, (25,0,15,128,16,128,17,128,18,128,19)),
        (83,  365, 358, (25,0,21,128,22,128,23,128,24,128,25)),
        (172, 366, 552, (25,0,26,128,27,128,28,128,29,24,552,25,25,0,30,128,31,128,32)),
        (269, 367, 726, (25,0,33,128,34,128,35,128,36)),
        (356, 368, 890, (25,32,529,100)),
    ):
        prefixo = condicao + (24,salto,25,25,1,flag,24,salto,25,28,flag,90,1792,65307)
        assert medalhas[pos:pos+len(prefixo)] == prefixo, flag
        assert "Medal" in g["fala"](medalhas, pos+len(prefixo))
    print("Evento 204/51 conferido no disco. Cinco verificações de medalhas, flags 364 a 368.")
    print("0–1 vitórias: 39. Duas: 2.000 Bits + 87 (flag 346) ou 88. Três: 5.000 Bits + 112.")
    print("Sem espaço, abre descarte e tenta entregar outra vez. Campeão passa por 204/51.")
    for i,w in enumerate(premio):
        if w == 26 and premio[i+1] >= 257:
            textos[inicio(106,82)+2*i] = g["fala"](premio,i)
    assert len(textos) == 30
    dicas = {}
    for area,uid in ((107,141), (108,169)):
        npc = g["npc"](area,1)[0]
        assert (npc["id"], npc["evento"]) == (uid,6)
        origem = inicio(area,6)
        bloco = eventos(area)[6][:(inicio(area,7)-origem)//2]
        for i,w in enumerate(bloco):
            if w == 26 and bloco[i+1] >= 257:
                dicas[origem+2*i] = g["fala"](bloco,i)
    for evento in (1241,1242):
        origem,bloco = g["script_externo"](0,evento)
        dicas[origem+6] = g["fala"](bloco,3)
    if falas:
        for offset,texto in sorted((textos | dicas).items()):
            print(f"  {offset:05X} {texto.replace(chr(18)+chr(3),'{torneio}')}")
    print(f"Verificação concluída. {len(textos)} falas e opções em BETL02, mais {len(dicas)} dicas e lembretes.")


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--falas", action="store_true", help="exibir as falas e os offsets de DG.SCN")
    verificar(parser.parse_args().falas)
