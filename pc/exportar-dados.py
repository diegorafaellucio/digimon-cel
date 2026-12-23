"""Exporta tabelas do disco USA local para o compêndio do jogo de PC.

As declarações de estruturas e os endereços usados para interpretar a edição
americana estão documentados em https://github.com/jype0/dw_decomp
(config/us/symbols*.txt, include/dw, src/main/evolution.c, src/trn/trn_reward.c).
Os dados vêm do disco do jogador. Não há download ou execução do original.
"""
import json
from pathlib import Path
import struct
import sys

PC = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(PC.parent / "src" / "maps"))
from referencias import Disc, DISC


# Tradução de interface. O nome original fica separado para buscas pelo disco.
ITENS_PT = """
Cura pequena|Cura média|Cura grande|Supercura|Disquete de PM|PM médio|PM grande|Disquete duplo
Multiuso|Onipotente|Proteção|Restauração|Super-restauração|Bandagem|Remédio|Disco de ataque
Disco de defesa|Disco de velocidade|Disco universal|Superdisco de ataque|Superdisco de defesa|Superdisco veloz|Piloto automático|Chip de ataque
Chip de defesa|Chip de inteligência|Chip de velocidade|Chip de PV|Chip de PM|Chip DV A|Chip DV D|Chip DV E
Penico portátil|Manual de treino|Travesseiro|Repelente|Sino de atração|Sapato da saúde|Carne|Carne gigante
Filé|Supercenoura|Rabanete-falcão|Folha espinhosa|Digicogumelo|Cogumelo gelado|Cogumelo nobre|Digipinha
Maçã azul|Fruta vermelha|Bolota de ouro|Fruta gigante|Noz doce|Superlegume|Figo-da-índia|Banana laranja
Fruta da força|Gelo da força|Folha da velocidade|Fruta do sábio|Inhame da força|Fruta calmante|Digianchova|Digipargo
Digitruta|Truta negra|Digibagre|Digirobalo|Carne estragada|Cogumelo feliz|Melão corrente|Garras cinzentas
Bola de fogo|Asa em chamas|Casco de ferro|Pedra Mono|Broca de aço|Presa branca|Asa negra|Clava com espinhos
Juba em chamas|Asa branca|Retalho rasgado|Anel elétrico|Chifre arco-íris|Galo|Unichifre|Elmo com chifre
Mandíbula-tesoura|Adubo|Leis de Koga|Garrafa de água|Estrela do Norte|Concha vermelha|Escama dura|Cristal azul
Cristal de gelo|Tônico capilar|Óculos de sol|Peça de metal|Osso fatal|Peça cibernética|Megamão|Bola de prata
Armadura de metal|Motosserra|Lança pequena|Bandagem em X|Arma de raios|Banana dourada|Ovo místico|Rubi vermelho
Pérola de besouro|Amuleto de coral|Espelho lunar|Flauta azul|Vara antiga|Vara incrível|Pedra de Leomon|Chave da mansão
Engrenagem|Planta da chuva|Bife|Chave da geladeira|Decodificador AS|Gigamão|Juba nobre|Banana de metal
""".strip().replace("\n", "|").split("|")
assert len(ITENS_PT) == 128 and ITENS_PT[38] == 'Carne'

# Parâmetros da academia da floresta (modalidade regular, sem melhorias,
# itens ou bônus do caça-níquel). Ordem: PV, PM, ataque, defesa, velocidade, cérebro.
# Cada linha traz índice secundário, ganhos primário e secundário e cansaço.
ACADEMIA = [(2, 80, 2, 10), (3, 80, 2, 7), (4, 8, 2, 9),
            (5, 8, 2, 9), (0, 8, 10, 8), (1, 8, 10, 6)]
PERFIS = [(10,10,10), (10,9,11), (9,11,10), (11,10,9), (8,8,8)]


