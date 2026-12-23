"""Gera o cardápio do restaurante a partir dos scripts de ROOM05A e ROOM05B.

python -B pc/cardapio.py          grava pc/recursos/dados/cardapio.tsv
python -B pc/cardapio.py --teste  compara a tabela com o disco, sem gravação

Os endereços no TSV são deslocamentos em bytes no DG.SCN da edição USA.
Apenas os nomes são traduções. Os efeitos vêm das instruções, mesmo quando
as mensagens na tela dizem outra coisa.
"""
import argparse
import runpy
from pathlib import Path

PC = Path(__file__).resolve().parent
ARQUIVO = PC / "recursos/dados/cardapio.tsv"

NOMES = {
    133: ("Lámen de fogo", "Curry ardente", "Caldeirão de lava"),
    132: ("Macarrão do dragão", "Pizza Zaurus", "Hambúrguer jurássico"),
    144: ("Bife T-bone", "Bife T-bone DX", "Bife fantasma"),
    145: ("Milk-shake de neve", "Sorvete", "Raspadinha"),
    150: ("Salada espacial", "Sopa de OVNI", "Menu galáctico"),
    174: ("Ovo cozido mágico", "Omelete mágica", "Tigela de ovo mágica"),
}


def extrair(g):
    un, exe, indices = g["un"], g["exe"], g["indices"]
    # getStatsPointer, scriptCompareCondition, scriptCompareMoney.
    assert un("I", exe, 0x8530C + 20*4) == (0x8010248C,)  # PARTNER_PARA + 0x42
    assert un("I", exe, 0x854AC + 3*4) == (0x8010528C,)
    assert un("I", exe, 0x854AC + 5*4) == (0x801052AC,)
    assert un("6H", exe, 0xA0318) == (999, 999, 999, 999, 9999, 9999)
    assert un("H", exe, 0xA0318 + 20*2) == (99,)

    linhas = []
    for secao in (217, 218):
        for sala in (214, 215):
            assert indices(g["eventos"](sala)[81], (23, secao, 51))
        base, s = g["script_externo"](secao, 51)

        # Os destinos de salto são relativos à seção, não ao evento 51.
        cab = base - un("I", g["scn"], secao*4)[0]
        def destino(offset):
            assert offset % 2 == 0 and offset >= cab
            return (offset-cab)//2

        # Cada bloco da recepção confere a flag de recrutamento e o PStat
        # 27 com o índice de NPC. Seguir esses saltos evita ler o enchimento
        # final de setor, que repete um pedaço do primeiro menu.
        for ordem in range(3):
            indice = 3*(secao-217) + ordem
            atc = g["npc"](214, indice)[0]["id"]
            assert g["npc"](215, indice)[0]["id"] == atc
            cond = indices(s, (136, 27+256*indice, 24))[0]
            assert s[cond-3:cond] == (25, 0, (209,208,222,223,228,256)[indice])
            i = s.index(22, cond+3)
            menu = destino(s[i+1])
            assert s[menu:menu+2] == (0xFF1B, 0x0310)
            inicio = [destino(v) for v in s[menu+2:menu+5]]
            volta = s.index(18, menu+5)
            assert s[volta+1] == 22
            inicio.append(destino(s[volta+2]))
            for nome, de, ate in zip(NOMES[atc], inicio, inicio[1:]):
                grupo = s[de:ate]
                assert grupo[:3] == (25, 37, 512) and grupo[4] == 0
                preco = grupo[3]
                fome, = indices(grupo, (25, 1, 640, 99, 4, 24))
                pagamentos = indices(grupo, (43, preco, 0))
                ovos = atc == 174
                assert len(pagamentos) == (3 if ovos else 1)
                assert len(indices(grupo, (36, 622))) == int(ovos)
                for opcao, pago in enumerate(pagamentos):
                    k = pago-22
                    assert fome < k
                    if ovos:
                        assert grupo[k-6:k-3] == (25, 11, 110+256*opcao)
                    # Operações 0x35 somam e 0x36 subtraem. O byte superior
                    # seleciona o atributo, inclusive PV/PM máximos (04,05).
                    bloco = grupo[k:pago]
                    assert bloco[::2] == (0x35,0x135,0x235,0x335,0x435,0x535,
                                         0x836,0x935,0xA35,0xB35,0x1435)
                    a, d, v, b, pv, pm, c, h, disc, energia, peso = bloco[1::2]
                    linhas.append((atc, nome, preco, opcao, pv, pm, a, d, v, b,
                                   -c, h, disc, energia, peso, hex(base+2*(de+k))))
    assert len(linhas) == 24 and len({x[1] for x in linhas}) == 18
    return linhas


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--teste", action="store_true")
    args = parser.parse_args()
    linhas = extrair(runpy.run_path(str(PC / "exportar-campanha.py")))
    tsv = "atc\tprato\tbits\tvariante\tpv\tpm\tatq\tdef\tvel\tint\tcansaco\tfelicidade\tdisciplina\tenergia\tpeso\tdg_scn\n"
    tsv += "".join("\t".join(map(str, linha)) + "\n" for linha in linhas)
    if args.teste:
        assert ARQUIVO.read_text(encoding="utf8") == tsv
    else:
        ARQUIVO.write_bytes(tsv.encode("utf8"))
    print("6 chefs, 18 pratos e 24 efeitos conferidos com DG.SCN.")


if __name__ == "__main__":
    main()
