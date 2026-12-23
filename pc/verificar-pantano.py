"""Audita sem gravação os eventos de Pântano Geko, Vila do Volume e Floresta Nebulosa.

    python -B pc/verificar-pantano.py
    python -B pc/verificar-pantano.py --falas

As referências são offsets em bytes no DG.SCN USA. Os dados dos atores
e saídas vêm dos MAP, o elenco inicial do MAPHEAD e as duas operações de
sorteio e bloqueio do SLUS. Não abre o jogo nem lê cartões do jogador.
"""
import argparse
import json
from pathlib import Path
import runpy
import struct

import numpy as np
from scipy.ndimage import label


def verificar(g, listar):
    r, ev, inicio = g["r"], g["eventos"], g["inicio"]
    npc, ponto, ativar = g["npc"], g["ponto"], g["ativar"]

    # A ficha e a colocação devem corresponder ao mesmo ator do disco.
    # Não basta comparar totais. As coordenadas de algumas espécies são
    # reutilizadas por elencos diferentes antes e depois do feitiço.
    base = Path(__file__).parent / "recursos/dados"
    atores = json.loads((base / "pantano.json").read_text(encoding="utf-8"))
    grupos = json.loads((base / "grupos.json").read_text(encoding="utf-8"))["registros"]
    assert len(atores) == 46
    for registro in atores:
        pos, ficha = registro["pos"], registro["ficha"]
        real, bruto = npc(pos["area"], pos["indice"])
        assert pos == real
        assert [ficha[k] for k in ("pv","pm","atq","def","vel","int","bits")] == list(bruto[13:20])
        assert ficha["golpes"] == list(bruto[22:26])
        assert ficha["pesos"] == list(bruto[26:30])

    # MAPHEAD combina uma seleção exclusiva (só com névoa densa)
    # com os dois turnos. A mesma posição pode ser usada em dois blocos.
    turnos = {
        116: ((0,1,2), (3,4), (5,6)),
        117: ((1,2,3), (4,5), (6,7)),
        118: ((0,), (1,2), (3,4)),
        121: ((0,1,2), (3,4,5), (6,7)),
        138: ((), (0,1,2), (3,4,5)),
        139: ((), (0,1), (2,3)),
    }
    esperados = {}
    for area, blocos in turnos.items():
        if area < 138:
            h = ativar(area)[1]
            h = h[h.index(114,6)-2:]
            assert h[:6] == (25,1,114,129,147,24)
            denso, dia, noite = blocos
            assert tuple(i - 256 for i in h[:h.index(254)] if 256 <= i <= 264) == denso
            h = h[h.index(254)+1:]
            assert tuple(i - 256 for i in h[:h.index(22)] if 256 <= i <= 264) == dia
            assert tuple(i - 256 for i in h[h.index(22)+2:] if 256 <= i <= 264) == noite
        for turno, indices in zip((3,1,2), blocos):
            for i in indices:
                n, _ = npc(area, i)
                chave = (area, n["id"], *n["p"])
                esperados[chave] = esperados.get(chave, 0) | turno
    obtidos = {(n["area"], n["id"], *n["p"]): n["turno"]
               for n in grupos if n["area"] in turnos}
    assert obtidos == esperados, (esperados.keys() - obtidos.keys(), obtidos.keys() - esperados.keys())
    assert all(n.get("sem_arena", False) == (n["id"] == 110)
               for n in grupos if n["area"] in turnos)
    print(f"46 atores iguais aos do disco. {len(obtidos)} posições para grupos, entre elas cinco Gekomon sem inscrição na arena.")

    def falas(n, k, fim):
        s = ev(n)[k][:fim]
        textos = {}
        for i, op in enumerate(s[:-1]):
            if op == 26 and s[i+1] >= 256:
                msg = "".join(c if c.isprintable() else " " for c in g["fala"](s, i))
                textos[i] = msg
                if listar:
                    print(f"{n}/{k}  0x{inicio(n,k)+2*i:06x}  {msg}")
        return textos

    def mips(addr):
        return struct.unpack_from("<I", g["exe"], addr - 0x80090000)[0]

    def saidas(n):
        return {k: (a, i) for k, a, i, _ in r["saidas"](n)}

    # Os últimos setores de DG.SCN podem repetir fragmentos de outro
    # evento. Conferir a tabela de eventos de cada mapa e o fim 0xff.
    assert [g["nomes"][i] for i in range(138,142)] == ["STIC01","STIC02","GKYO01","GKYO02"]
    assert [ativar(i)[1][1] for i in range(138,142)] == [133,134,5,135]
    assert set(ev(138)) == {254,5,6,7,8,9,10} and set(ev(139)) == {254,5,6,7,8,9}
    assert set(ev(141)) == {254,5,6,7,8,81}
    assert ev(141)[254] == (254,)
    assert {inicio(140, i) for i in ev(140)} == {0x9014} and ev(140)[8][0] == 255
    assert saidas(138) == {110:(77,3), 111:(139,0)}
    assert saidas(139) == {110:(138,1), 111:(140,0), 112:(115,0)}
    assert saidas(140) == {110:(139,1), 111:(141,0)}
    assert saidas(141) == {110:(140,1)}
    assert saidas(115) == {110:(139,2), 111:(116,0), 112:(120,0)}
    assert saidas(119) == {110:(118,1), 111:(121,1), 112:(144,0)}
    assert saidas(121)[112] == (95,1)

    # 36 usa limite inclusivo. Se sorte == 0 e 309 ausente, encerra
    # MAPHEAD depois de carregar o ator de índice 4 em lugar da patrulha.
    assert mips(0x80102D28) == 0x20440001
    # O operador 11 usa <= e o 13 usa <. A distinção muda as chances
    # da floresta e também a transição de horário das duas patrulhas.
    assert mips(0x801154C4 + 3*4) == 0x80106710
    assert mips(0x80106710) == 0x00C5102B and mips(0x80106718) == 0x38420001
    assert mips(0x801154C4 + 5*4) == 0x80106724 and mips(0x80106724) == 0x00A6102B
    a, h = ativar(139)
    assert a == 0x1DEA and h[6:20] == (
        36, 0x26E, 25, 11, 110, 129, 309, 24, a+40, 25, 0x6D46, 0x6D47, 4, 254
    )
    for n, dia, noite in ((138, (0,1,2), (3,4,5)), (139, (0,1), (2,3))):
        h = ativar(n)[1][6 if n == 138 else 20:]
        assert h[:7] == (0x6925,25,10,0x76B,141,0x136B,24)
        for indices, especie, destino in ((dia,67,267), (noite,110,None)):
            segundo = h[h.index(22)+2:] if especie == 110 else h[:h.index(22)]
            assert tuple(i-256 for i in segundo if 256 <= i <= 261) == indices
            for i in indices:
                ator, v = npc(n,i)
                assert ator["id"] == especie and ator["evento"] == 5+i
                assert v[11:13] == ((1200,3500) if especie == 67 else (2100,2000))
                s = ev(n)[5+i]
                j = s.index(39)
                assert s[j:j+4] == (39,103,1,102)
                assert s[j+4:j+7] == (28,destino,254) if destino else s[j+4] == 254
                falas(n,5+i,j)
    # As duas ordens 124 tornam as células intransitáveis. O MIPS
    # usa um limite superior exclusivo para coluna e linha e grava 128.
    assert mips(0x80115754) == 0x80104EA0 and mips(0x80104EDC) == 0x0C03040F
    assert [mips(p) for p in (0x800C1078,0x800C107C,0x800C1088,0x800C1098)] == [
        0x24030080,0xA0430000,0x00E9082A,0x00AA082A
    ]
    s = ev(139)[254]
    assert s[33:49] == (25,0,319,24,126,25,87,280,87,281,87,282,87,283,22,142)
    assert s[49:] == (124,32,39,0x809,124,35,34,0x808,254)
    piso = r["terrenos"][139].grade.copy()
    assert label(piso != 128)[1] == 1
    for i in (49,53):
        _, x, y, tam = s[i:i+4]
        piso[y:y+(tam>>8), x:x+(tam&255)] = 128
    regioes, total = label(piso != 128)
    regioes_saida = [set(regioes[piso==k]) for k in (110,111,112)]
    assert total == 2 and regioes_saida[0] == regioes_saida[2] != regioes_saida[1]
    print("139 sem 319 bloqueia apenas a subida para GKYO01. STIC01 e MIST01 continuam ligados.")

    # Otamamon isolado. A segunda opção recusa o confronto, a primeira
    # inicia a luta e só o ramo posterior ao combate aciona o transporte.
    ator, v = npc(139,4)
    assert ator["p"] == [368.827,580.248] and ator["id"] == 109 and ator["ang"] == 0.03735
    assert v[11:20] == (1100,1000,1100,1000,150,150,150,150,50)
    assert v[22:30] == (46,47,255,255,50,50,0,0)
    assert inicio(139,9) == 0x5E978
    s = ev(139)[9]
    assert s[110:113] == (0x210,0x2AC,0x436)
    assert s[154:172] == (28,1,30,0x1FA,30,0x9FB,30,0xFFFC,30,0xFFFD,39,103,1,102,29,1,30,250)
    assert s[203:207] == (28,309,22,0x316)
    assert s[207:211] == (0x94E,0xFF52,0xFE7C,1)
    assert s[211:219] == (25,13,0x365,24,0x33E,25,31,0x165)
    assert s[255:264] == (0x6E46,0x6E47,3,0x6E47,5,0x6E47,6,0x6E47,7)
    assert [npc(139,i)[0]["id"] for i in (3,5,6,7)] == [110]*4
    assert s[349:351] == (0x8D4B,0x500) and s[407] == 254
    txt = falas(139,9,408)
    assert "ignore" in txt[113] and "master" in txt[286]
    print("Otamamon em 139/9, chance de 1 em 3 sem 309. Vitória marca 309 e vai para 141/5.")

    # ShogunGekomon. O combate em 139 é a única chegada especial a 141/5.
    for i, (id_, pos) in enumerate((
        (119,[386.738,168.529]), (110,[254.216,233.833]),
        (110,[474.122,285.687]), (110,[319.886,454.866]),
    )):
        ator = npc(141,i)[0]
        assert (ator["id"], ator["evento"], ator["p"]) == (id_,5+i,pos)
    s = ev(141)[5]
    assert s[:8] == (0xFD52,0xFFB3,119,0,0xFC4E,397,151,0)
    assert ponto(141,-77,119) == [311.268,278.976]
    assert ponto(141,397,151) == [384.466,292.159]
    assert s[335:338] == (25,1,112) and s[353:356] == (25,0,112)
    assert s[499:507] == (25,0,147,24,0x414,25,22,0x972)
    assert s[1186:1194] == (28,319,28,114,80,0xAFD,0xC84A,254)
    assert s[1349:1355] == (25,0,0,164,0x543,1)
    assert s[1388:1394] == (29,3,100,0xD64,40,0x143)
    assert s[1665:] == (28,319,80,0xAFD,0xC84A,254)
    txt = falas(141,5,1671)
    assert "spell" in txt[918] and "Digital Sea Bass" in txt[1319]
    assert "Numemon" in falas(141,81,396)[103]
    s = ev(141)[81]
    assert s[12:18] == (0x6722,25,0,116,137,0xE67) and s[243:245] == (29,116)
    assert s[249:252] == (25,0,122) and s[255:258] == (30,0x5FE,0x164)
    assert s[268:272] == (41,0x175,28,46) and s[370:373] == (25,0,319)
    assert ev(141)[6][:3] == (25,0,122) and ev(141)[7][-3:] == (28,122,254)
    assert "Lake" in falas(141,6,74)[7] and "Merit" in falas(141,7,235)[105]
    assert ev(141)[8][:3] == (25,1,205) and ev(141)[8][390:392] == (254,255)
    assert "joined the Arena" in falas(141,8,391)[362]
    palavras = np.frombuffer(g["scn"],"<u2")
    assert not np.any((palavras[:-1]==28)&(palavras[1:]==310))
    print("141/5 abre o caminho (319). Sem 147 concede 114, com 147 dá o peixe 67.")
    print("141/8 anuncia a entrada na arena com 205, mas a edição USA não grava 310.")

    # A ordem de cada tupla é área, evento, rota com guia, chance de A, A, B.
    portas = (
        (116,51,(117,0),69,(117,0),(121,0)),
        (116,52,(118,0),49,(118,0),(121,0)),
        (117,51,(116,1),49,(116,1),(121,2)),
        (117,53,(121,0),69,(121,0),(116,0)),
        (118,51,(116,2),69,(116,2),(121,1)),
        (118,52,(119,0),69,(118,0),(116,0)),
        (121,51,(117,1),69,(117,1),(118,1)),
        (121,52,(119,1),69,(117,1),(121,2)),
    )
    for n in (115,121):
        assert ev(n)[254][-3:] == (28,112,254)
    for n, k, normal, corte, a, b in portas:
        def alvo(i):
            assert s[i]&255 == 75 and s[i+1]>>8 == 255
            return s[i]>>8, s[i+1]&255
        s = ev(n)[k]
        assert s[4:10] == (25,0,114,64,147,24)
        assert alvo(12) == normal == saidas(n)[k]
        aux = 14
        if normal[0] == 119:
            assert s[14:20] == (31,0x178,25,8,0xA78,24)
            assert s[22:24] == (30,120) and alvo(24) == normal
            aux = 26
        assert s[aux:aux+5] == (36,0x636E,25,13,110+256*corte)
        assert alvo(aux+8) == a and alvo(aux+12) == b
    print("8 saídas na névoa, rotas com 114 ou 147 e contador 120 na décima tentativa.")

    s = ev(119)[51]
    assert s[:8] == (25,1,147,24,160,25,28,147)
    assert s[13:21] == (0xFD52,0xF9BA,166,1,0xFC4E,0xFA81,465,1)
    assert s[57:60] == s[154:157] == (25,0,309)
    assert s[1435:1443] == (25,1,148,24,0xC1C,25,28,148)
    assert s[1479:1483] == (0x2564,22,0xC1E,254)
    assert "eighty years" in falas(119,51,1687)[475]
    s = ev(119)[5]
    assert s[55:59] == (0x310,0xE96,0xED8,0x1136)
    assert s[142:144] == (22,0x438)
    assert inicio(119,5)-0xDB6+0x438 == inicio(119,51)+472*2
    assert s[380:386] == (30,0x5FE,30,0xF6,0xD649,0x764)
    assert s[439:445] == (30,0x5FE,30,0x1F6,0xD649,0x764)
    assert "wisdom" in falas(119,5,462)[267]
    # TRN_REL seleciona animação 9 em MIST05 (119), mas ao calcular o
    # ganho, a única chamada a 0x800897F8 passa a1=0 em 0x4B74. Assim
    # prevalece a base normal (+10 PM, +8 inteligência), não o ramo +15.
    with r["DISC"].open("rb") as f:
        trn = r["Disc"](f)["TRN_REL.BIN"]
    assert trn.count(struct.pack("<I",0x0C0225FE)) == 1
    for addr, instr in {
        0x4694:0x24010077, 0x4698:0x10810032, 0x47AC:0x24050009,
        0x4B74:0x00002821, 0x4B78:0x0C0225FE,
        0x106C:0x2402000A, 0x1074:0x24020008, 0x10A8:0x2402000F,
        0x107C:0x24020006, 0x1084:0x24020001,  # cansaço, energia e humor
        0x1AD8:0x28410046, 0x1AF0:0x2042FFFD, 0x1B08:0x2042FFFD,
        0x1B1C:0x204204B0, 0x1B2C:0x20420001,  # 1200 unidades, uma hora
    }.items():
        assert struct.unpack_from("<I", trn, addr)[0] == instr
    print("Cherrymon em 119/51. História, treino de inteligência e saída em 119/5.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--falas", action="store_true", help="ler os textos do disco e seus offsets")
    verificar(runpy.run_path(str(Path(__file__).with_name("exportar-campanha.py"))), parser.parse_args().falas)