def treino(nivel, perfil):
    base = (0, 9, 9, 10, 11, 12)[nivel]
    multiplicadores = PERFIS[min(perfil, 4)]
    resultado = []
    for i, (outro, a, b, custo) in enumerate(ACADEMIA):
        fator = multiplicadores[(0, 1, 2, 0, 2, 1)[i]] * base // 10
        pontos = [0] * 6
        pontos[i] = max(1, a * fator // 10)
        pontos[outro] = max(1, b * fator // 10)
        resultado.append(dict(ganhos=pontos, cansaco=custo))
    return resultado


def ler(exe, trn):
    # O cabeçalho PS-X EXE tem 2048 bytes e registra o endereço do primeiro bloco.
    inicio = struct.unpack_from('<I', exe, 0x18)[0] - 2048
    if inicio != 0x80090000 or exe[:8] != b'PS-X EXE':
        raise ValueError('Edição americana SLUS_010.32 necessária')

    def tabela(local, formato, i=0):
        bloco = struct.Struct('<'+formato)
        return bloco.unpack_from(exe, local-inicio + bloco.size*i)

    def nome(b):
        return b.split(b'\x00')[0].decode('ascii').strip()

    def texto(local, i):
        ref, = tabela(local, 'I', i)
        if not ref:
            return ''
        assert 0 <= ref-inicio < len(exe)
        return nome(exe[ref-inicio:ref-inicio+128])

    # Os três últimos itens de evolução têm destino definido pela rotina de uso.
    alvos = dict(enumerate(tabela(0x80127C5C, '44B'), 71))
    alvos.update({125:64, 126:63, 127:65})
    itens = []
    for i in range(128):
        n, preco, merito, grupo, cor, descartar, _ = tabela(0x801269DC, '20siHhBBH', i)
        itens.append(dict(id=i, nome=nome(n), pt=ITENS_PT[i], preco=preco, merito=merito, grupo=grupo,
                          cor=cor, descartavel=bool(descartar), evolui=alvos.get(i) or None,
                          descricao=texto(0x801279DC, i)))

    golpes = []
    for i in range(122):
        d, poder, pm, quadros, alcance, tipo, efeito, acerto, chance, *_ = tabela(0x8012623C, 'ih10B', i)
        golpes.append(dict(id=i, nome=texto(0x80126054, i), poder=poder, pm=pm*3,
                           distancia2=d, invulnerabilidade=quadros, alcance=alcance, tipo=tipo,
                           efeito=efeito, acerto=acerto, chance=chance, especial=58<=i<=112,
                           aprendizado=tabela(0x80125FA4, '3B', i) if i<58 else None))

    def cuidados(i, nivel):
        if not (1 <= i <= 65 and nivel):
            return None
        dados = tabela(0x801225BC, '8b3B1xhh6B3h', i)
        energia, limiar, gasto, banheiro, _, tamanho, comida, ciclo, regiao, tipo, peso = dados[8:19]
        dormir, _, acordar, _, ativo, sono = tabela(0x80122CF4, '6B', ciclo)
        return dict(horas=[x for x in dados[:8] if 0<=x<24], energia=energia, limiar=limiar,
                    gasto=gasto, banheiro=banheiro, tamanho=tamanho, alimento=comida or None,
                    dormir=dormir if ciclo < 6 else None, acordar=acordar if ciclo < 6 else None,
                    acordado=ativo, sono=sono, regiao=regiao, perfil=tipo, peso=peso,
                    treino=treino(nivel, tipo), animacao=struct.unpack_from('<2b',trn,0x6850+2*i))

    def requisitos(i):
        if not 1<=i<=62:
            return None
        dados = tabela(0x8012ABEC, '13hBB', i)
        if all(x == -1 for x in dados[:13]):
            return None
        digimon, *resto = dados
        erros, peso, disciplina, felicidade, lutas, tecnicas, flags, _ = resto[6:]
        return dict(parceiro=digimon, atributos=resto[:6], erros=erros, peso=peso,
                    disciplina=disciplina, felicidade=felicidade, lutas=lutas, tecnicas=tecnicas,
                    max_erros=bool(flags & 16), max_lutas=bool(flags & 1))

    especies = []
    for i in range(180):
        n, ossos, raio, altura, tipo, nivel, *dados = tabela(0x8012CEB4, '20sihh23Bx', i)
        base, = tabela(0x8012A84C, 'h', i)
        caminho = tabela(0x8012B66C, '11b', i-1) if 1 <= i <= 62 else ()
        tecnicas = [g for g in dados[5:] if g!=255]
        if not any(tecnicas):
            tecnicas = []  # registro de NPC zerado, não são 16 vezes Fire Tower
        assert all(0 <= g < 121 for g in tecnicas)
        especies.append(dict(id=i, nome=nome(n), modelo=base if 0<base<180 else None,
                             ossos=ossos, raio=raio, altura=altura, tipo=tipo, nivel=nivel,
                             afinidades=[x for x in dados[:3] if x<7] if i else [],
                             item=dados[3], chance=dados[4], golpes=tecnicas,
                             cuidados=cuidados(i,nivel), requisitos=requisitos(i),
                             de=[x for x in caminho[:5] if x>0], para=[x for x in caminho[5:] if x>0],
                             ganhos=tabela(0x8012B2D0, '7h', i)[:6] if 1<=i<=65 else None))

    assert especies[3]['nome']=='Agumon' and especies[3]['para']==[5,9,21,36,47,8]
    assert especies[5]['cuidados']['peso']==30 and especies[3]['cuidados']['alimento']==38
    assert golpes[59]['nome']=='Pepper Breath' and itens[38]['nome']=='Meat'
    return dict(especies=especies, itens=itens, golpes=golpes)


def main():
    with DISC.open('rb') as disco:
        d = Disc(disco)
        dados = ler(d['SLUS_010.32'], d['TRN_REL.BIN'])
    destino = PC / 'recursos' / 'dados' / 'compendio.json'
    destino.parent.mkdir(parents=True, exist_ok=True)
    destino.write_text(json.dumps(dados, ensure_ascii=False, separators=(',', ':'))+'\n', encoding='utf8')
    print({k:len(v) for k,v in dados.items()}, destino)


if __name__ == '__main__':
    main()

