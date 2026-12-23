"""Verifica os contatos de 34 técnicas no disco USA sem executar o jogo.

python -B pc/verificar-impactos.py          confere o recurso
python -B pc/verificar-impactos.py --abertura  confere interrupções no PS1, sem gravar
python -B pc/verificar-impactos.py --gerar  grava só recursos/dados/impactos.json

Os contadores são os do efeito EFE, a partir de 1. Não representam quadros
da animação esquelética nem garantem dano. A batalha ainda verifica estados,
esquiva e acerto depois de receber o contato. Não extrapolar para outras técnicas.

janela e contato são intervalos inclusivos. Para as chamas, janela mede o
contador de emissão e contato mede a idade individual da partícula. O teste
das chamas precede o deslocamento. Em Water Blit e Odor Spray o teste vem depois
do passo. Só o spray emite nos ciclos ímpares. Emissoes é a quantidade por emissão.
Os pares de dispersão indicam rand() % módulo - subtraendo, com 4096 unidades
de ângulo por volta. Magma Bomb usa a pose do ciclo anterior à emissão,
depois envia um único contato ao alvo escolhido, sem medir distância.
Charm Perfume emite o visual a cada ciclo da janela. Em disparo nasce o
efeito único que solicita contato para os alvos ativos na idade indicada.
Em Rnd Spd Toss, preparacao é a janela de leitura da origem, janela é
o lançamento de cinco bolas e contato é a idade de cada bola após mover.
Em Electric Cloud, a posição de q1 continua fixa até a emissão em q21.
O projétil faz uma tentativa direta na sua idade 20, equivalente a q40.
Giga Freeze mede a origem em cada ciclo da janela. O múltiplo de
modulo_visual substitui a partícula por outra decorativa. Nos múltiplos
de modulo_auxiliar tenta criar antes um cristal, até limite_auxiliar.
Os raios XZ
recebem extra_vertical só no eixo Y. Só a seção +9CC mede contato.
Winter Blast cria uma única seção no ciclo 10. Na idade 47 ela percorre
os alvos ativos e ignora individualmente aqueles já marcados. A tentativa
é direta, sem uma caixa ou trajetória física de projétil.
Wind Cutter mede a origem até a raiz encerrar em q15. Lança na q14.
Na primeira idade o filho mira a junta 1 do alvo. Nas idades 2 a 59
ele anda, faz uma consulta de caixa e só então tenta o contato.
Spinning Shot tem duas emissões desiguais. lancamentos guarda para cada
projétil o ciclo de criação, giro inicial, limite de correção angular por
passo e primeira idade já sem contato. emissoes inclui os três projéteis.
Em Ice Needle a raiz deixa de ler a junta em q12. O filho nasce em q13
a partir da origem anterior, anda e verifica o contato na própria idade 1.
Buster Dive usa o segmento físico 59 por onze idades. A leitura extra de
05 durante a poeira de q23..26 não corresponde a um segundo teste de contato.
Prominence Beam atualiza a origem em cada ciclo de q1 a q28. O filho
consulta a caixa antes de cada passo e só retrai após tocar ou exceder
a idade 30. Somente o retorno de 06 decide o contato.
Hurricane fixa o centro nos pés do lançador no ciclo 24, com Y igual a zero.
A seção filha testa distância no plano XZ nas idades 31..35, ou q54..58.
A API 5A soma os quadrados dos raios do efeito e do alvo.
Heat Laser lê a junta no ciclo 21, emite o visual nas idades 1 e 4 e
consulta os alvos na idade 15. Cada alvo sem a marca de contato dispara
um som e uma ação direta. Essa idade também encerra a seção filha.
Static Elect atualiza a origem antes do teste. O primeiro contato
positivo entre q12 e q14 encerra a raiz e libera o efeito secundário.
Poison Powder abre a seção de dano em q11, espalha o pó em q11, q21
e q31 e testa os alvos na idade 50 da seção de dano (q60).
Confused Storm libera a seção de dano em q25 e testa os alvos em q48.
Em Tremar, a janela é a coleta da origem em q23. Em q25 há uma pedra
por alvo mais as seis comuns. O intervalo de contato refere-se à idade
de cada pedra. Ela desaparece antes de testar o terceiro choque no solo.
Em Tear Drop, a preparação cobre a origem do autor em q1 e nos pares
até q14. A gota segue a mira em q5..12. A janela de contato é dada na
idade da gota, com teto calculado para a maior altura do SLUS. Cada queda
se encerra antes se houver contato ou a gota alcançar o chão.
Poop Spd Toss calcula a junta em q1..21. O projétil percorre uma
única trajetória a partir de q21 com testes nas idades 1..19.
Aurora Freeze acompanha a peça 1 do ciclo 1 ao 56. A seção iniciada
no primeiro ciclo testa os adversários em q64 por distância em XZ.
Meltdown fixa no ciclo 7 o centro no piso aos pés do usuário. A idade
41 da seção criada nesse instante é o ciclo 47 do ataque, único teste.
Power Crane libera a peça no ciclo 21. Na idade 1..25 há uma caixa
no centro antes do passo e, apenas se falhar, uma segunda na ponta após
mover. A vida 35 se aplica ao erro. O primeiro contato inicia 14 ciclos
de dissipação independentemente da idade. A seção de rastro é separada.
offset_contato é relativo ao bloco que começa em offset_efe.
"""
import argparse
import csv
import json
from pathlib import Path
import struct
import sys

PC = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
RAIZ = next(p for p in PC.parents if (p / "src/maps/referencias.py").is_file())
sys.path.insert(0, str(RAIZ / "src/maps"))
from referencias import DISC, Disc

DADOS = PC / "recursos/dados" if (PC / "recursos/dados").is_dir() else PC
DESTINO = DADOS / "impactos.json"
SLUS = 0x80090000
TAMANHO = 10 * 2048
BASE = 0x34  # deslocamentos do script começam logo após o cabeçalho EFE
GLOBAL = 0xDAAD
NOMES = {37: "Poison Claw", 2: "Spit Fire", 3: "Red Inferno", 43: "Sonic Jab", 44: "Dynamite Kick", 48: "Dynamite Kick", 38: "Danger Sting", 46: "Megaton Punch", 17: "Ice Statue", 11: "Megalo Spark", 49: "Odor Spray", 20: "Water Blit", 4: "Magma Bomb", 36: "Charm Perfume", 54: "Rnd Spd Toss", 10: "Electric Cloud", 16: "Giga Freeze", 18: "Winter Blast", 13: "Wind Cutter", 9: "Spinning Shot", 19: "Ice Needle", 47: "Buster Dive", 1: "Prominence Beam", 15: "Hurricane", 5: "Heat Laser", 12: "Static Elect", 32: "Poison Powder", 14: "Confused Storm", 40: "Tremar", 23: "Tear Drop", 50: "Poop Spd Toss", 22: "Aurora Freeze", 7: "Meltdown", 24: "Power Crane"}
ATIVOS_PC = tuple(NOMES)


def ler(b, pos, fmt):
    return struct.unpack_from("<" + fmt, b, pos)


def exige(ok, texto):
    if not ok:
        raise ValueError(texto)


def confere(b, pos, *palavras):
    exige(ler(b, pos, f"{len(palavras)}I") == palavras, f"Código inesperado em +0x{pos:X}")


def conferir_motor(exe, btl):
    """Assinaturas do SLUS_010.32 e do BTL_REL.BIN em offsets de arquivo."""
    exige(exe[:8] == b"PS-X EXE" and ler(exe, 24, "I")[0] - 2048 == SLUS,
          "Esta auditoria exige o disco USA SLUS_010.32.")
    # VSync(3) e contador incrementado antes da execução de cada seção ativa.
    confere(btl, 0xB490, 0x0C02472A, 0x24040003)
    confere(btl, 0x120D4, 0x20420001, 0xAC620000)
    confere(btl, 0x120E8, 0x0C01BB1A)
    confere(btl, 0x1AD00, 0xAC400000)
    confere(btl, 0x1C230, 0xAC600000)
    # API 25. As dimensões inteiras usadas pelo EFE 279 vêm da ficha.
    confere(btl,0x18408,0x3C028013,0x2442CECC,0x00602821,0x00431021,
            0x84430000,0x3C028013,0x2442CECE,0x00451021,0x84420000,
            0x00602821,0xAC830000,0xAC820004)
    # Static Elect. API 1B aloca uma faísca e sorteia uma junta pelo BIOS A0h:2Fh.
    confere(btl, 0x194C0, 0x8C440010, 0x0802B7AD, 0)
    confere(exe, 0x800ADF38-SLUS, 0x0C02449F, 0, 0x8E440000)
    confere(exe, 0x8009127C-SLUS, 0x240A00A0, 0x01400008, 0x2409002F)
    # Tabela de chamadas da VM, incluindo seleção da origem, cópia da
    # transformação, rotação do vetor e os testes de contato.
    funcoes = dict(ler(btl, p, "II") for p in range(0x2081C, 0x20B24, 8))
    for codigo, endereco in [(0, 0x8006D8FC), (2, 0x8006D7B0), (5, 0x8006D55C),
                             (6, 0x8006D20C), (7, 0x800AE5C8), (8, 0x8006D338),
                             (9, 0x8006D228), (11, 0x8006D08C), (17, 0x8006C9F8), (21, 0x8006C654),
                             (16, 0x8006CB08), (28, 0x8006BEC0), (37, 0x8006AEA8), (88, 0x80066CE0),
                             (26, 0x8006BFAC), (90, 0x80066748), (0x12, 0x800AE6CC), (0x1B, 0x8006BF84),
                             (25, 0x8006C078), (33, 0x8006B53C), (95, 0x80066414),
                             (12, 0x8006CF84), (14, 0x8006CD38), (0x31, 0x8006A8B4),
                             (0x59, 0x800669BC), (0x5B, 0x800665A4), (0x60, 0x800663C8),
                             (0x45, 0x80069184), (0x1A, 0x8006BFAC), (0x38, 0x8006A410),
                             (0x32, 0x8006A84C), (0x2B, 0x8006ABE0), (0x29, 0x8006AC74),
                             (0x39, 0x8006A368), (0x2C, 0x8006AA8C), (0x30, 0x8006A920),
                             (0x0D, 0x8006CD8C), (0x20, 0x8006B5A0)]:
        exige(funcoes[codigo] == endereco, f"Chamada EFE {codigo:02X} inesperada.")
    confere(exe, 0xD9A60 - 0x90000, 0x2442A84C)  # espécie base
    confere(btl, 0x192DC, 0x0C0366A2)  # matriz mundial da peça
    confere(btl, 0x1B93C, 0x00651807)  # deslocamento aritmético à direita
    # 06 encaminha -1 para 5B. 5B usa o centro da partícula e três semieixos.
    confere(btl, 0x1A740, 0x08019969)
    confere(btl, 0x13B98, 0x0C02B452)
    confere(btl, 0x13C34, 0x0C028EE9)
    # Power Crane. A mira 0E devolve XYZ. O cálculo de 0D desloca o centro.
    for pos,palavra in [(0x1A290,0xAC620000),(0x1A29C,0xAC620004),
                        (0x1A2A8,0xAC620008),(0x1A3D8,0x000210C0),
                        (0x1A460,0xAE020000),(0x1A474,0xAE020004),(0x1A488,0xAE020008)]:
        confere(btl,pos,palavra)
    # Spinning Shot. 0D limita o giro e dá o passo a partir da direção
    # corrigida. 20 usa a junta indicada e o deslocamento visual de 25.
    for off, op in ((0x1A350,0x0C026F49), (0x1A370,0x0C028DFF), (0x1A3D0,0x00121022),
                    (0x1A404,0x00511020), (0x1A438,0x0C026F49), (0x1A458,0x000318C3),
                    (0x18B0C,0x24440034), (0x18B84,0x0C028DC1), (0x18BA0,0x0C028DC1),
                    (0x18BBC,0x00042303), (0x18BDC,0x00031B03)):
        confere(btl, off, op)
    # Wind Cutter. 45 obtém a junta do lançador. 2B calcula os ângulos,
    # 39 gira o passo e 2C chama a detecção antes do teste 06.
    confere(btl, 0x166C8, 0x0C0366A2)
    confere(btl, 0x1813C, 0x0C039080)
    confere(btl, 0x178E4, 0x0C026EA5)
    confere(btl, 0x18074, 0x8C450010, 0x0C02B452, 0x27A4002C, 0x2401FFFF)
    confere(btl, 0x1808C, 0x24010001, 0x12210014)
    confere(btl, 0x180E4, 0x24020001, 0xAE020000)
    confere(btl, 0x181D8, 0x0C039307)
    # Winter Blast. A API 60 consulta o byte +0x53 do alvo corrente.
    # Devolve 1 quando ele é zero e 0 se o alvo está marcado.
    confere(btl, 0x138FC, 0x8F8291BC, 0, 0x8C420014, 0, 0x80420053, 0, 0x14400004, 0,
            0x24020001, 0x10000002, 0xAC620000, 0xAC600000)
    # Magma Bomb. A API 0E lê a matriz global do alvo. A API 09
    # só enfileira uma vez, a menos que o byte +0x53 já esteja ativo.
    confere(btl, 0x1A274, 0x8C420014, 0, 0x8C420004, 0, 0x24440034, 0x8C820014)
    confere(btl, 0x1A754, 0x8CE30014, 0, 0x80630053, 0, 0x14600038)
    confere(btl, 0x1A7E0, 0x8C420014, 0x24050001, 0xA0450053)
    confere(btl, 0x1A840, 0x0C028EE9, 0x24050001)
    # Charm Perfume. O cursor começa em 1 e termina antes de 10.
    # API 11 ignora ausentes, autor, inativos e atores com PV <= 0.
    confere(btl, 0x1AEB8, 0x24020001, 0xAF8291B4)
    confere(btl, 0x19F2C, 0x2861000A)
    confere(btl, 0x19F60, 0x10600011, 0x00603021, 0x8CA30010, 0, 0x10C3000D)
    confere(btl, 0x19F78, 0x80C30034, 0, 0x10600009, 0, 0x80C30035, 0, 0x10600005, 0,
            0x84C3004C, 0, 0x1C60000A)
    confere(btl, 0x1A008, 0xAC640014)
    confere(btl, 0x1A014, 0x20830001, 0xAF8391B4, 0xAC440000)
    # API 08 calcula a posição da junta do alvo e o avanço na direção dele.
    confere(btl, 0x1A8A4, 0x8C440014, 0x00031100, 0x00431820, 0x8C820004, 0x000318C0,
            0x00431021, 0x24440034)
    confere(btl, 0x1A914, 0x84430072)
    confere(btl, 0x1A930, 0x000210C3, 0x0C028DC1, 0x00022022)
    # Electric Cloud. A API 05 só projeta a junta se não houver um pai.
    # A outra ramificação copia seis palavras a partir de +4 no registro
    # do pai, inclusive XYZ e rumo. O filho nasce sem reamostrar o ator.
    confere(btl, 0x1AA7C, 0x8F8291CC, 0x27BDFFE8, 0x8F8391C8, 0xAFBF0010,
            0x14600005, 0x20420004, 0x0C01AF66, 0, 0x10000024, 0x8FBF0010,
            0x20650004, 0x8CA40000, 0x24A30004, 0x00602821, 0x00401821, 0xAC640000)
    for p in (0x1AABC,0x1AAD4,0x1AAEC):
        confere(btl, p, 0x24620004, 0x8CA40000, 0x24A30004, 0x00602821,
                0x00401821, 0xAC640000)
    confere(btl, 0x1AB04, 0x24620004, 0x8CA40000, 0x24A30004, 0x00602821,
            0x00401821, 0x24620004, 0xAC640000, 0x8CA30000, 0, 0xAC430000)
    # Rnd Spd Toss. API 19 cria vetor radial em passos de 1/512 de
    # volta. API 21 calcula o rumo relativo à origem usando deltas XZ.
    confere(btl, 0x195E4, 0x24020080, 0x00432022, 0x0C028DC1, 0x00809021, 0x02220018,
            0x00001012, 0x00021303, 0xAE020008, 0x0C028DFD, 0x02402021, 0x02220018,
            0x00001012, 0x00021303, 0xAE020000)
    confere(btl, 0x18A84, 0x8C630008, 0x00822022, 0x8CA20008, 0x0C028DFF, 0x00622822,
            0x2042FC00, 0x8F8391CC, 0x00021022, 0x30420FFF, 0x20630014, 0xAC620000)
    # API 0B, antes de 06, só retira os dois argumentos da pilha.
    confere(btl, 0x1A5AC, 0x8F82919C, 0, 0x2442FFFC, 0xAF82919C, 0x8F82919C, 0,
            0x2442FFFC, 0x03E00008, 0xAF82919C)
    # SLUS 800AD148, caixa do alvo em (x, y-altura/2, z) e meias dimensões.
    for pos, palavra in [(0xAD1E0, 0x00052843), (0xAD230, 0x00052843),
                         (0xAD260, 0x00031843), (0xAD290, 0x00021043),
                         (0xAD298, 0x0C02B4BA), (0xAD314, 0x0106082A),
                         (0xAD330, 0x00C7082A), (0xAD36C, 0x0106082A),
                         (0xAD388, 0x00C7082A), (0xAD3C0, 0x00A2082A),
                         (0xAD3DC, 0x0043082A)]:
        confere(exe, pos - 0x90000, palavra)
    # 59 testa o segmento horizontal contra o quadrado de raio inteiro do alvo
    # em 800DA740. Só usa volume[1] para o limite y >= -altura - volume[1].
    # 1A: +618 passa deslocamento zero e largura quatro para consultar o pai.
    confere(btl, 0x19520, 0x24010004, 0x10C10011)
    confere(btl, 0x1956C, 0x8C820000, 0x10000007, 0xACA20000)
    # 5A: varre os índices 1..9, sem filtro de equipe nem de altura.
    confere(btl, 0x13CA8, 0x02520018, 0xAE600000, 0x24020001, 0x00009012)
    confere(btl, 0x13CEC, 0x1224006B, 0x02201821, 0x12200069, 0, 0x82240053, 0,
            0x14800065, 0, 0x82240034, 0, 0x10800061)
    # Aceita dx² + dz² <= raio_da_técnica² + raio_do_alvo².
    confere(btl, 0x13D44, 0x84860000, 0x8D050078, 0x8F8491CC, 0x00C60018)
    confere(btl, 0x13D64, 0x00853822, 0x2124000C, 0x8C850000, 0x00D23020,
            0x8D040080, 0, 0x00A42022, 0x00840018, 0x00002812, 0, 0,
            0x00E70018, 0x00002012, 0x00A42020, 0x00C4082A, 0x1420003E)
    confere(btl, 0x13DE8, 0x24020001, 0xA0620053)
    confere(btl, 0x13E88, 0x24050001, 0x0C028EE9, 0x27A60030, 0x24020001, 0xAE620000)
    confere(btl, 0x13EB4, 0x2841000A)
    confere(btl, 0x1407C, 0x0C0369D0)
    confere(btl, 0x140C4, 0x8E220004, 0x00031822, 0x00621022, 0x0082082A, 0x1420003B)
    confere(btl, 0x141B0, 0x0C028EE9)
    # Classes 2/3 ajustam distância pela soma dos raios ao quadrado mais
    # MOVE_DATA.distance e tolerância de 3/10. Não é a caixa de impacto.
    confere(btl, 0x78C4, 0x28410051)
    confere(btl, 0x79AC, 0x00A31821)
    confere(btl, 0x79F8, 0x00A41823)
    confere(btl, 0x7630, 0x00630018)  # classe 1 usa só a soma ao quadrado


def origens(exe, efeito, raiz):
    # API 00 usa a primeira correspondência após resolver o modelo base.
    # Índices de peça começam em 0. O vetor é LOCAL à peça, não ao chão.
    op, desloc, escopo, chamada = ler(efeito, raiz + 12, "4H")
    exige((op, escopo, chamada) == (0xCD0C, GLOBAL, 0x000E), "Origem não reconhecida.")
    linhas = {}
    for p in range(BASE + desloc, raiz - 9, 10):
        especie, *ancora = ler(efeito, p, "5h")
        if especie < 0:
            break
        linhas.setdefault(especie, ancora)
    else:
        raise ValueError("Tabela de origens sem terminador.")
    resultado = []
    for especie in range(177):  # guarda da função SLUS 800D9A3C
        modelo, = ler(exe, 0x8012A84C - SLUS + 2 * especie, "h")
        chave = especie if modelo < 0 else modelo
        if chave in linhas:
            resultado.append([especie, *linhas[chave]])
    return resultado


def valor(b, p):
    op, v = ler(b, p, "Hh")
    exige(op == 0xCD00, f"Esperado valor em +0x{p:X}.")
    return v


def vetor(b, p, reg, escopo=0, operacao=0x0404):
    valores = []
    for i in range(3):
        pos = p + 12 * i
        exige(ler(b, pos+6, "3H") == (operacao, reg + 4*i, escopo), f"Vetor em +0x{pos:X}.")
        valores.append(valor(b, pos))
    return valores


def eventos(b, p, idade, atingiu=False, *, alvos=1, marcados=0, estado=0, caixa=False, resto=10, limite=0):
    """Segue somente o fluxo de controle de uma atualização de seção.

    Os desvios destes scripts dependem apenas da idade, do próximo alvo e do
    retorno de contato. Subchamadas são registradas, sem desenhar as partículas.
    """
    aurora = p == 0x10B2 and ler(b,48,"I") == (278,)
    lagrima = p in (0x8AC,0xC48) and ler(b,48,"I") == (279,)
    tremar = p == 0xEA6 and ler(b,48,"I") == (296,)
    tempestade = p == 0xD9A and ler(b,48,"I") == (270,)
    veneno = p == 0x9EA and ler(b,48,"I") == (288,)
    estatica = p == 0x712 and ler(b,48,"I") == (268,)
    laser = p == 0x3EA and ler(b,48,"I") == (261,)
    furacao = p in (0x4DA,0x606) and ler(b,48,"I") == (271,)
    giro = p == 0x114A and ler(b,48,"I") == (265,)
    mergulho = p == 0xB8E and ler(b, 48, "I") == (303,)
    megaton = p == 0xBF6 and ler(b, 48, "I") == (302,)
    perfume = p == 0x90E and ler(b, 48, "I") == (292,)
    vento = ler(b, 48, "I") == (269,)
    inverno = p == 0x3BA and ler(b, 48, "I") == (274,)
    giga = p == 0x8F4 and ler(b, 48, "I") == (272,)
    spray = p == 0x5E4 and ler(b, 48, "I") == (305,)
    toss = p in (0x658, 0xF6A) and ler(b, 48, "I") == (310,)
    globos = 0
    chamadas = []
    fim = False
    v = None
    for _ in range(420 if lagrima else 384 if tremar else 256 if toss or inverno or laser or veneno or tempestade else 120):
        op, a, seg, destino = ler(b, p, "4H")
        cmd = op & 255
        if cmd == 15:
            return chamadas, fim
        if giro and p == 0x114A:
            exige((op,a,seg)==(0x201,42,0) and limite in (21,24), "Duração do arco de Spinning Shot.")
            v = limite
            p += 6
            continue
        if cmd == 0:
            v = valor(b, p)
        elif cmd == 7:
            exige(v is not None and ((a, seg) in [(0, 0), (0, GLOBAL), (12, GLOBAL)]
                  or (furacao and (p in (0x522,0x570,0x632,0x686,0x720) and (a,seg)==(72,GLOBAL)
                                  or (p,a,seg)==(0x786,28,0)))
                  or (vento and ((a,seg) == (48,GLOBAL) or (a,seg) in [(40,0),(56,0)]))
                  or (aurora and (p,a,seg) in ((0x10CC,56,GLOBAL),(0x10EC,96,GLOBAL),
                                              (0x1142,56,GLOBAL),(0x1176,56,GLOBAL)))
                  or (lagrima and (a,seg) in ((24,GLOBAL),(32,GLOBAL),(28,0),(32,0)))
                  or (tremar and (p,a,seg)==(0xF90,8,GLOBAL))
                  or (tempestade and p in (0xE0A,0xE44) and (a,seg)==(56,GLOBAL))
                  or (estatica and (p,a,seg)==(0x798,20,GLOBAL))
                  or (mergulho and p in (0xC96,0xCBC) and (a,seg)==(116,GLOBAL))
                  or (megaton and (p, a, seg) == (0xC6E, 116, GLOBAL))
                  or (perfume and (p, a, seg) == (0x96C, 48, GLOBAL))
                  or (toss and (p,a,seg)==(0x89E,40,GLOBAL))),
                  f"Desvio desconhecido em +0x{p:X}.")
            # +0632 copia a idade da raiz para o global 0, depois calcula
            # o resto da divisão por dois. Não é o retorno de uma colisão.
            if aurora and p == 0x10CC:
                x = estado  # API 1A. Idade da raiz, inclusive -1.
            elif aurora and p == 0x10EC:
                x = limite  # Global +60. Flag de fim natural da raiz.
            elif aurora and p == 0x1142:
                x = idade % 5
            elif lagrima and p == 0x8F2:
                x = idade % 2
            elif lagrima and p in (0xC4E,0xC5E,0xDEE):
                x = estado + int(p == 0xDEE)
            elif lagrima and p == 0xC8A:
                x = -1 if atingiu else idade+4
            elif lagrima and p == 0xD14:
                x = (idade-8)*8
            elif lagrima and p == 0xD5E:
                x = int(caixa)
            elif lagrima and p == 0xD8E:
                x = resto  # Y atual, negativo acima do solo
            elif lagrima and p == 0xDD0:
                globos += 1
                x = 30 - globos
            elif giga and p in (0x950, 0x9A2):
                # Restos do contador da raiz, antes de criar os filhos.
                x = idade % (4 if p == 0x950 else 3)
            elif furacao and p in (0x522,0x570,0x686):
                x = idade % {0x522:3,0x570:4,0x686:15}[p]
            elif furacao and p == 0x632:
                # API 1A lê o contador da seção pai. -1 encerra o filho.
                x = -1 if estado == -1 else idade+23
            elif furacao and p == 0x786:
                # O raio de desenho cai a zero na idade final de API 28.
                x = int(idade < ler(b,0x742,"i")[0])
            elif spray and p == 0x650:
                x = idade % 2
            elif toss and p in (0x694, 0xF98):
                x = idade % (6 if p == 0x694 else 5)
            elif (tremar and p==0xEC6) or (toss and p==0x764):
                x = 1 if alvos else -1
                alvos = max(0, alvos - 1)
            elif (tremar and p==0xF90) or (toss and p==0x89E):
                x = globos
            elif vento and p == 0x394:
                x = idade % 1
            elif vento and p in (0x6CC,0x6DC,0x6EC):
                x = estado
            elif vento and p == 0x786:
                x = 1 if alvos else -1
            elif vento and p == 0x882:
                x = int(caixa)
            elif vento and p == 0x970:
                x = resto-1
            elif inverno and p == 0x3E8:
                x = idade % 10
            elif tempestade and p == 0xE0A:
                x = idade % 36
            elif (tempestade and p == 0xE44) or (inverno and p == 0x4AA) or (laser and p == 0x522) or (veneno and p == 0xA0A):
                x = 1 if alvos else -1
                alvos = max(0, alvos - 1)
            elif (inverno and p == 0x4C2) or (laser and p == 0x53A) or (veneno and p == 0xA22):
                # Um bit por candidato retornado pela API 11, na ordem da visita.
                x = 0 if marcados & 1 else 1
                marcados >>= 1
            elif perfume and p == 0x96C:
                # Global 48 recebe o índice de cada alvo e -1 no final.
                x = 1 if alvos else -1
                alvos = max(0, alvos - 1)
            else:
                x = idade if seg == 0 else int(atingiu)
            segue = (x != v, x == v, x >= v, x > v, x <= v, x < v)[op >> 12]
            p = p + 10 if segue else BASE + destino
            continue
        elif cmd == 4 and a == 0 and seg == 0:
            exige(op == 0x0404 and v == -1, "Encerramento de efeito desconhecido.")
            idade = -1
            fim = True
        elif cmd == 9 and furacao and (p, op, a, seg) == (0x6B8, 0xCD09, 0x700, GLOBAL):
            p = BASE + a
            continue
        elif cmd == 9 and lagrima and (p,op,a,seg) in (
                (0x99C,0xCD09,0x974,GLOBAL), (0xC68,0xCD09,0xDA8,GLOBAL),
                (0xD76,0xCD09,0xD64,GLOBAL)):
            p = BASE + a
            continue
        elif cmd == 9 and tremar and (p, op, a, seg) == (0xEDE, 0xCD09, 0xE84, GLOBAL):
            p = BASE + a
            continue
        elif cmd == 9 and tempestade and (p, op, a, seg) == (0xE96, 0xCD09, 0xE02, GLOBAL):
            p = BASE + a
            continue
        elif cmd == 9 and veneno and (p, op, a, seg) == (0xA44, 0xCD09, 0x9C8, GLOBAL):
            p = BASE + a
            continue
        elif cmd == 9 and laser and (p, op, a, seg) == (0x55C, 0xCD09, 0x4E0, GLOBAL):
            p = BASE + a
            continue
        elif cmd == 9 and toss and (p, op, a, seg) == (0x794, 0xCD09, 0x722, GLOBAL):
            p = BASE + a
            continue
        elif cmd == 9 and vento and (p, op, a, seg) in (
                (0x6B4, 0xCD09, 0x6D0, GLOBAL), (0x8BE, 0xCD09, 0x8C2, GLOBAL)):
            p = BASE + a
            continue
        elif cmd == 9 and inverno and (p, op, a, seg) in (
                (0x4E4, 0xCD09, 0x468, GLOBAL), (0x51C, 0xCD09, 0x3E6, GLOBAL)):
            p = BASE + a
            continue
        elif cmd == 9 and perfume and (p, op, a, seg) == (0x986, 0xCD09, 0x92A, GLOBAL):
            p = BASE + a
            continue
        elif cmd == 13:
            if (tremar and p==0xF78) or (toss and BASE + a == 0xEB6):
                globos += 1
            chamadas.append((p, BASE + a))
        elif cmd == 14:
            chamadas.append((p, op >> 8))
        elif cmd not in (1, 2, 3, 4, 10, 11, 12):
            raise ValueError(f"Operação não reconhecida em +0x{p:X}.")
        if cmd in (1, 2, 3):
            v = None
        p += 2 if cmd in (2, 14) else 10 if cmd == 3 else 6
    raise ValueError("Seção EFE sem retorno.")


def fase(b, inicio, alvo):
    unidades = []
    for idade in range(1, 100):
        chamadas, fim = eventos(b, inicio, idade)
        unidades.extend((idade, p) for p, cod in chamadas if cod == alvo)
        if fim:
            break
    else:
        raise ValueError("Temporizador EFE não terminou.")
    ini, fim = unidades[0][0], unidades[-1][0]
    qtd = sum(t == ini for t, _ in unidades)
    exige([t for t, _ in unidades] == [t for t in range(ini, fim+1) for _ in range(qtd)],
          "Intervalo descontínuo de emissões ou contatos.")
    return [ini, fim], qtd, unidades[0][1]


def rotina(b, secao, inicio):
    exige(ler(b, secao, "H")[0] & 255 == 0x11, "Seção EFE inválida.")
    cmd, pos, seg, op, _, _, api = ler(b, inicio, "7H")
    exige((cmd, seg, op, api) == (0xCD0C, GLOBAL, 0xCD0C, 0x020E),
          f"Rotina não identificada em +0x{inicio:X}.")
    return BASE + pos

def megalo(b, cab, raiz, ini):
    # A seção paralela nasce com a raiz. Ela guarda a pose do ciclo 16
    # e no ciclo seguinte testa a primeira caixa, ainda sem dar o passo.
    exige((raiz,ini) == (0xC2C,0xC58) and ler(b,0xC50,"3H") == (0xCD0D,0xC4A,GLOBAL)
          and rotina(b,0xC7E,0xC8A)==0xCB4, "Seções de Megalo Spark.")
    for t in range(1,18):
        chamadas = [(0xC58,5),(0xC5A,0x58)]
        if t==17:
            chamadas.append((0xC6C,0x5F))
        exige(eventos(b,ini,t)==(chamadas,t==17), "Fim da preparação de Megalo Spark.")
    exige(ler(b,0xCB4,"8H")== (0xCD00,0,0,0x1207,54,0,0xE78,GLOBAL)
          and ler(b,0xCD0,"8H")== (0xCD00,40,0,0x5407,0,0,0xCAC,GLOBAL)
          and BASE+0xCAC==0xCE0, "Desvio de idade do raio.")
    exige(ler(b,0xCE0,"8H")== (0xCD00,17,0,0x2407,0,0,0xD72,GLOBAL)
          and ler(b,0xDAC,"H")== (0x50E,)
          and ler(b,0xD08,"8H")== (0xCD00,50,0,0x5407,0,0,0xE40,GLOBAL)
          and valor(b,0xE74)==-1, "Emissão e duração de Megalo Spark.")
    exige(ler(b,0xD18,"14H")== (0x40C,4,0,0x40C,72,GLOBAL,0xB0E,0x40C,72,GLOBAL,0x40C,32,GLOBAL,0x60E)
          and ler(b,0xD34,"8H")== (0xCD00,0,0,0x1407,32,GLOBAL,0xE4E,GLOBAL),
          "Caixa de Megalo Spark.")
    for eixo in range(3):
        exige(ler(b,0xD4A+12*eixo,"6H")== (0x401,40+4*eixo,0,0x1404,4+4*eixo,0),
              "Passo após o teste do projétil elétrico.")
    exige(valor(b,0xE9A)==1 and ler(b,0xEA0,"3H")== (0x204,54,0),
          "Desativação da caixa do raio após contato.")
    inicio, fim = valor(b,0xCE0), valor(b,0xD08)
    # Janela é a pose de lançamento. Contato conta do primeiro teste.
    return [inicio-1]*2, 1, 0xD32, [1,fim-inicio], vetor(b,0x1866,72,GLOBAL)


def estatua(b, cab, raiz, ini):
    # A rotina raiz continua viva depois da emissão. O contador local 40
    # do projétil muda de ramo no primeiro contato e não emite outro tiro.
    exige((raiz, ini) == (0x6D4, 0x700), "Raiz de Ice Statue.")
    disparo = 0x730
    for idade in range(1, 33):
        fluxo = [(0x710, 0x58)] if idade <= 16 else []
        if idade == 16:
            fluxo.extend([(0x722, 0x5F), (0x724, 5), (0x726, disparo)])
        exige(eventos(b, ini, idade) == (fluxo, False), "Emissão de Ice Statue.")
    exige(ler(b, disparo+12, "H") == (0x050E,) and rotina(b, disparo, disparo+14) == 0x7C4,
          "Criação da estátua.")
    for pos, reg in [(0x74C,8), (0x7B6,40), (0x896,0)]:
        exige(valor(b, pos) == 0 and ler(b, pos+6, "3H") == (0x404,reg,0), "Inicialização do gelo.")
    # Enquanto o registrador 40 estiver zerado, o laço pode avançar dez vezes.
    exige(ler(b, 0x7C4, "17H") == (0xCD00,0,0,0x407,40,0,0x7B2,GLOBAL,
          0xCD00,10,0,0x4407,0,0,0x84E,GLOBAL,0xCD0F), "Fim da vida do projétil.")
    exige(ler(b, 0x81A, "8H") == (0xCD00,10,0,0x4407,0,0,0x85A,GLOBAL), "Passos de Ice Statue.")
    for eixo in range(3):
        exige(ler(b, 0x82A+12*eixo, "6H") == (0x401,28+4*eixo,0,0x1404,4+4*eixo,0),
              "Soma antes do teste de caixa.")
    exige(ler(b, 0x84E, "14H") == (0x40C,4,0,0x40C,48,GLOBAL,0xB0E,0x40C,48,GLOBAL,0x40C,40,0,0x60E),
          "Caixa de Ice Statue.")
    exige(ler(b, 0x86A, "12H") == (0xCD00,0,0,0x1407,40,0,0x85C,GLOBAL,0xCD0D,0x872,GLOBAL,0xCD0F)
          and ler(b, 0x890, "3H") == (0xCD0D,0x958,GLOBAL), "Ramo de impacto do gelo.")
    return [16,16], 1, 0x868, [1,valor(b,0x7D4)], vetor(b,cab[2]+12,48,GLOBAL)


def agua(b, raiz, ini):
    # A raiz atualiza a junta até a emissão única em q20. A seção filha
    # recebe a transformação e já faz o primeiro avanço no mesmo ciclo.
    exige((raiz, ini) == (0x30C, 0x36E), "Raiz de Water Blit.")
    secao = 0x39C
    janela, qtd, emissao = fase(b, ini, secao)
    exige((janela, qtd, emissao) == ([20,20],1,0x386), "Emissão de Water Blit.")
    for idade in range(1, 21):
        fluxo = [(0x36E,5),(0x380,0x58)] if idade < 20 else [(0x36E,5),(0x384,0x5F),(0x386,secao)]
        exige(eventos(b,ini,idade) == (fluxo,idade == 20), f"Preparação da água em {idade}.")
    movimento = rotina(b, secao, secao+14)
    exige(movimento == 0x410 and ler(b,secao+12,"H") == (0x50E,)
          and ler(b,0x3DC,"7H") == (0x40C,16,0,0x40C,28,0,0x70E),
          "Origem e rotação de Water Blit.")
    contato, testes, local = fase(b, movimento, 6)
    exige((contato, testes, local) == ([1,29],1,0x450), "Idades de contato da água.")
    for eixo in range(3):
        exige(ler(b,0x420+12*eixo,"6H") == (0x401,28+4*eixo,0,0x1404,4+4*eixo,0),
              "Soma da velocidade antes de testar a caixa de Water Blit.")
    # O 0xCD0C referencia três inteiros literais no bloco de dados globais.
    # Em outros projéteis o tamanho é inicializado por instruções da VM.
    args = ler(b,local-12,"7H")
    exige(args == (0xCD0C,20,GLOBAL,0x40C,0,GLOBAL,0x60E), "Caixa de Water Blit.")
    volume = list(ler(b,BASE+args[1],"3i"))
    exige(ler(b,0x464,"4H") == (0xCD0A,37,0,0x1C0E)
          and rotina(b,0x51E,0x52C) == 0x592, "Efeito de contato da água.")
    for idade in range(1, 30):
        exige(eventos(b,movimento,idade) == ([(local,6)],False)
              and eventos(b,movimento,idade,True) == ([(local,6),(0x46A,0x1C),(0x46C,0x51E)],True),
              f"Parada no primeiro contato da água em {idade}.")
    exige(eventos(b,movimento,30) == ([],True), "Tentativa extra da água na idade 30.")
    for idade in range(1,11):
        exige(eventos(b,0x592,idade) == ([],idade == 10), "Respingo com contato adicional.")
    return janela, qtd, local, contato, volume


def odor(b, raiz, ini):
    # A tarefa raiz atualiza a origem a cada ciclo e emite de dois em dois.
    # O contador de cada nuvem começa em 1 no mesmo ciclo do nascimento.
    exige((raiz, ini) == (0x580, 0x5E4) and ler(b, 0x62A, "4H") == (0xCD0A,49,0,0x1C0E),
          "Preparação de Odor Spray.")
    exige(ler(b,0x632,"23H") == (0x401,0,0,0x404,0,GLOBAL,0xCD00,2,0,0x5404,0,GLOBAL,
          0xCD00,0,0,0x407,0,GLOBAL,0x62C,GLOBAL,0xCD0D,0x63E,GLOBAL),
          "Paridade e disparo das nuvens.")
    janela = [valor(b,0x5FA), valor(b,0x60A)]
    periodo = valor(b,0x63E)
    exige(janela == [15,35] and periodo == 2, "Janela de Odor Spray.")
    for idade in range(1,37):
        chamadas = [(0x5F4,0x5F)] if idade == 15 else []
        chamadas.extend([(0x5F6,0x58),(0x5F8,5)])
        if idade == 15:
            chamadas.append((0x630,0x1C))
        if idade in range(15,36,2):
            chamadas.append((0x65A,0x672))
        exige(eventos(b,ini,idade) == (chamadas,idade == 36), f"Emissão do spray em {idade}.")
    exige(ler(b,0x67E,"H") == (0x50E,) and rotina(b,0x672,0x680) == 0x6F0,
          "Origem da nuvem de Odor Spray.")
    sorteios = []
    for eixo in range(3):
        reg, pos = 28 + 4*eixo, 0x68E + 32*eixo
        exige(ler(b,pos,"4H") == (0xCD02,0x404,reg,0)
              and ler(b,pos+14,"3H") == (0x5404,reg,0)
              and ler(b,pos+26,"3H") == (0x2404,reg,0), "Dispersão do spray.")
        sorteios.append([valor(b,pos+8),valor(b,pos+20)])
        exige(ler(b,0x700+12*eixo,"6H") == (0x401,reg,0,0x404,reg+12,0)
              and ler(b,0x756+12*eixo,"6H") == (0x401,reg+12,0,0x1404,4+4*eixo,0)
              and ler(b,0x7AE+12*eixo,"6H") == (0x401,0,GLOBAL,0x404,8+4*eixo,GLOBAL),
              "Passo e tamanho da nuvem.")
    exige(sorteios == [[60,30],[40,-60],[40,160]], "Limites aleatórios do spray.")
    exige(ler(b,0x724,"7H") == (0x40C,16,0,0x40C,40,0,0x70E)
          and vetor(b,0x732,40,0,0x7404) == [2,2,2], "Rotação do spray.")
    exige(ler(b,0x77A,"12H") == (0xCD00,8,0,0x2404,32,0,0xCD00,6,0,0x1404,36,0),
          "Aceleração da nuvem.")
    exige(ler(b,0x792,"14H") == (0x4203,0x14,GLOBAL,0,0,0x404,0,GLOBAL,0xCD00,1,0,0x7404,0,GLOBAL),
          "Semieixo da caixa do spray.")
    tamanhos = ler(b,BASE + 0x14,"24h")
    exige(tamanhos == (50,63,76,89,102,115,128,138,148,158,168,180,192,204,209,214,219,224,
          229,234,239,239,239,239), "Curva de expansão das nuvens.")
    exige(ler(b,0x6F0,"8H") == (0xCD00,23,0,0x5407,0,0,0x7C4,GLOBAL)
          and ler(b,0x7D2,"18H") == (0xCD00,20,0,0x5407,0,0,0x7C2,GLOBAL,0x40C,8,GLOBAL,
          0x40C,0,GLOBAL,0xCD0A,1,0,0x5B0E), "Vida e contato das nuvens.")
    for idade in range(1,24):
        chamadas = [(0x730,7)] if idade < 23 else []
        if idade < 20:
            chamadas.append((0x7F4,0x5B))
        for tocou in (False,True):
            exige(eventos(b,0x6F0,idade,tocou) == (chamadas,idade == 23),
                  f"Vida da nuvem em {idade}.")
    fim = valor(b,0x7D2)-1
    raios = [x >> 1 for x in tamanhos[1:fim+1]]
    extra = dict(emissoes=1, intervalo=periodo, dispersao=sorteios, deslocamento_bits=valor(b,0x732),
                 aceleracao=[0,-valor(b,0x77A),valor(b,0x786)], raios=raios, vida=valor(b,0x6F0)-1)
    return janela, 0x7F4, [1,fim], [raios[0]]*3, extra


def magma(b, raiz, ini):
    # EFEDAT #4. A raiz chama 05 no desenho até q26. No q27 já
    # termina durante a atualização, logo a âncora é a do ciclo anterior.
    exige((raiz,ini) == (0x77C,0x7A8) and BASE+ler(b,0x798,"H")[0] == 0x820
          and ler(b,0x820,"H") == (0x50E,), "Raiz e âncora de Magma Bomb.")
    janela, qtd, local = fase(b, ini, 0x866)
    exige((janela,qtd,local) == ([27,27],1,0x7BA), "Emissão de Magma Bomb.")
    for q in range(1,27):
        fluxo = ([(0x81A,16)] if q == 10 else []) + [(0x81C,0x58)]
        exige(eventos(b,ini,q) == (fluxo,False), f"Preparação de Magma Bomb em {q}.")
    exige(eventos(b,ini,27) == ([(0x7B8,0x5F),(local,0x866)],True),
          "Encerramento da raiz de Magma Bomb.")
    voo = rotina(b,0x866,0x874)
    exige(voo == 0x8B4 and ler(b,0x872,"H") == (0x50E,), "Origem do voo de Magma Bomb.")
    # Movimento vertical por ciclo. Velocidade inicial trunc(Y/-19)-95,
    # incremento de 10 sobre o contador local menos um.
    exige(ler(b,0x882,"24H") == (0x401,8,0,0x404,28,0,0xCD00,0xFFED,0xFFFF,0x4404,28,0,
          0xCD00,95,0,0x2404,28,0,0x401,8,0,0x404,32,0)
          and ler(b,0x930,"24H") == (0xCD00,10,0,0x3404,132,GLOBAL,0x401,28,0,0x1404,32,0,
          0x401,132,GLOBAL,0x1404,32,0,0x401,32,0,0x404,8,0), "Arco de Magma Bomb.")
    # Em cada um dos 19 passos a API 0C interpola duas vezes,
    # primeiro entre 1,10,9 e depois entre idade-1,19,idade.
    exige(ler(b,0x8CC,"12H") == (0x401,0,0,0x404,132,GLOBAL,0xCD00,1,0,0x2404,132,GLOBAL)
          and ler(b,0x8E4,"19H") == (0x40C,4,0,0x40C,148,GLOBAL,0xCD0A,1,0,
          0xCD0A,10,0,0xCD0A,9,0,0x40C,148,GLOBAL,0xC0E)
          and ler(b,0x90A,"19H") == (0x40C,4,0,0x40C,148,GLOBAL,0x40B,132,GLOBAL,
          0xCD0A,19,0,0x40B,0,0,0x40C,4,0,0xC0E), "Interpolação da bomba.")
    ativo, n, contato = fase(b,voo,9)
    exige((ativo,n,contato) == ([20,20],1,0x972), "Contato direto de Magma Bomb.")
    for i in range(1,20):
        exige(eventos(b,voo,i) == ([(0x8CA,14),(0x908,12),(0x92E,12)],False),
              f"Passo do projétil em {i}.")
    for atingiu in (False,True):
        exige(eventos(b,voo,20,atingiu) == ([(contato,9),(0x97A,28),(0x97C,0xA46)],False)
              and eventos(b,voo,21,atingiu) == ([],True), "O projétil faz só uma tentativa.")
    # Seções auxiliares da explosão, sem um segundo dano.
    exige(ler(b,0x974,"4H") == (0xCD0A,15,0,0x1C0E) and rotina(b,0xA46,0xA60) == 0xADC
          and rotina(b,0xB46,0xB60) == 0xBF4 and rotina(b,0xC58,0xC72) == 0xD98,
          "Seções visuais de Magma Bomb.")
    for i in range(1,11):
        exige(eventos(b,0xADC,i) == ([(0xAEC,0xC58)] if i < 10 else [],i == 10),
              "Duração da explosão.")
    for rotina_aux,fim in [(0xBF4,3),(0xD98,11)]:
        for i in range(1,fim+1):
            chamadas, acabou = eventos(b,rotina_aux,i)
            exige(acabou == (i == fim) and all(op in (49,51,52) for _,op in chamadas),
                  "Contato extra nas partículas da explosão.")
    # O perfil do simulador requer três inteiros. Zero indica ausência
    # de volume para esta API. Nenhum teste espacial é aplicável.
    return janela, qtd, contato, ativo, [0,0,0]


def perfume(b, raiz, ini):
    # Dezesseis emissões visuais, mas um único filho +8BC no último ciclo.
    exige((raiz,ini) == (0x754,0x780), "Raiz de Charm Perfume.")
    janela, qtd, visual = fase(b,ini,0x7D2)
    exige((janela,qtd,visual) == ([6,21],1,0x7A2) and fase(b,ini,0x8BC) == ([21,21],1,0x7BA),
          "Emissões de Charm Perfume.")
    for q in range(1,23):
        fluxo = [(0x7A0,5),(visual,0x7D2)] if 6 <= q <= 21 else []
        if q == 21:
            fluxo.extend([(0x7B8,0x5F),(0x7BA,0x8BC)])
        exige(eventos(b,ini,q) == (fluxo,q == 22), f"Preparação de Charm Perfume em {q}.")
    exige(rotina(b,0x7D2,0x7E0) == 0x830, "Partícula de preparação.")
    for t in range(1,17):
        exige(eventos(b,0x830,t) == ([],t == 16), "Contato extra durante a preparação.")
    voo = rotina(b,0x8BC,0x8C8)
    exige(voo == 0x90E and rotina(b,0xEA8,0xEB6) == 0xF5A
          and ler(b,0x8E2,"3H") == (0xCD0D,0xE74,GLOBAL)
          and ler(b,0x8F4,"8H") == (0xCD00,12,0,0x2407,56,GLOBAL,0x8AE,GLOBAL),
          "Anel de doze partículas.")
    exige(ler(b,0x91E,"7H") == (0x50E,0xCD00,350,0,0x2404,8,0) and valor(b,0x946) == 16,
          "Altura e instante da ativação.")
    # API 11 busca o próximo alvo em global 48, API 08 usa junta 1
    # com avanço 25, API 09 tenta contato direto e CD09 repete a busca.
    exige(ler(b,0x956,"8H") == (0xCD0A,7,0,0x1C0E,0x40C,48,GLOBAL,0x110E)
          and ler(b,0x976,"11H") == (0xCD0A,1,0,0xCD0A,25,0,0x80E,0x90E,0xCD09,0x92A,GLOBAL),
          "Laço de alvos diretos.")
    ativo, n, contato = fase(b,voo,9)
    exige((ativo,n,contato) == ([16,16],1,0x984), "Contato de Charm Perfume.")
    for alvos in range(4):
        for t in range(1,22):
            fluxo = [(0x91E,5),(0x944,0x15)] if t <= 20 else []
            if t == 16:
                fluxo.append((0x95C,28))
                fluxo.extend([(0x964,0x11),(0x982,8),(contato,9)] * alvos)
                fluxo.append((0x964,0x11))
            exige(eventos(b,voo,t,alvos=alvos) == (fluxo,t == 21),
                  f"Charm Perfume com {alvos} alvos na idade {t}.")
    return janela, qtd, contato, ativo, [0,0,0]


def toss(b, raiz, ini):
    # A API 05 atualiza a origem inclusive em q36. Os efeitos menores
    # em +D40 não são os projéteis. São usados também no rastro em voo.
    exige((raiz,ini) == (0x62C,0x658) and ler(b,0x658,"H") == (0x50E,)
          and ler(b,0x66A,"12H") == (0x401,0,0,0x404,12,GLOBAL,0xCD00,6,0,0x5404,12,GLOBAL),
          "Preparação de Rnd Spd Toss.")
    fim = valor(b,0x65A) + 1
    exige(fim == 36, "Instante do lançamento de Rnd Spd Toss.")
    for q in range(1,fim):
        n = min(5,1+q//6) if q%6 == 0 else 0
        espera = [(0x658,5)] + [(0x69E+34*i,0xD40) for i in range(n)]
        exige(eventos(b,ini,q) == (espera,False), f"Preparação de Rnd Spd Toss em {q}.")
    # PM e técnica são únicos. A API 11 percorre os outros participantes,
    # a 0E fornece o destino, a 19 ocupa os espaços restantes por setores.
    exige(ler(b,0x74A,"10H") == (0xCD00,0,0,0x204,40,GLOBAL,0x40C,12,GLOBAL,0x110E)
          and ler(b,0x76E,"7H") == (0x40C,0,GLOBAL,0xE0E,0xCD0D,0xE82,GLOBAL)
          and ler(b,0x7BA,"18H") == (0xCD00,5,0,0x404,12,GLOBAL,0x201,40,GLOBAL,
              0x2404,12,GLOBAL,0xCD00,512,0,0x204,42,GLOBAL)
          and ler(b,0x7DE,"6H") == (0x401,12,GLOBAL,0x4204,42,GLOBAL),
          "Setores e alvos do arremesso.")
    exige(ler(b,0x7EA,"22H") == (0xCD02,0x404,12,GLOBAL,0x201,42,GLOBAL,0x5404,12,GLOBAL,
          0x401,16,GLOBAL,0x1404,12,GLOBAL,0x201,42,GLOBAL,0x1404,16,GLOBAL)
          and ler(b,0x816,"16H") == (0xCD02,0x404,20,GLOBAL,0xCD00,700,0,0x5404,20,GLOBAL,
          0xCD00,400,0,0x1404,20,GLOBAL)
          and ler(b,0x836,"10H") == (0x40C,24,GLOBAL,0x40B,12,GLOBAL,0x40B,20,GLOBAL,0x190E)
          and ler(b,0x84A,"24H") == (0x401,4,0,0x404,0,GLOBAL,0x401,12,0,0x404,8,GLOBAL,
          0x401,24,GLOBAL,0x1404,0,GLOBAL,0x401,32,GLOBAL,0x1404,8,GLOBAL),
          "Dispersão dos lançamentos adicionais.")
    for p in (0x77C,0x880):
        exige(ler(b,p,"12H") == (0xCD00,1,0,0x1204,40,GLOBAL,0xCD00,80,0,0x2404,8,0),
              "Contagem dos globos ou diferença em altura.")
    qtd = valor(b,0x898)
    exige(qtd == 5 and ler(b,0x89E,"5H") == (0x2207,40,GLOBAL,0x7B6,GLOBAL),
          "Quantidade de globos.")
    for n in range(4):
        fluxo = [(0x658,5),(0x740,28),(0x748,28)]
        fluxo += [(0x75C,17),(0x774,14),(0x776,0xEB6)] * n
        fluxo += [(0x75C,17),(0x7A0,28)] + [(0x848,25),(0x87A,0xEB6)] * (qtd-n) + [(0x8A8,95)]
        exige(eventos(b,ini,fim,alvos=n) == (fluxo,True), f"Lançamento com {n} alvos.")
    voo = rotina(b,0xEB6,0xF52)
    exige(voo == 0xF6A and ler(b,0xEB6,"11H") == (0x211,5,0x488,GLOBAL,40,0,0x50E,0x40C,0,GLOBAL,0x210E)
          and ler(b,0xEF0,"7H") == (0x40C,16,0,0x40C,28,0,0x70E)
          and ler(b,0xEFE,"12H") == (0xCD00,3,0,0x7404,28,0,0xCD00,3,0,0x7404,36,0),
          "Orientação e deslocamento dos globos.")
    # A velocidade Y independente é -trunc(Y/19). O giro decorativo de
    # -341 e o ajuste +1024 não se aplicam ao vetor XZ já calculado.
    exige(ler(b,0xF16,"24H") == (0x401,8,0,0x404,32,0,0xCD00,19,0,0x4404,32,0,0xCD00,
          0xFFFF,0xFFFF,0x3404,32,0,0xCD00,0xFEAB,0xFFFF,0x404,24,0)
          and ler(b,0xF46,"6H") == (0xCD00,1024,0,0x1404,20,0), "Altura e giro dos globos.")
    exige(ler(b,0xF7A,"12H") == (0x401,0,0,0x404,12,GLOBAL,0xCD00,5,0,0x5404,12,GLOBAL),
          "Intervalo visual do rastro.")
    for eixo in range(3):
        exige(ler(b,0xFA8+12*eixo,"6H") == (0x401,28+4*eixo,0,0x1404,4+4*eixo,0),
              "Passo do globo antes do teste.")
    exige(ler(b,0xFCC,"14H") == (0x40C,4,0,0xCD0C,44,GLOBAL,0xB0E,0xCD0C,44,GLOBAL,
          0x40C,12,GLOBAL,0x60E), "Caixa do globo.")
    ativo, n, contato = fase(b,voo,6)
    exige((ativo,n,contato) == ([1,19],1,0xFE6), "Janela de contato do globo.")
    for q in range(1,20):
        fluxo = ([(0xFA2,0xD40)] if q%5 == 0 else []) + [(0xFD8,11),(contato,6)]
        exige(eventos(b,voo,q)==(fluxo,False) and eventos(b,voo,q,True)==(
              fluxo+[(0x1000,28),(0x1002,0x106A)],True), f"Contato de Rnd Spd Toss em {q}.")
    exige(eventos(b,voo,20)==([(0x1022,0x106A)],True) and valor(b,0x1016)==0,
          "Globo sem impacto deve encerrar no solo sem nova tentativa.")
    for secao,definicao,posicao,duracao in [(0xD40,0xD4E,0xD9E,12),(0x106A,0x1078,0x1088,8)]:
        exige(rotina(b,secao,definicao) == posicao and all(
              eventos(b,posicao,q) == ([],q>duracao) for q in range(1,duracao+2)),
              "Contato extra em partículas ou explosão do globo.")
    return [fim,fim], qtd, contato, ativo, list(ler(b,BASE+44,"3i"))


def nuvem(b, raiz, ini):
    # Electric Cloud (10). A raiz consulta a junta uma vez na criação.
    # A API 58 vira o emissor, sem chamar outra vez a API 05.
    exige((raiz,ini) == (0xD00,0xD44)
          and ler(b,0xD22,"6H") == (0x580E,0x50E,0x40C,320,GLOBAL,0x250E)
          and ler(b,0xD3A,"5H") == (0xCD0A,32,0,0x1C0E,0xCD0F),
          "Origem inicial de Electric Cloud.")
    janela, qtd, emissao = fase(b,ini,0x1434)
    exige((janela,qtd,emissao) == ([21,21],1,0xF2C), "Disparo único de Electric Cloud.")
    for q in range(1,22):
        fluxo = [(0xD44,0x58)]
        if q == 1:
            fluxo.append((0xF26,16))
        if 2 <= q <= 12:
            fluxo.append((0xDA2,0xF42))
        if q == 3:
            fluxo.extend((0xDF2+30*i,0x109E) for i in range(9))
        if q == 21:
            fluxo.extend([(0xF2A,0x5F),(emissao,0x1434)])
        exige(eventos(b,ini,q) == (fluxo,q == 21), f"Preparação de Electric Cloud em {q}.")
    for p in (0xF42,0x109E,0x1434):
        exige(ler(b,p+12,"H") == (0x50E,), "Cópia da origem inicial de Electric Cloud.")
    voo = rotina(b,0x1434,0x1442)
    # O salto vertical começa em trunc(Y/-19) - 66. A cada idade i de
    # 1 a 19 soma-se ao passo inicial 7*(i-1). O Y não volta a zero.
    exige(voo == 0x15A4 and ler(b,0x1450,"24H") == (0x401,8,0,0x404,28,0,0xCD00,
          0xFFED,0xFFFF,0x4404,28,0,0xCD00,66,0,0x2404,28,0,0x401,8,0,0x404,32,0)
          and ler(b,0x1620,"24H") == (0xCD00,7,0,0x3404,344,GLOBAL,0x401,28,0,0x1404,32,0,
          0x401,344,GLOBAL,0x1404,32,0,0x401,32,0,0x404,8,0), "Arco de Electric Cloud.")
    # Mesmas interpolações 1,10,9 e idade-1,19,idade de Magma Bomb.
    exige(ler(b,0x15BC,"12H") == (0x401,0,0,0x404,344,GLOBAL,0xCD00,1,0,0x2404,344,GLOBAL)
          and ler(b,0x15D4,"19H") == (0x40C,4,0,0x40C,296,GLOBAL,0xCD0A,1,0,
          0xCD0A,10,0,0xCD0A,9,0,0x40C,296,GLOBAL,0xC0E)
          and ler(b,0x15FA,"19H") == (0x40C,4,0,0x40C,296,GLOBAL,0x40B,344,GLOBAL,
          0xCD0A,19,0,0x40B,0,0,0x40C,4,0,0xC0E), "Interpolação da nuvem.")
    ativo,n,contato = fase(b,voo,9)
    exige((ativo,n,contato) == ([20,20],1,0x16F6), "Contato direto de Electric Cloud.")
    for i in range(1,20):
        exige(eventos(b,voo,i) == ([(0x15BA,14),(0x15F8,12),(0x161E,12),
              (0x168C,7),(0x169A,7),(0x16A8,7)],False), f"Voo da nuvem em {i}.")
    fim = [(0x16AC+6*i,0x1CB2) for i in range(4)] + [(0x16C4+6*i,0x1FC2) for i in range(7)]
    fim.extend([(0x16F4,28),(contato,9)])
    exige(ler(b,0x159A,"4H") == (0xCD0A,32,0,0x1C0E) and ler(b,0x16EE,"4H") == (0xCD0A,26,0,0x1C0E)
          and all(eventos(b,voo,20,acerto) == (fim,True) for acerto in (True,False)),
          "O contato de Electric Cloud encerra o projétil na idade 20.")
    # Entre a raiz e o bloco seguinte do cabeçalho só há uma palavra
    # da API 09 e nenhuma correspondente às caixas ou aos segmentos.
    limite = BASE + ler(b,4,"I")[0]
    exige(limite == 0x213A and ler(b,limite,"H") == (0x711,), "Limite das seções da nuvem.")
    for op in (6,9,0x59,0x5B):
        locais = [p for p in range(raiz,limite,2) if ler(b,p,"H") == (op*256+14,)]
        exige(locais == ([contato] if op == 9 else []), "Contato secundário inesperado na nuvem.")
    return janela, qtd, contato, ativo, [0,0,0]


def giga(b, raiz, ini):
    """Giga Freeze, EFE 272. As três seções têm a mesma vida de 22 ciclos."""
    exige((raiz, ini) == (0x8BC, 0x8F4) and ler(b,0x8DE,"4H") == (0xCD0A,1,0,0x1C0E)
          and ler(b,0x926,"6H") == (0xCD0A,38,0,0x1C0E,0x5F0E,0x50E),
          "Abertura e primeira emissão de Giga Freeze.")
    janela = [valor(b,0x8F6),valor(b,0x906)]
    aux, visual = valor(b,0x93E), valor(b,0x990)
    exige(janela == [27,41] and (aux,visual) == (4,3), "Calendário de Giga Freeze.")
    for pos, modulo, op, destino in [(0x932,aux,0x1407,0x950), (0x984,visual,0x407,0x980)]:
        exige(ler(b,pos,"20H") == (0x401,0,0,0x404,0,GLOBAL,0xCD00,modulo,0,0x5404,0,GLOBAL,
              0xCD00,0,0,op,0,GLOBAL,destino,GLOBAL), "Seleção dos visuais de gelo.")
    exige(ler(b,0x95A,"21H") == (0x201,28,0,0x404,32,GLOBAL,0xCD0D,0xBB0,GLOBAL,
          0xCD00,1,0,0x1204,28,0,0xCD00,2,0,0x5204,28,0), "Alternância dos cristais.")
    # O comando CD0D de q40 é executado, mas as três vagas ainda estão
    # ocupadas pelos cristais de q28, q32 e q36. Não há sorteio adicional.
    limite = ler(b,0xBE6,"H")[0]
    exige([(ler(b,p,"6H")) for p in (0x9CC,0xBE4,0xDDA)] ==
          [(0x111,14,520,GLOBAL,52,0),(0x211,3,1248,GLOBAL,60,0),(0x311,14,1428,GLOBAL,52,0)],
          "Vagas das três seções de Giga Freeze.")
    disparos, cristais = [], []
    for q in range(1,43):
        chamadas = [(0x8F4,0x58)]
        if q == 27:
            chamadas.extend([(0x92C,0x1C),(0x92E,0x5F)])
        if 27 <= q <= 41:
            chamadas.append((0x930,5))
            if q % aux == 0:
                chamadas.append((0x966,0xBE4))
                if len(cristais) < limite:
                    cristais.append(q)
            if q % visual:
                chamadas.append((0x9AC,0x9CC))
                disparos.append(q)
            else:
                chamadas.append((0x9B4,0xDDA))
        exige(eventos(b,ini,q) == (chamadas,q==42), f"Emissões de Giga Freeze em {q}.")
    exige(cristais == [28,32,36] and disparos == [28,29,31,32,34,35,37,38,40,41], "Emissões com volume de contato.")
    for sec, mov, rotacao in [(0x9CC,0xA4A,0xA8A),(0xBE4,0xCAE,0xCEE),(0xDDA,0xE58,0xE98)]:
        exige(ler(b,sec+12,"H") == (0x50E,) and rotina(b,sec,sec+14) == mov,
              "Herança da posição do emissor.")
        for idade in range(1,24):
            chamadas = [(rotacao,7)] if idade < 23 else []
            if sec == 0x9CC and idade < 20:
                chamadas.append((0xB5A,0x5B))
            for tocou in (False,True):
                exige(eventos(b,mov,idade,tocou) == (chamadas,idade == 23),
                      f"Vida em +0x{sec:X}, idade {idade}.")
    # A seção +DDA troca só o desenho. Não testa contato.
    exige(b[0x9E8:0xA4A] == b[0xDF6:0xE58], "Dispersão do visual de Giga Freeze.")
    def dispersao(inicio):
        out = []
        for eixo in range(3):
            pos, reg = inicio + 32*eixo, 28 + eixo*4
            exige(ler(b,pos,"4H") == (0xCD02,0x404,reg,0)
                  and ler(b,pos+14,"3H") == (0x5404,reg,0)
                  and ler(b,pos+26,"3H") == (0x2404,reg,0), "Vetores de Giga Freeze.")
            out.append([valor(b,pos+8),valor(b,pos+20)])
        return out
    sorteios, cristal = dispersao(0x9E8), dispersao(0xC00)
    exige(sorteios == [[60,30],[40,-60],[40,160]] and cristal == [[110,55],[30,-10],[40,160]],
          "Dispersão dos cristais.")
    exige(ler(b,0xC60,"20H") == (0xCD02,0x204,52,0,0xCD00,1200,0,0x5204,52,0,
          0xCD00,1600,0,0x1204,52,0,0xCD02,0x204,54,0), "Dois sorteios do cristal auxiliar.")
    # Aplicar o passo e só depois medir a caixa da partícula.
    for eixo in range(3):
        reg = 28 + 4*eixo
        exige(ler(b,0xA5A+eixo*12,"6H") == (0x401,reg,0,0x404,reg+12,0)
              and ler(b,0xAB0+eixo*12,"6H") == (0x401,reg+12,0,0x1404,4+4*eixo,0),
              "Deslocamento da partícula.")
    exige(ler(b,0xA7E,"7H") == (0x40C,16,0,0x40C,40,0,0x70E)
          and vetor(b,0xA8C,40,0,0x7404) == [2]*3, "Rotação de Giga Freeze.")
    exige(ler(b,0xAD4,"12H") == (0xCD00,8,0,0x2404,32,0,0xCD00,6,0,0x1404,36,0),
          "Aceleração da partícula.")
    exige(ler(b,0xAEC,"14H") == (0x4203,0x24,GLOBAL,0,0,0x404,0,GLOBAL,0xCD00,1,0,0x7404,0,GLOBAL),
          "Raio do gelo.")
    for eixo, pos in enumerate([0xB08,0xB14,0xB2C]):
        exige(ler(b,pos,"6H") == (0x401,0,GLOBAL,0x404,8+4*eixo,GLOBAL), "Semieixos do gelo.")
    exige(ler(b,0xB20,"6H") == (0xCD00,60,0,0x1404,12,GLOBAL)
          and ler(b,0xB38,"18H") == (0xCD00,20,0,0x5407,0,0,0xB28,GLOBAL,0x40C,8,GLOBAL,
                                     0x40C,0,GLOBAL,0xCD0A,1,0,0x5B0E), "Contato do gelo.")
    tamanhos = ler(b,BASE+0x24,"24h")
    exige(tamanhos == (50,63,76,89,102,115,128,138,148,158,168,180,192,204,209,214,219,224,
          229,234,239,239,239,239), "Curva de expansão de Giga Freeze.")
    fim, extra = valor(b,0xB38)-1, valor(b,0xB20)
    raios = [v >> 1 for v in tamanhos[1:fim+1]]
    opcoes = dict(emissoes=1, modulo_visual=visual, modulo_auxiliar=aux, dispersao=sorteios,
                  limite_auxiliar=limite, dispersao_auxiliar=cristal, deslocamento_bits=valor(b,0xA8C),
                  aceleracao=[0,-valor(b,0xAD4),valor(b,0xAE0)], raios=raios,
                  extra_vertical=extra, vida=valor(b,0xA4A)-1)
    return janela, 0xB5A, [1,fim], [raios[0],raios[0]+extra,raios[0]], opcoes


def inverno(b, raiz, ini):
    """Winter Blast, EFE 274. Visual circular e um único laço de contatos."""
    janela, qtd, pos = fase(b, ini, 0x356)
    exige((raiz,ini,janela,qtd,pos) == (0x300,0x32C,[10,10],1,0x340)
          and ler(b,0x320,"6H") == (0x20E,0xCD0A,1,0,0x1C0E,0xCD0F),
          "Abertura de Winter Blast.")
    for q in range(1,11):
        fluxo = [(0x33E,0x5F),(pos,0x356)] if q == 10 else []
        exige(eventos(b,ini,q) == (fluxo,q == 10), f"Emissão de Winter Blast em {q}.")
    mov = rotina(b,0x356,0x362)
    exige(mov == 0x3BA and valor(b,0x3BA) == 31 and valor(b,0x3D6) == 10
          and ler(b,0x3DC,"6H") == (0x5404,0,GLOBAL,0xCD00,1,0)
          and ler(b,0x3F2,"4H") == (0xCD0A,38,0,0x1C0E), "Som de preparação.")
    exige(ler(b,0x370,"6H") == (0xCD00,340,0,0x404,32,0)
          and ler(b,0x394,"6H") == (0xCD00,300,0,0x404,40,0)
          and valor(b,0x3FA) == 20 and valor(b,0x446) == valor(b,0x47E) == 2,
          "Movimento da textura do efeito de Winter Blast.")
    vida, idade = valor(b,0x40A), valor(b,0x48A)
    exige((vida, idade) == (65,47) and ler(b,0x4CC,"12H") ==
          (0xCD0A,40,0,0x1C0E,0xCD0A,1,0,0xCD0A,25,0,0x80E,0x90E),
          "Som, junta e deslocamento do contato.")
    for i in range(1,vida+2):
        visual = ([(0x3F8,0x1C)] if i in (1,11,21) else [])
        if i <= vida:
            visual.extend([(0x42C,0x19),(0x464,0x19)])
        # Nenhum alvo, um, três ou todos os índices possíveis. A marca de
        # um alvo não deve encerrar a varredura nem disparar seu som.
        for n, mascara in ([(0,0),(1,0),(1,1),(3,0),(3,1),(3,2),(3,7),(9,0)] if i==idade else [(1,0)]):
            fluxo = list(visual)
            if i == idade:
                for k in range(n):
                    fluxo.extend([(0x4A2,0x11),(0x4BA,0x60)])
                    if not mascara & (1<<k):
                        fluxo.extend([(0x4D2,0x1C),(0x4E0,8),(0x4E2,9)])
                fluxo.append((0x4A2,0x11))
            exige(eventos(b,mov,i,alvos=n,marcados=mascara) == (fluxo,i>vida),
                  f"Winter Blast na idade {i}, {n} alvos, máscara {mascara}.")
    return janela, qtd, 0x4E2, [idade,idade], [0,0,0], vida


def vento(b, raiz, ini):
    """Wind Cutter, EFE 269. Raiz, dois visuais e projétil com três estados."""
    janela, qtd, pos = fase(b, ini, 0x67A)
    exige((raiz,ini,janela,qtd,pos) == (0x33C,0x362,[14,14],1,0x3D2)
          and ler(b,0x35E,"4H") == (0x50E,0xCD0F,0x580E,0x50E)
          and ler(b,0x3BA,"4H") == (0xCD0A,0,0,0x1C0E), "Abertura de Wind Cutter.")
    exige(valor(b,0x382)==1 and ler(b,0x388,"3H")==(0x5404,48,GLOBAL)
          and valor(b,0x366)==10 and valor(b,0x3D8)==15, "Intervalos da preparação.")
    for q in range(1,16):
        fluxo = [(0x362,0x58),(0x364,5)]
        if q<=10:
            fluxo.append((0x39E,0x4FC))
        if q==1:
            fluxo.extend([(0x3B4,0x3FA),(0x3C0,0x1C)])
        if q==14:
            fluxo.append((pos,0x67A))
        if q==15:
            fluxo.append((0x3E8,0x5F))
        exige(eventos(b,ini,q) == (fluxo,q==15), f"Preparação de Wind Cutter em q{q}.")
    for secao, mov, vida, vagas in [(0x3FA,0x44A,15,3),(0x4FC,0x5B4,20,8)]:
        exige(rotina(b,secao,secao+12)==mov and ler(b,secao+2,"H")== (vagas,)
              and all(eventos(b,mov,i)==([],i>vida) for i in range(1,vida+2)),
              "Visual auxiliar de Wind Cutter.")
    exige(ler(b,0x686,"4H") == (0xCD0A,28,0,0x1C0E)
          and rotina(b,0x67A,0x68E)==0x6BA and ler(b,0x67A,"6H")==(0x311,1,0x2A0,GLOBAL,76,0)
          and eventos(b,0x69C,0) == ([(0x70A,0),(0x70C,0x45),(0x714,0x25)],False),
          "Origem e lançamento de Wind Cutter.")
    exige(ler(b,0x73A,"6H") == (0xCD00,0,0,0x4404,32,0)
          and ler(b,0x790,"6H") == (0x401,32,0,0x1404,8,0)
          and ler(b,0x7B8,"3H") == (0xCD0A,1,0)
          and ler(b,0x8C4,"3H") == (0xCD0A,1,0), "Ajuste vertical e junta do alvo.")
    exige(eventos(b,0x6BA,1,alvos=0)==([(0x77E,0x1A)],True)
          and eventos(b,0x6BA,1)==([(0x77E,0x1A),(0x7CA,0x38),(0x7D8,0x32),(0x7E6,0x2B)],False),
          "Mira inicial de Wind Cutter.")
    exige(ler(b,0x7F0,"7H")== (0xCD0A,0xFFC0,0xFFFF,0xCD0A,64,0,0x290E)
          and ler(b,0x86E,"7H")== (0xCD0A,1,0,0x40C,0,GLOBAL,0x2C0E)
          and ler(b,0x898,"7H")== (0x40C,0,GLOBAL,0x40C,48,GLOBAL,0x60E)
          and ler(b,0x8B6,"4H")== (0xCD0A,20,0,0x1C0E), "Dispersão, contato e som.")
    volume=vetor(b,0xB0C,0,GLOBAL)
    passo=vetor(b,0x80A,44)
    limite=valor(b,0x84A)
    exige(passo==[0,0,128] and limite==60, "Passo e término de Wind Cutter.")
    for idade in range(2,limite+1):
        for caixa, acerto in [(False,False),(True,False),(True,True)]:
            fluxo=[(0x7FC,0x29),(0x83A,0x39),(0x848,0x31)]
            if idade<limite:
                fluxo.extend([(0x866,11),(0x87A,0x2C)])
                if caixa:
                    fluxo.append((0x8A4,6))
                    if acerto:
                        fluxo.append((0x8BC,0x1C))
                else:
                    fluxo.extend([(0x8D6,0x38),(0x8E4,0x32),(0x8F2,0x2B)])
            exige(eventos(b,0x6BA,idade,acerto,estado=1,caixa=caixa)==(fluxo,False),
                  f"Fluxo de Wind Cutter na idade {idade}.")
    exige(ler(b,0x8F6,"12H") == (0xCD00,2,0,0x404,40,0,0xCD00,10,0,0x404,56,0)
          and vetor(b,0x91E,12,GLOBAL,0x7404)==[3]*3 and valor(b,0x95E)==1,
          "Desaceleração de Wind Cutter.")
    for resto in range(10,0,-1):
        exige(eventos(b,0x6BA,61,estado=2,resto=resto)==(
            [(0x91C,0x30),(0x94E,0x32),(0x95C,0x31)],resto==1), "Término de Wind Cutter.")
    return janela,qtd,0x8A4,[2,limite-1],volume,passo


def giro(b, raiz, ini):
    # 265. Os laterais têm dois comandos de lançamento no mesmo ciclo.
    # A seção seguinte lê a mesa a cada chamada, antes de sobregravá-la.
    exige((raiz,ini)==(0xD8C,0xE8C) and ler(b,0xE82,"7H")==
          (0xCD0A,2,0,0x1C0E,0xCD0F,0x50E,0x580E), "Início de Spinning Shot.")
    fim = valor(b,0xE90)
    a, c = valor(b,0xEDE), valor(b,0xF36)
    exige((fim,a,c)==(39,24,27) and ler(b,0xEEE,"5H")== (0xCD0A,29,0,0x1C0E,0x5F0E),
          "Som e término do preparo de Spinning Shot.")
    for q in range(1,fim+1):
        fluxo=[(0xE8C,5),(0xE8E,0x58)]
        if q==a:
            fluxo.extend([(0xEF4,0x1C),(0xEF6,0x5F),(0xF1C,0x1100),(0xF2E,0x1100)])
        if q==c:
            fluxo.append((0xF6A,0x1100))
        exige(eventos(b,ini,q)==(fluxo,q==fim), f"Raiz de Spinning Shot em q{q}.")
    lateral=vetor(b,0xEF8,4,GLOBAL)
    oposto=valor(b,0xF22)
    exige(ler(b,0xF28,"3H")== (0x404,4,GLOBAL), "Giro do segundo projétil.")
    lancamentos=[[a,*lateral],[a,oposto,*lateral[1:]],[c,*vetor(b,0xF46,4,GLOBAL)]]
    exige(lancamentos==[[24,730,60,24],[24,-730,60,24],[27,0,0,21]],
          "Ângulos e vida dos três arcos.")
    mov=rotina(b,0x1100,0x1132)
    exige(mov==0x114A and ler(b,0x1100,"6H")== (0x111,12,0x34C,GLOBAL,44,0)
          and ler(b,0x110C,"19H")== (0x50E,0x401,4,GLOBAL,0x1404,20,0,
              0x401,8,GLOBAL,0x204,40,0,0x401,12,GLOBAL,0x204,42,0)
          and ler(b,0x1140,"5H")== (0x40C,28,0,0xE0E,0xCD0F),
          "Origem e captura única da posição de destino.")
    exige(ler(b,mov,"8H")== (0x201,42,0,0x2407,0,0,0x1134,GLOBAL)
          and ler(b,0x1168,"17H")== (0x40C,28,0,0xCD0A,85,0,0x20B,40,0,0xD0E,
              0x40C,40,GLOBAL,0x40C,0,GLOBAL,0x60E)
          and ler(b,0x11A2,"4H")== (0xCD0A,20,0,0x1C0E),
          "Passo antes do contato e som de Spinning Shot.")
    # A idade 1 já tem passo e contato. Só há rastro se a API 06 falhar.
    for _,_,_,limite in lancamentos:
        for idade in range(1,limite):
            for acerto in (True,False):
                chamadas=[(0x117A,0x0D),(0x1188,6),(0x11A8,0x1C) if acerto else (0x119A,0x11C8)]
                exige(eventos(b,mov,idade,acerto,limite=limite)==(chamadas,acerto),
                      f"Contato de Spinning Shot na idade {idade}.")
        exige(eventos(b,mov,limite,limite=limite)==([],True), "Passo extra de Spinning Shot.")
    exige(rotina(b,0x11C8,0x11D6)==0x11E6 and ler(b,0x11D4,"H")== (0x50E,)
          and all(eventos(b,0x11E6,i)==([],i==6) for i in range(1,7)),
          "O rastro dura cinco ciclos sem contato.")
    volume=vetor(b,0x13A6,40,GLOBAL)
    exige(ler(b,0x10C2,"4H")== (0xCD0A,1,0,0x200E)
          and [i+1 for i,v in enumerate(b[BASE+0x1D6+1:BASE+0x1D6+fim]) if v]==
              [*range(10,15),*range(18,23),*range(26,31)], "Junta 1 no brilho dos três giros.")
    limite=max(x[3] for x in lancamentos)
    return [a,c],0x1188,[1,limite-1],volume,dict(preparacao=[1,fim],disparo=a,intervalo=c-a,
        vida=limite,emissoes=len(lancamentos),vetor=[0,0,-85],lancamentos=lancamentos)


def agulha(b, raiz, ini):
    # 275. Cada EFE tem uma raiz, um projétil e vinte espaços de rastro.
    exige((raiz,ini)==(0x3B0,0x41A) and ler(b,raiz,"6H")== (0x11,1,0xEC,GLOBAL,28,0)
          and vetor(b,0x3D2,4,GLOBAL)==[90,150,255]
          and ler(b,0x3F6,"18H")== (0xCD0A,0,0,0xCD0A,150,0,0x40C,4,GLOBAL,0xCD0A,13,0,
              0x100E,0xCD0A,0,0,0x1C0E,0xCD0F), "Cor, carga ou som da raiz de Ice Needle.")
    janela,qtd,chamada=fase(b,ini,0x448)
    q=valor(b,ini)
    exige(janela==[q,q] and (q,qtd,chamada)==(13,1,0x432)
          and all(eventos(b,ini,i)==([(0x42A,0x58),(0x42C,5)],False) for i in range(1,q))
          and eventos(b,ini,q)==([(0x430,0x5F),(0x432,0x448)],True),
          "A agulha deve reter a última origem do preparo.")
    mov=rotina(b,0x448,0x454)
    passo=vetor(b,0x46C,28)
    bits=vetor(b,0x49E,28,0,0x7404)
    exige(mov==0x4C4 and ler(b,0x448,"6H")== (0x111,1,0x108,GLOBAL,40,0)
          and ler(b,0x462,"5H")== (0x50E,0xCD0A,12,0,0x1C0E)
          and ler(b,0x490,"7H")== (0x40C,16,0,0x40C,28,0,0x70E)
          and passo==[0,0,-920] and bits==[3,3,3],
          "Origem, som ou rotação de Ice Needle.")
    ativo,n,contato=fase(b,mov,6)
    vida=valor(b,mov)
    volume=ler(b,BASE+52,"3i")
    exige((n,contato,vida)==(1,0x512,21) and ativo==[1,vida-1]
          and all(ler(b,0x4D4+12*i,"6H")== (0x401,28+i*4,0,0x1404,4+i*4,0) for i in range(3))
          and ler(b,0x4F8,"14H")== (0x40C,4,0,0xCD0C,52,GLOBAL,0xB0E,
              0xCD0C,52,GLOBAL,0x40C,0,GLOBAL,0x60E)
          and ler(b,0x532,"4H")== (0xCD0A,40,0,0x1C0E), "Passo, contato ou som da agulha.")
    for i in range(1,vida):
        marcha=[(0x504,11),(0x512,6)]
        exige(eventos(b,mov,i,False)==(marcha+[(0x524,0x558),(0x52A,0x558)],False)
              and eventos(b,mov,i,True)==(marcha+[(0x538,0x1C)],True),
              f"Impacto da agulha na idade {i}.")
    exige(eventos(b,mov,vida)==([],True), "Movimento extra de Ice Needle.")
    # Duas partículas por passo sem acerto. Sorteios independentes em X,Y,Z.
    exige(rotina(b,0x558,0x564)==0x5FA and ler(b,0x558,"6H")== (0x211,20,0x130,GLOBAL,28,0)
          and ler(b,0x572,"H")== (0x50E,)
          and all(ler(b,0x574+44*i,"22H")== (0xCD02,0x404,0,GLOBAL,
                0xCD00,120,0,0x5404,0,GLOBAL,0xCD00,60,0,0x2404,0,GLOBAL,
                0x401,0,GLOBAL,0x1404,4+4*i,0) for i in range(3))
          and all(eventos(b,0x5FA,i)==([],i==8) for i in range(1,9))
          and ler(b,BASE+18,"7H")== (128,116,103,91,78,66,53), "Rastro de Ice Needle.")
    return janela,contato,ativo,list(volume),dict(preparacao=[1,q-1],disparo=q,
        vida=vida,emissoes=qtd,vetor=passo,deslocamento_bits=bits[0])


def conferir_mergulho(b, raiz, ini, local, qtd, pos, janela):
    exige((raiz,ini,local,qtd,pos,janela)==(0xB60,0xB8E,0xC8E,1,0x120C,[23,33])
          and ler(b,raiz,"6H")== (0x11,4,0x160,GLOBAL,28,0)
          and ler(b,0xB82,"6H")== (0xCD0A,2,0,0x1C0E,0x580E,0xCD0F)
          and ler(b,0xC72,"4H")== (0xCD0A,29,0,0x1C0E)
          and ler(b,0xCA0,"4H")== (0xCD0A,6,0,0x1C0E), "Raiz e sons de Buster Dive.")
    # O retorno de 59 só determina o som de acerto e duas raízes de faíscas.
    # Os dois ramos convergem sem encerrar a janela ativa.
    for p in (0xC90,0xCB6):
        exige(ler(b,p,"6H")== (0xCD00,0,0,0x407,116,GLOBAL), "Resultado de 59 em Buster Dive.")
    for q in range(1,35):
        for tocou in (False,True):
            fluxo=[]
            if 23<=q<=26:
                fluxo.extend([(0xBB4,0x20),(0xC14,0x13),(0xC16,5)])
            if q==23:
                fluxo.extend([(0xC28,0xCE4),(0xC50,0x5F),(0xC78,0x1C)])
            if 23<=q<=33:
                fluxo.extend([(0xC7A,5),(0xC8E,0x59)])
                if tocou:
                    fluxo.append((0xCA6,0x1C))
                fluxo.append((0xCB4,11))
                if tocou:
                    fluxo.extend([(0xCC6,0xDBC),(0xCCC,0xDBC)])
            exige(eventos(b,ini,q,tocou)==(fluxo,q==34), f"Buster Dive em q{q}.")
    # Poeira junto aos pés, com dois sorteios independentes de -50 a 49.
    for d in range(2):
        exige(ler(b,0xBB6+d*44,"22H")== (0xCD02,0x404,116,GLOBAL,
               0xCD00,100,0,0x5404,116,GLOBAL,0xCD00,50,0,0x2404,116,GLOBAL,
               0x401,116,GLOBAL,0x1404,4+8*d,0), "Desvio de posição da poeira.")
    # Aro no piso e faíscas não fazem testes adicionais.
    for sec,aux in [(0xCE4,0xD40),(0xDBC,0xF5C)]:
        exige(rotina(b,sec,sec+12)==aux, "Seção auxiliar de Buster Dive.")
        for i in range(1,12):
            seq,fim=eventos(b,aux,i)
            esperado=[0x31,0x33,0x34]*4 if sec==0xDBC and i<=10 else []
            exige(fim==(i==11) and [op for _,op in seq]==esperado, "Aro ou faíscas de Buster Dive.")


def feixe(b, cab, raiz, ini):
    # A raiz inicia com uma cópia extra de 05, antes da chamada de 02.
    exige((raiz, ini) == (0xF50, 0xFBC) and ler(b,0xF64,"H") == (0x050E,)
          and vetor(b,0xF74,128,GLOBAL) == [255,110,70]
          and ler(b,0xF98,"13H") == (0xCD0A,0,0,0xCD0A,150,0,0x40C,128,GLOBAL,0xCD0A,100,0,0x100E),
          "Abertura de Prominence Beam.")
    for p, som in [(0xFB2,1),(0x1042,3),(0x104A,-55),(0x10AA,6)]:
        exige(ler(b,p,"HiH") == (0xCD0A,som,0x1C0E), "Som do feixe.")
    disparo = valor(b,0xFBE)
    exige(disparo == 28, "Disparo de Prominence Beam.")
    for q in range(1, disparo+1):
        fluxo = [(0xFBC,5)] + ([(0xFCE,0x5F),(0xFD0,0xFEA)] if q==disparo else [(0xFE4,0x58)])
        exige(eventos(b,ini,q) == (fluxo,q==disparo), "Preparação do feixe.")
    exige(ler(b,0xFEA,"6H") == (0x111,4,0x1F8,GLOBAL,44,0)
          and rotina(b,0xFEA,0x1034) == 0x1054 and ler(b,0x100E,"H")==(0x50E,)
          and vetor(b,0x1010,28) == [2026,2026,0], "Inicialização do filho do feixe.")
    # 42 indica recolhimento. 40 é o comprimento da cauda em unidades de mundo.
    for p, reg in ((0xFF6,42),(0x1002,40)):
        exige(valor(b,p)==0 and ler(b,p+6,"3H") == (0x204,reg,0), "Estado inicial do feixe.")
    limite = valor(b,0x1054)
    exige(limite == 30 and ler(b,0x105A,"5H") == (0x3407,0,0,0x103C,GLOBAL)
          and valor(b,0x1064)==1 and ler(b,0x106A,"3H")== (0x204,42,0)
          and ler(b,0x1070,"8H")== (0xCD00,0,0,0x1207,42,0,0x116C,GLOBAL),
          "O filho só testa a caixa se idade <= 30 e o resultado anterior for zero.")
    exige(ler(b,0x1080,"13H")== (0x40C,140,GLOBAL,0x40C,152,GLOBAL,0x60E,
          0x401,152,GLOBAL,0x204,42,0) and ler(b,0x109A,"8H")== (0xCD00,0,0,0x407,152,GLOBAL,0x108A,GLOBAL)
          and ler(b,0x10B2,"6H")== (0xCD0D,0x135E,GLOBAL,0xCD09,0x116C,GLOBAL),
          "O impacto gera a seção +1392 e salta diretamente para a retração.")
    exige(ler(b,0x10BE,"9H")== (0x401,0,0,0x404,152,GLOBAL,0xCD00,2,0)
          and ler(b,0x10D0,"11H")== (0x5404,152,GLOBAL,0xCD00,0,0,0x1407,152,GLOBAL,0x10C4,GLOBAL)
          and ler(b,0x10E6,"9H")== (0x40B,0,0,0xCD0A,5,0,0xCD0D,0x12B0,GLOBAL),
          "A cauda em +12E4 nasce nas idades pares livres.")
    exige(ler(b,0x111C,"7H") == (0x40C,16,0,0x40C,128,GLOBAL,0x70E)
          and vetor(b,0x112A,128,GLOBAL,0x7404) == [3]*3, "Rotação e escala do passo.")
    for eixo in range(3):
        exige(ler(b,0x114E+12*eixo,"6H") == (0x401,128+4*eixo,GLOBAL,0x1404,4+4*eixo,0),
              "Passo após o teste do feixe.")
    exige(valor(b,0x1172) == valor(b,0x11A0) == 86
          and ler(b,0x1178,"3H")== (0x1204,40,0)
          and valor(b,0x117E)==valor(b,0x118E)==1000
          and ler(b,0x1184,"5H")== (0x3207,40,0,0x1166,GLOBAL)
          and ler(b,0x1194,"6H")== (0x204,40,0,0xCD09,0x1196,GLOBAL)
          and ler(b,0x11A6,"11H")== (0x2204,40,0,0xCD00,0,0,0x4207,40,0,0x1196,GLOBAL)
          and valor(b,0x11BC)==-1 and ler(b,0x11C2,"4H")== (0x404,0,0,0xCD0F),
          "O comprimento cresce até 1000 e decresce até ficar não positivo.")
    exige(rotina(b,0x12E4,0x1322)==0x1332 and rotina(b,0x1392,0x139E)==0x13B0,
          "Seções visuais do feixe.")
    for q in range(1,10):
        exige(eventos(b,0x1332,q)==([],q==9), "Duração do rastro do feixe.")
    for q in range(1,6):
        exige(eventos(b,0x13B0,q)==([] if q==5 else [(0x13C0,0x13D8)],q==5),
              "Emissões visuais do impacto.")
    volume = vetor(b,cab[2]+14,140,GLOBAL)
    passo = vetor(b,0x10F8,128,GLOBAL)
    return [disparo]*2, 0x108C, [1,limite], volume, dict(
        preparacao=[1,disparo], disparo=disparo, emissoes=1, vetor=passo, deslocamento_bits=3)


def furacao(b, cab, raiz, ini):
    exige((raiz,ini)==(0x490,0x4DA) and ler(b,raiz,"6H")== (0x11,1,0x140,GLOBAL,28,0)
          and ler(b,0x4A4,"H")== (0x50E,), "Abertura de Hurricane.")
    for p, som in [(0x5C2,2),(0x690,41),(0x72A,29)]:
        exige(ler(b,p,"HiH")== (0xCD0A,som,0x1C0E), "Som de Hurricane.")
    for p, n in [(0x510,3),(0x55E,4),(0x674,15)]:
        exige(ler(b,p,"6H")== (0xCD00,n,0,0x5404,72,GLOBAL), "Período de Hurricane.")
    janela,n,pos=fase(b,ini,0x5CE)
    exige((janela,n,pos)==([24,24],1,0x590), "Emissão única de Hurricane.")
    for q in range(1,67):
        fluxo=[(0x4DA,5)]
        if q<=35 and q%3==0:
            fluxo.append((0x52C,0x7D2))
        if q>=16 and q%4==0:
            fluxo.append((0x57A,0x96C))
        if q==24:
            fluxo.append((0x590,0x5CE))
        if q==1:
            fluxo.append((0x5C8,0x1C))
        exige(eventos(b,ini,q)==(fluxo,q==66), "Atualização da raiz de Hurricane.")
    mov=rotina(b,0x5CE,0x5DA)
    exige(mov==0x606 and ler(b,0x5CE,"6H")== (0x111,1,0x15C,GLOBAL,36,0)
          and ler(b,0x5E8,"8H")== (0x50E,0xCD00,0,0,0x404,8,0,0xCD0F),
          "Centro de Hurricane na origem do lançador, com altura zerada.")
    exige(ler(b,0x618,"10H")== (0x40C,72,GLOBAL,0xCD0A,0,0,0xCD0A,4,0,0x1A0E)
          and valor(b,0x62C)==-1 and valor(b,0x5F8)==-1, "Vínculo com a raiz.")
    exige(ler(b,0x70C,"7H")== (0xCD0A,1000,0,0x40C,72,GLOBAL,0x5A0E),
          "Teste de raio de Hurricane.")
    def argumento(p):
        op,v=ler(b,p,'Hi')
        exige(op==0xCD0A,'Argumento de Hurricane.')
        return v
    volume=vetor(b,cab[2]+12,0,GLOBAL)
    exige(volume==[argumento(0x70C)]*3, "Raio de Hurricane.")
    exige([argumento(p) for p in (0x6C4,0x6CA,0x6D6,0x6DC,0x73A,0x740,0x74C,0x752)]
          ==[1,30,0,6200,36,39,6200,0], "Escala visual do redemoinho.")
    ativo,n,local=fase(b,mov,0x5A)
    exige((ativo,n,local)==([31,35],1,0x718), "Contato de Hurricane.")
    for idade in range(1,40):
        a=[(0x616,0x5F)] if idade==35 else []
        a.append((0x62A,0x1A))
        exige(eventos(b,mov,idade,estado=-1)==(a,True),"Filho de Hurricane sem raiz.")
        for acertou in (False,True):
            fluxo=a.copy()
            if idade==4:
                fluxo.append((0x696,0x1C))
            if idade<=30:
                fluxo.extend([(0x6E2,0x28),(0x708,0x28)])
            elif idade<=35:
                fluxo.append((local,0x5A))
                if acertou:
                    fluxo.append((0x730,0x1C))
            else:
                fluxo.extend([(0x758,0x28),(0x77E,0x28)])
            exige(eventos(b,mov,idade,acertou)==(fluxo,idade==39), "Filho de Hurricane.")
    return janela,local,ativo,volume,dict(emissoes=1,disparo=janela[0],vida=argumento(0x740)-1)


def laser(b, raiz, ini):
    """Heat Laser. O disparo e o visual do filho são distintos do contato."""
    janela, qtd, pos = fase(b, ini, 0x3BC)
    exige((raiz,ini,janela,qtd,pos)==(0x270,0x29C,[21,21],1,0x2B0)
          and ler(b,raiz,"6H")== (0x11,4,0xC0,GLOBAL,28,0)
          and ler(b,0x29C,"3H")== (0xCD00,20,0), "Abertura de Heat Laser.")
    for p, som in [(0x292,0),(0x3D8,17),(0x3E0,-55),(0x544,16)]:
        exige(ler(b,p,"HiH")== (0xCD0A,som,0x1C0E), "Som de Heat Laser.")
    for q in range(1,22):
        fluxo = [(0x2AC,5),(0x2AE,0x5F),(pos,0x3BC)] if q==21 else []
        exige(eventos(b,ini,q)==(fluxo,q==21), "Ciclo de disparo de Heat Laser.")
    mov=rotina(b,0x3BC,0x3CA)
    exige(mov==0x3EA and ler(b,0x3BC,"7H")== (0x211,4,0x1B0,GLOBAL,28,0,0x50E),
          "Origem da seção filha de Heat Laser.")
    for p, inicio, fim in [(0x3FA,[47,9,5],[15,2,0]),(0x486,[61,42,17],[15,15,0])]:
        exige(vetor(b,p,4,GLOBAL)==inicio and vetor(b,p+36,16,GLOBAL)==fim
              and ler(b,p+72,"25H")== (0xCD0A,0,0,0x40C,4,0,0xCD0A,33,0,0xCD0A,35,0,
                 0xCD0A,0,0,0xCD0A,7168,0,0x40C,4,GLOBAL,0x40C,16,GLOBAL,0x120E),
              "Visual de Heat Laser.")
    idade=valor(b,0x502)+1
    exige(idade==15 and ler(b,0x544,"12H")== (
          0xCD0A,16,0,0x1C0E,0xCD0A,1,0,0xCD0A,25,0,0x80E,0x90E),
          "Junta, distância e som de Heat Laser.")
    for i in range(1,idade+1):
        visual = {1:[(0x472,0x12)],4:[(0x4FE,0x12)]}.get(i,[])
        for n, mascara in ([(0,0),(1,0),(1,1),(3,0),(3,1),(3,2),(3,7),(9,0)] if i==idade else [(1,0)]):
            fluxo = list(visual)
            if i == idade:
                for k in range(n):
                    fluxo.extend([(0x51A,0x11),(0x532,0x60)])
                    if not mascara & (1<<k):
                        fluxo.extend([(0x54A,0x1C),(0x558,8),(0x55A,9)])
                fluxo.append((0x51A,0x11))
            exige(eventos(b,mov,i,alvos=n,marcados=mascara) == (fluxo,i==idade),
                  f"Heat Laser na idade {i}, {n} alvos, máscara {mascara}.")
    return janela,0x55A,[idade,idade],[0,0,0],dict(emissoes=qtd,disparo=janela[0])


def conferir_estatica(b, raiz, ini, local, qtd):
    exige((raiz,ini,local,qtd)==(0x6EC,0x712,0x790,1)
          and ler(b,raiz,"6H")== (0x11,4,0x13C,GLOBAL,28,0)
          and ler(b,0x70E,"2H")== (0x50E,0xCD0F), "Raiz de Static Elect.")
    exige(ler(b,0x754,"HiH")== (0xCD0A,24,0x1C0E)
          and ler(b,0x7A2,"HiH")== (0xCD0A,12,0x1B0E), "Som e efeito de Static Elect.")
    # Global 20 recebe a resposta da API 59. Só continuar se for zero.
    exige(ler(b,0x792,"8H")== (0xCD00,0,0,0x1407,20,GLOBAL,0x778,GLOBAL),
          "Retorno do segmento de Static Elect.")
    for primeiro in (12,13,14,None):
        for q in range(1,16):
            acertou = q == primeiro
            fluxo = ([(0x722,0x58)] if q < 11 else []) + [(0x724,5)]
            if q == 12:
                fluxo.extend([(0x75A,0x1C),(0x76C,0x5F)])
            if 12 <= q < 15:
                fluxo.append((local,0x59))
            if q < 15:
                fluxo.append((0x7AC,0x7D0) if acertou else (0x7A8,0x1B))
            fim = acertou or q == 15
            exige(eventos(b,ini,q,acertou)==(fluxo,fim), f"Static Elect em q{q}.")
            if fim:
                break
    exige(rotina(b,0x7D0,0x7DE)==0x7EE and ler(b,0x7DC,"H")== (0x50E,)
          and rotina(b,0xD8E,0xD9A)==0xDDE, "Seções filhas de Static Elect.")
    for q in range(1,5):
        fluxo = [(p,0xD8E) for p in (0x7FE,0x804,0x80A)] if q<4 else []
        exige(eventos(b,0x7EE,q)==(fluxo,q==4), "Número de faíscas de Static Elect.")
    exige(ler(b,0xDA8,"H")==ler(b,0xDC8,"H")== (0xCD02,), "Sorteios de Static Elect.")
    for q in range(1,11):
        exige(eventos(b,0xDDE,q)==([(0xDEE,5)] if q<10 else [],q==10),
              "Duração da faísca de Static Elect.")


def veneno(b,raiz,ini):
    """O temporizador de dano e os três pulsos gráficos seguem o próprio relógio."""
    janela, qtd, pos = fase(b, ini, 0x9CE)
    exige((raiz,ini,janela,qtd,pos)==(0x8F8,0x926,[11,11],1,0x97A)
          and ler(b,raiz,"6H")== (0x11,1,0xB4,GLOBAL,28,0)
          and ler(b,0x91A,"H")== (0x50E,), "Raiz de Poison Powder.")
    for p,som in ((0x91C,19),(0x980,31),(0xA2C,7)):
        exige(ler(b,p,"HiH")== (0xCD0A,som,0x1C0E), "Som de Poison Powder.")
    pulsos = [valor(b,p) for p in (0x928,0x938,0x948)]
    exige(pulsos==[11,21,31], "Emissões de Poison Powder.")
    for q in range(1,33):
        fluxo = [(0x926,5)]
        if q == 11:
            fluxo.extend([(0x978,0x5F),(pos,0x9CE)])
        if q in pulsos:
            fluxo.append((0x986,0x1C))
            fluxo.extend((p,0xA5A) for p in range(0x988,0x9CA,6))
        exige(eventos(b,ini,q)==(fluxo,q==32), f"Poison Powder em q{q}.")
    # Cada seção de pó usa três chamadas CD02. Os 33 sorteios por pulso
    # foram conferidos separadamente com as leituras da semente em RAM.
    exige(rotina(b,0xA5A,0xA66)==0xB0A
          and ler(b,0xA5A,"6H")== (0x211,45,0xEC,GLOBAL,44,0)
          and ler(b,0xA74,"H")== (0x50E,)
          and all(ler(b,p,"H")== (0xCD02,) for p in (0xA82,0xA8A,0xAB6))
          and ler(b,0xAEE,"H")== (0x070E,), "Partículas de Poison Powder.")
    mov=rotina(b,0x9CE,0x9DA)
    idade=valor(b,mov)
    exige(mov==0x9EA and idade==50 and ler(b,0x9CE,"6H")== (0x111,1,0xD0,GLOBAL,28,0)
          and ler(b,0xA2C,"12H")== (0xCD0A,7,0,0x1C0E,0xCD0A,1,0,0xCD0A,25,0,0x80E,0x90E),
          "Atraso e posição de contato de Poison Powder.")
    for q in range(1,idade):
        exige(eventos(b,mov,q)==([],False), f"Contato prematuro de Poison Powder em {q}.")
    for n,mascara in [(0,0),(1,0),(1,1),(3,0),(3,1),(3,2),(3,7),(9,0)]:
        fluxo=[]
        for k in range(n):
            fluxo.extend([(0xA02,0x11),(0xA1A,0x60)])
            if not mascara & (1<<k):
                fluxo.extend([(0xA32,0x1C),(0xA40,8),(0xA42,9)])
        fluxo.append((0xA02,0x11))
        exige(eventos(b,mov,idade,alvos=n,marcados=mascara)==(fluxo,True),
              f"Poison Powder na idade 50, {n} alvos, máscara {mascara}.")
    return janela,0xA42,[idade,idade],[0,0,0],dict(emissoes=qtd,disparo=janela[0],
            preparacao=[pulsos[0],pulsos[-1]],intervalo=pulsos[1]-pulsos[0])


def tempestade(b,raiz,ini):
    # O controlador usa API20. Os pontos da tabela só aparecem na
    # decoração do tipo 7, após o contato. A seção paralela percorre
    # os alvos uma única vez, sem testar caixa ou executar a API60.
    mov = rotina(b,0xD68,0xD74)
    exige((raiz,ini,mov)==(0xC78,0xCAC,0xD9A)
          and ler(b,0xC8C,"4H")== (0xCD0A,0,0,0x200E)
          and ler(b,0xCAC,"4H")== (0xCD0A,1,0,0x200E)
          and ler(b,0xD82,"4H")== (0xCD0A,0,0,0x200E)
          and ler(b,0xDF8,"6H")== (0xCD00,36,0,0x5404,56,GLOBAL)
          and ler(b,0xE6A,"8H")== (0xCD0A,1,0,0xCD0A,25,0,0x80E,0x90E)
          and ler(b,0x16EC,"H")== (0x450E,) and ler(b,0x179C,"H")== (0x450E,),
          "Seções e juntas de Confused Storm.")
    for q in range(1,101):
        fluxo = [(0xCB2,0x20)]
        if q==1: fluxo.extend([(0xCD0,0xF38),(0xCDC,0x1C)])
        if q==10: fluxo.append((0xCFA,0xF38))
        if q in (60,61,62): fluxo.append((0xD2C,0xF38))
        if q==25: fluxo.append((0xD42,0xD68))
        exige(eventos(b,ini,q)==(fluxo,q==100),f"Tempestade, raiz q{q}.")
    for idade in range(1,65):
        for n in range(5) if idade==24 else (1,):
            fluxo = [(0xDD6,0xF38)] if 14<=idade<64 else []
            if idade==1: fluxo.append((0xE1A,0x1C))
            if idade==24:
                fluxo.extend([(0xE2C,0x5F),(0xE34,0x1C)])
                fluxo.extend([(0xE3C,0x11),(0xE5A,0x30),(0xE68,0x30),(0xE76,8),
                              (0xE78,9),(0xE86,0x30),(0xE94,0x30)]*n)
                fluxo.append((0xE3C,0x11))
            if idade<64: fluxo.append((0xEC0,0x28))
            exige(eventos(b,mov,idade,alvos=n)==(fluxo,idade==64),
                  f"Tempestade, idade {idade}, {n} alvos.")
    return [25,25],0xE78,[24,24],[0,0,0],dict(emissoes=1,disparo=25,preparacao=[60,81],vida=64)


def tremar(b, raiz, ini):
    # O primeiro filho é a onda no chão. +1238 é a pedra, única seção
    # com teste de contato. As seções +14C0 e +154E só desenham.
    onda = rotina(b,0xE74,0xE8E)
    pedra = rotina(b,0x1238,0x1252)
    exige((raiz,ini,onda,pedra)==(0xE20,0xE4C,0xEA6,0x1368)
          and ler(b,0xE42,"4H")== (0xCD0A,1,0,0x1C0E)
          and ler(b,0xE80,"7H")== (0x50E,0xCD00,0,0,0x404,8,0)
          and ler(b,0xE9C,"4H")== (0xCD0A,21,0,0x1C0E)
          and ler(b,0x1244,"7H")== (0x50E,0xCD00,0,0,0x404,8,0),
          "Seções de Tremar divergentes.")
    ciclo = valor(b,0xE4C)
    disparo = ciclo + valor(b,0xEA6) - 1
    comuns = valor(b,0xF8A)
    for q in range(1,ciclo+1):
        fluxo = [(0xE5C,5),(0xE5E,0xE74)] if q==ciclo else []
        exige(eventos(b,ini,q)==(fluxo,q==ciclo),f"Raiz de Tremar em q{q}.")
    for t in range(1,22):
        for n in range(9) if t==3 else (1,):
            fluxo = []
            if t==3:
                fluxo = [(0xEB6,0x5F)] + [(0xEBE,0x11),(0xED6,0x0E),(0xED8,0x1238)]*n
                fluxo.append((0xEBE,0x11))
                fluxo.extend([(0xF46,0x19),(0xF78,0x1238)]*comuns)
                fluxo.extend((p,0x13) for p in (0xFFE,0x101E,0x1032,0x1052))
            if t==6:
                fluxo.extend((p,0x13) for p in (0x109C,0x10BC,0x10D0,0x10F0))
            exige(eventos(b,onda,t,alvos=n)==(fluxo,t==21),f"Onda de Tremar, idade {t}, {n} alvos.")
    # Cada velocidade vertical possível. Depois da queda, a nova subida
    # começa com dez unidades a menos de impulso e já sofre gravidade.
    vel = valor(b,0x130A)
    inicial = valor(b,0x1316)
    freio = valor(b,0x13D6)
    limite = valor(b,0x13B4)
    grav = valor(b,0x1444)
    exige((vel,inicial,freio,limite,grav)==(15,-100,10,3,14)
          and ler(b,0x139E,"5H")== (0x3407,0,GLOBAL,0x1410,GLOBAL)
          and ler(b,0x13BA,"5H")== (0x5207,48,0,0x144A,GLOBAL)
          and ler(b,0x145E,"7H")== (0xCD0C,48,GLOBAL,0x40C,0,GLOBAL,0x60E)
          and ler(b,0x1472,"5H")== (0x1407,0,GLOBAL,0x144A,GLOBAL)
          and ler(b,0x147E,"6H")== (0xCD00,65535,65535,0x404,0,0),
          "Gravidade ou contato de Tremar divergente.")
    duracoes = []
    for v0 in range(inicial,inicial+vel):
        y,vy,choques=0,v0,0
        for t in range(1,60):
            y+=vy
            if y>0:
                choques+=1
                if choques==limite:
                    duracoes.append(t)
                    break
                y,vy=0,v0+choques*freio
            vy+=grav
    exige(len(duracoes)==vel and min(duracoes)==33, "Duração mínima de Tremar.")
    vida=max(duracoes)
    volume=list(ler(b,BASE+48,"3i"))
    return [ciclo,ciclo],0x146A,[1,vida-1],volume,dict(emissoes=comuns,disparo=disparo,vida=vida)


def lagrima(exe,b,cab,raiz,ini):
    # A raiz calcula o respingo nos pés do autor, depois substitui a
    # posição pela mira no alvo. Só +C12 é a gota que recebe a API06.
    queda = rotina(b,0xC12,0xC1E)
    exige((raiz,ini,queda)==(0x818,0x8AC,0xC48)
          and ler(b,0x83A,"H")==ler(b,0xC2C,"H")== (0x50E,)
          and ler(b,0x8FC,"11H")== (0x40C,12,GLOBAL,0x250E,0x50E,0x401,16,GLOBAL,0x2404,8,0)
          and ler(b,0x8E0,"6H")== (0xCD00,2,0,0x5404,24,GLOBAL)
          and vetor(b,0x92C,12,GLOBAL)==[0,0,-50]
          and ler(b,0x974,"6H")== (0x401,16,GLOBAL,0x2404,8,0),
          "Mira de Tear Drop divergente.")
    for pos,som in ((0x8BC,59),(0xCF8,36),(0xD98,37)):
        exige(ler(b,pos,"HiH")== (0xCD0A,som,0x1C0E),"Sons de Tear Drop.")
    criacao, preparo, fim = valor(b,0x9A8), valor(b,0x8C4), valor(b,0x9C4)
    exige((criacao,preparo,fim)==(5,14,60),"Tempos da raiz de Tear Drop.")
    for q in range(1,fim+1):
        fluxo = [(0x8C2,28)] if q==1 else []
        if q<=preparo and q%2==0:
            fluxo += [(0x902,0x25),(0x904,5),(0x912,0x126E)]
        fluxo += [(0x92A,0x38),(0x95C,0x39),(0x96A,0x31),(0x972,0x17)]
        if q==1:
            fluxo.append((0x9A2,0x9E4))
        if q==criacao:
            fluxo += [(0x9B8,0xAB4),(0x9BE,0xC12)]
        exige(eventos(b,ini,q)==(fluxo,q==fim),f"Raiz de Tear Drop em q{q}.")
    armado = valor(b,0xCDA)
    for t in range(1,armado+1):
        fluxo = [(0xC82,0x1A),(0xCB4,0x1A)]
        if t==armado:
            fluxo += [(0xCEA,0x5F),(0xCFE,28)]
        exige(eventos(b,queda,t)==(fluxo,False)
              and eventos(b,queda,t,True)==([(0xC82,0x1A)],True),"Vínculo da gota ao pai.")
    # A API 2C testa a caixa atualizada. O contato ocupa a fila só
    # se a API 06 aceitar. Tanto a caixa quanto o chão geram som 37.
    grav, teto = valor(b,0xD02), valor(b,0xD0E)
    y0, desconto = valor(b,0x980), valor(b,0xCC2)
    altura = max(ler(exe,0x8012CECE-SLUS+i*52,"h")[0] for i in range(177))
    exige((armado,grav,teto,y0,desconto,altura)==(8,8,200,500,5,1200)
          and ler(b,0xCB6,"18H")== (0x401,0,0,0x404,24,GLOBAL,0xCD00,5,0,0x3404,24,GLOBAL,
                                     0x401,24,GLOBAL,0x2404,8,0)
          and ler(b,0xD2A,"6H")== (0x401,32,0,0x1404,8,0)
          and ler(b,0xD44,"10H")== (0x40C,24,GLOBAL,0xCD0A,1,0,0x40C,0,GLOBAL,0x2C0E)
          and ler(b,0xD68,"7H")== (0x40C,0,GLOBAL,0x40C,24,GLOBAL,0x60E)
          and ler(b,0xD7C,"6H")== (0x401,8,0,0x404,24,GLOBAL),
          "Geometria da gota divergente.")
    volume=vetor(b,cab[2]+12,0,GLOBAL)
    for h,final in ((250,22),(310,23),(altura,29)):
        y,t = -h-y0-armado*desconto,armado
        while y<0:
            t+=1
            y+=min(teto,grav*(t-armado))
            for caixa in (False,True):
                fluxo = [(0xD42,11),(0xD56,0x2C)]
                if caixa:
                    fluxo.append((0xD74,6))
                if caixa or y>=0:
                    fluxo+=[(0xD9E,28)]+[(0xDB8,0x126E)]*30
                exige(eventos(b,queda,t,estado=1,caixa=caixa,resto=y)==(fluxo,False),
                      f"Queda de Tear Drop na idade {t}, Y={y}.")
        exige(t==final,"Idade final de contato inesperada.")
    for estado in range(2,7):
        exige(eventos(b,queda,t+estado-1,estado=estado)==([],estado==6),"Fim da gota.")
    disparo=criacao+armado-1
    return [criacao,disparo],0xD74,[armado+1,t],volume,dict(emissoes=1,
        preparacao=[1,preparo],disparo=disparo,vida=fim)


def arremesso(b,raiz,ini):
    # EFE 306. A API 05 usa a junta do clipe atual. O global zero contém
    # o resto de q por 6 na raiz e o resultado da caixa no projétil.
    exige((raiz,ini)==(0x3DC,0x408)
          and ler(b,raiz,"6H")== (17,1,0x14C,GLOBAL,28,0)
          and ler(b,0x620,"6H")== (0x211,1,0x348,GLOBAL,40,0)
          and ler(b,0x41C,"17H")== (0x401,0,0,0x404,0,GLOBAL,0xCD00,6,0,
                                  0x5404,0,GLOBAL,0xCD00,0,0,0x1407,0),
          "Raiz de Poop Spd Toss.")
    for pos,c in ((0x3FE,53),(0x44C,51),(0x6AA,-55),(0x71C,54)):
        exige(ler(b,pos,"HiH")== (0xCD0A,c,0x1C0E),"Som de Poop Spd Toss.")
    disparo=valor(b,0x40C)+1
    for q in range(1,disparo+1):
        seq=[(0x408,0x58),(0x40A,5)]
        if q==disparo:
            seq.extend([(0x452,28),(0x454,0x5F),(0x456,0x620)])
        elif q%6==0:
            seq.append((0x444,0x4AA))
        exige(eventos(b,ini,q,atingiu=bool(q%6))==(seq,q==disparo),
              f"Junta de Poop Spd Toss em q{q}.")
    voo=rotina(b,0x620,0x69C)
    v=vetor(b,0x62E,28)
    bits=vetor(b,0x660,28,0,0x7404)
    exige(disparo==21 and voo==0x6B4 and v==[0,0,-1040] and bits==[3,3,3]
          and ler(b,0x62C,"H")== (0x50E,)
          and ler(b,0x652,"7H")== (0x40C,16,0,0x40C,28,0,0x70E)
          and ler(b,0x684,"Hi3H")== (0xCD00,-341,0x404,24,0)
          and ler(b,0x690,"Hi3H")== (0xCD00,1024,0x1404,20,0)
          and ler(b,0x6EE,"14H")== (0x40C,4,0,0xCD0C,24,GLOBAL,0xB0E,0xCD0C,24,GLOBAL,0x40C,0,GLOBAL,0x60E),
          "Vetor de Poop Spd Toss.")
    for k in range(3):
        exige(ler(b,0x6CA+12*k,"6H")== (0x401,28+4*k,0,0x1404,4+4*k,0),
              "Movimento XYZ de Poop Spd Toss.")
    ativo,n,local=fase(b,voo,6)
    vida=valor(b,voo)+1
    exige((ativo,n,local,vida)==([1,19],1,0x708,20) and eventos(b,voo,vida)==([],True),
          "Fim do projétil de Poop Spd Toss.")
    for q in range(1,vida):
        seq=[(0x6C4,0x4AA),(0x6FA,11),(local,6)]
        exige(eventos(b,voo,q)==(seq,False)
              and eventos(b,voo,q,True)==(seq+[(0x722,28),(0x724,0x76C)],True),
              f"Contato de Poop Spd Toss na idade {q}.")
    return [disparo,disparo],local,ativo,list(ler(b,0x4C,"3i")),dict(emissoes=1,
        preparacao=[1,disparo],disparo=disparo,vida=vida,vetor=v,deslocamento_bits=bits[0])


def aurora(b,raiz,ini):
    # EFE 278. 05 inicializa, 45 atualiza a junta no começo de cada
    # ciclo da raiz, inclusive no ciclo em que a idade muda para -1.
    filho = rotina(b,0x1094,0x10A0)
    exige((raiz,ini,filho)==(0xF28,0xF5A,0x10B2)
          and ler(b,raiz,"6H")== (17,1,0x130,GLOBAL,28,0)
          and ler(b,0x1094,"6H")== (0x111,1,0x14C,GLOBAL,28,0)
          and ler(b,0xF4A,"8H")== (0x50E,0xCD00,0,0,0x404,96,GLOBAL,0xCD0F)
          and ler(b,0xF96,"6H")== (0xCD00,1,0,0x404,96,GLOBAL)
          and ler(b,0x10AE,"2H")== (0x50E,0xCD0F),
          "Inicialização de Aurora Freeze.")
    for pos,c in ((0xF6C,33),(0x1088,30),(0x1180,7)):
        exige(ler(b,pos,"HiH")== (0xCD0A,c,0x1C0E),"Som de Aurora Freeze.")
    abertura,final,libera=valor(b,0xF5C),valor(b,0xF7A),valor(b,0x100A)
    for q in range(1,final+1):
        seq=[(ini,0x45)]
        if q==abertura:
            seq.extend([(0xF72,28),(0xF74,0x1094)])
        if q<=10:
            seq.extend((p,0x138C) for p in (0xFCE,0xFE0,0xFF2,0x1004))
        if q==libera:
            seq.append((0x101A,0x5F))
        if 30<=q<56:
            seq.extend([(0x1060,0x138C),(0x1072,0x138C)])
        if q==30:
            seq.append((0x108E,28))
        exige(eventos(b,ini,q)==(seq,q==final),f"Raiz de Aurora Freeze q{q}.")
    contato,vida=valor(b,0x1152),valor(b,0x1188)
    raio=ler(b,0x1164,"i")[0]
    exige((abertura,final,libera,contato,vida,raio)==(1,56,30,64,93,2000)
          and ler(b,0x1162,"7H")== (0xCD0A,2000,0,0x40C,56,GLOBAL,0x5A0E)
          and valor(b,0x10D6)==36 and ler(b,0x1102,"H")== (0x50E,),
          "Limites da aurora.")
    for q in range(1,vida+1):
        for atingiu in (False,True):
            seq=[(0x10C4,0x1A),(0x1102,5)]
            if q in (40,45,50,55,60):
                seq.append((0x114C,0x1250))
            if q==contato:
                seq.append((0x116E,0x5A))
                if atingiu:
                    seq.append((0x1186,28))
            natural=eventos(b,filho,q,atingiu,estado=q if q<final else -1,limite=int(q>=final))
            corte=eventos(b,filho,q,atingiu,estado=-1,limite=0)
            exige(natural==(seq,q==vida) and corte==(seq,q<=36 or q==vida),
                  f"Contato, corte ou fim da aurora em q{q}.")
    return [abertura]*2,0x116E,[contato]*2,[raio]*3,dict(emissoes=1,
        preparacao=[1,final],disparo=abertura,vida=vida)


def meltdown(b,raiz,ini):
    # API 20 da apresentação inicial não desloca o centro da API 5A.
    # A raiz lê de novo a junta zero na liberação. O filho copia XZ e zera Y.
    filho = rotina(b,0x94C,0x966)
    exige((raiz,ini,filho)==(0x884,0x920,0x97E)
          and ler(b,0x8A6,"HiH")== (0xCD0A,0,0x200E)
          and ler(b,0x958,"2Hi3H")== (0x50E,0xCD00,0,0x404,8,0),
          "Inicialização de Meltdown.")
    for pos,tipo,vagas,base in [(raiz,0,1,0x37C),(0x94C,1,1,0x398),
            (0xE3C,2,1,0x3B4),(0x10EA,3,10,0x3D4),(0x1202,4,20,0x514)]:
        exige(ler(b,pos,"4H")== (0x11+(tipo<<8),vagas,base,GLOBAL),
              f"Seção de Meltdown em +0x{pos:X}.")
    for pos,som in ((0x974,22),(0x98E,2),(0x9A6,22),(0x9DE,6)):
        exige(ler(b,pos,"HiH")== (0xCD0A,som,0x1C0E), "Som de Meltdown.")
    libera,contato = 1+valor(b,ini), 1+valor(b,0x9AE)
    raio = ler(b,0xDBC,"i")[0]
    exige((libera,contato,raio)==(7,41,1630)
          and ler(b,0xDBA,"Hi4H")== (0xCD0A,raio,0x40C,0x2EC,GLOBAL,0x5A0E),
          "Raio e ciclos de Meltdown.")
    for q in range(1,libera+1):
        seq = [(0x932,5),(0x934,0x5F),(0x936,0x94C)] if q==libera else []
        exige(eventos(b,ini,q)==(seq,q==libera),f"Raiz de Meltdown em q{q}.")
    for i in range(1,contato+1):
        seq = []
        if i==17:
            seq.append((0x994,28))
        if i==21:
            seq.append((0x9AC,28))
        if i<25:
            seq.append((0xBD8,0x10EA))
        if i==25:
            seq.extend([(0x9E4,28),(0x9E6,0xE3C)])
        if 31<=i<=34:
            seq.extend((0xA58+6*j,0x1202) for j in range(5))
        if i==contato:
            seq.append((0xDC6,0x5A))
        for acertou in (False,True):
            chamadas,fim = eventos(b,filho,i,acertou)
            exige([c for c in chamadas if c[1]!=0x28]==seq and fim==(i==contato)
                  and sum(c[1]==0x28 for c in chamadas)==
                  (9 if i<25 else 6 if 31<=i<=34 else 4 if i<contato else 0),
                  f"Seção de dano de Meltdown na idade {i}.")
    for pos,n in ((0xE72,21),(0x1170,7),(0x12A8,16)):
        for idade in range(1,n+1):
            exige(eventos(b,pos,idade)==([],idade==n),f"Visual de Meltdown em +0x{pos:X}.")
    return [libera]*2,0xDC6,[contato]*2,[raio]*3,dict(emissoes=1,disparo=libera,vida=contato)


def guindaste(b,raiz,ini):
    # A primeira API 06 positiva grava o centro ou a ponta no evento.
    exige((raiz,ini)==(0x598,0x5C4), "Raiz de Power Crane.")
    for pos,tipo,n,base,tamanho,rot in [(raiz,0,1,0xE4,28,ini),(0x5F0,1,1,0x100,56,0x62E),
            (0x9CA,2,25,0x138,32,0x9F4),(0xA5C,3,6,0x458,40,0xAF2)]:
        exige(ler(b,pos,"4Hi")== (0x11+(tipo<<8),n,base,GLOBAL,tamanho)
              and rotina(b,pos,pos+(20 if tipo==0 else 12))==rot,
              f"Seção de Power Crane em +0x{pos:X}.")
    for pos,som in ((0x5BA,42),(0x624,43),(0x63E,43),(0x7FC,44)):
        exige(ler(b,pos,"HiH")== (0xCD0A,som,0x1C0E), "Som de Power Crane.")
    libera=1+valor(b,ini)
    ultimo=valor(b,0x656)
    vida=valor(b,0x7B4)
    cauda=valor(b,0x858)-1
    volume=list(ler(b,0x70,"3i"))
    exige((libera,ultimo,vida,cauda)==(21,25,35,14)
          and ler(b,0x60A,"H")== (0x50E,) and ler(b,0x618,"Hi3H")== (0xCD00,0,0x404,44,0)
          and ler(b,0x84C,"Hi3H")== (0xCD00,1,0x404,44,0)
          and ler(b,0x884,"Hi3H")== (0xCD00,1,0x1404,44,0), "Contadores de Power Crane.")
    for q in range(1,libera+1):
        seq=[(0x5D6,0x5F),(0x5D8,5),(0x5DA,0x5F0)] if q==libera else []
        exige(eventos(b,ini,q)==(seq,q==libera),f"Liberação de Power Crane em q{q}.")
    for p in (0x68A,0x770):
        exige(ler(b,p,"7H")== (0xCD0C,0x3C,GLOBAL,0x40C,0x2C,0,0x60E), "Caixa de Power Crane.")
    exige(ler(b,0x6D2,"7H")== (0x40C,12,GLOBAL,0xE0E,0x40C,12,GLOBAL)
          and ler(b,0x6E0,"HiHiH")== (0xCD0A,100,0xCD0A,63,0xD0E)
          and ler(b,0x6FA,"7H")== (0xCD00,3,0,0x7404,4,GLOBAL,0x40C)
          and ler(b,0x712,"HiH")== (0xCD0A,-250,0x190E), "Passo e ponta de Power Crane.")
    for i in range(3):
        for p in (0x666,0x71A):
            exige(ler(b,p+12*i,"6H")== (0x401,4+4*i,0,0x404,24+4*i,GLOBAL), "Guardar centro.")
        exige(ler(b,0x73E+12*i,"6H")== (0x401,12+4*i,GLOBAL,0x1404,4+4*i,0), "Estender ponta.")
        for p in (0x78E,0x828):
            exige(ler(b,p+12*i,"6H")== (0x401,24+4*i,GLOBAL,0x404,4+4*i,0), "Restaurar centro.")
        exige(ler(b,0x804+12*i,"6H")== (0x401,4+4*i,0,0x404,32+4*i,0), "Ponto de impacto.")

    def filho(idade,estado,acerto=None):
        # Só a idade e o registro local +2C governam os desvios.
        p=0x62E
        seq=[]
        v=None
        for _ in range(140):
            op,reg,seg,dest=ler(b,p,"4H")
            cmd=op&255
            if cmd==15:
                return seq,estado,idade<0
            if cmd==0:
                v=valor(b,p)
            elif cmd==7:
                exige(reg in (0,44) and not seg and v is not None, "Desvio de Power Crane.")
                x=idade if not reg else estado
                segue=(x!=v,x==v,x>=v,x>v,x<=v,x<v)[op>>12]
                p=p+10 if segue else BASE+dest
                continue
            elif cmd==4 and not seg and reg in (0,44):
                if not reg:
                    exige(op==0x404 and v==-1, "Fim de Power Crane.")
                    idade=-1
                else:
                    exige(op in (0x404,0x1404) and v==1, "Estado de Power Crane.")
                    estado=v if op==0x404 else estado+v
            elif cmd==13:
                seq.append((p,BASE+reg))
            elif cmd==14:
                seq.append((p,op>>8))
                if op==0x60E:
                    estado=int(p==acerto)
            elif cmd in (1,2,3):
                v=None
            else:
                exige(cmd in (4,10,11,12), "Instrução de Power Crane.")
            p+=2 if cmd in (2,14) else 10 if cmd==3 else 6
        raise ValueError("Sem retorno em Power Crane.")

    centro=[(0x696,6)]
    ponta=[(0x6CC,0x9CA),(0x6D8,14),(0x6EC,13),(0x718,25),(0x76E,11),(0x77C,6)]
    particulas=[(0x868,0xA5C),(0x86E,0xA5C)]
    for i in range(1,vida+1):
        som=[(0x644,28)] if i==6 else []
        exige(filho(i,0)==(som+(centro+ponta if i<=ultimo else []),0,i==vida),
              f"Voo de Power Crane na idade {i}.")
        if i<=ultimo:
            for k in (0x696,0x77C):
                seq,st,fim=filho(i,0,k)
                exige((st,fim)==(2,False) and seq==som+centro+(ponta if k==0x77C else [])
                      +[(0x802,28)]+particulas,f"Contato de Power Crane na idade {i}.")
                for j in range(1,cauda+1):
                    seq,st,fim=filho(i+j,st)
                    exige(fim==(j==cauda) and seq==([(0x644,28)] if i+j==6 else [])
                          +([] if fim else particulas), "Dissipação de Power Crane.")
    return [libera]*2,0x696,[1,ultimo],volume,dict(emissoes=1,disparo=libera,vida=vida,
        offset_ponta=0x77C,passo=100,giro_maximo=63,extensao=250,cauda=cauda)


def tecnica(exe, ef, i):
    b = ef[TAMANHO*i:TAMANHO*(i+1)]
    cab = ler(b, 0, "13I")
    exige(cab[12] == 256+i, f"Efeito incorreto no bloco {i}.")
    raiz = BASE + cab[0]
    ini = rotina(b, raiz, raiz+(28 if i==14 else 22 if i in (1,15) else 20))
    segmento = i in (12, 37, 38, 43, 44, 46, 47, 48)
    contato = 0x59 if segmento else {24: 6, 7: 0x5A, 22: 0x5A, 50: 6, 23: 6, 40: 6, 14: 9, 32: 9, 5: 9, 15: 0x5A, 1: 6, 19: 6, 9: 6, 13: 6, 18: 9, 16: 0x5B, 10: 9, 54: 6, 36: 9, 4: 9, 2: 6, 3: 0x5B, 17: 6, 11: 6, 20: 6, 49: 0x5B}[i]
    secao = None if segmento else {24: 0x5F0, 7: 0x94C, 22: 0x1094, 50: 0x620, 23: 0xC12, 40: 0x1238, 14: 0xD68, 32: 0x9CE, 5: 0x3BC, 15: 0x5CE, 1: 0xFEA, 19: 0x448, 9: 0x1100, 13: 0x67A, 18: 0x356, 16: 0x9CC, 10: 0x1434, 54: 0xEB6, 36: 0x8BC, 4: 0x866, 2: 0xB12, 3: 0x170E, 17: 0x730, 11: 0xC7E, 20: 0x39C, 49: 0x672}[i]
    if i == 24:
        janela, local, ativo, volume, opcoes = guindaste(b,raiz,ini)
    elif i == 7:
        janela, local, ativo, volume, opcoes = meltdown(b,raiz,ini)
    elif i == 22:
        janela, local, ativo, volume, opcoes = aurora(b,raiz,ini)
    elif i == 50:
        janela, local, ativo, volume, opcoes = arremesso(b,raiz,ini)
    elif i == 23:
        janela, local, ativo, volume, opcoes = lagrima(exe,b,cab,raiz,ini)
    elif i == 40:
        janela, local, ativo, volume, opcoes = tremar(b,raiz,ini)
    elif i == 14:
        janela, local, ativo, volume, opcoes = tempestade(b,raiz,ini)
    elif i == 32:
        janela, local, ativo, volume, opcoes = veneno(b,raiz,ini)
    elif i == 5:
        janela, local, ativo, volume, opcoes = laser(b,raiz,ini)
    elif i == 15:
        janela, local, ativo, volume, opcoes = furacao(b,cab,raiz,ini)
    elif i == 1:
        janela, local, ativo, volume, opcoes = feixe(b,cab,raiz,ini)
    elif i == 19:
        janela, local, ativo, volume, opcoes = agulha(b, raiz, ini)
    elif i == 9:
        janela, local, ativo, volume, opcoes = giro(b, raiz, ini)
    elif i == 13:
        janela, qtd, local, ativo, volume, passo = vento(b, raiz, ini)
    elif i == 18:
        janela, qtd, local, ativo, volume, vida = inverno(b, raiz, ini)
    elif i == 16:
        janela, local, ativo, volume, opcoes = giga(b, raiz, ini)
    elif i == 10:
        janela, qtd, local, ativo, volume = nuvem(b, raiz, ini)
    elif i == 54:
        janela, qtd, local, ativo, volume = toss(b, raiz, ini)
    elif i == 36:
        janela, qtd, local, ativo, volume = perfume(b, raiz, ini)
    elif i == 4:
        janela, qtd, local, ativo, volume = magma(b, raiz, ini)
    elif i == 49:
        janela, local, ativo, volume, spray = odor(b, raiz, ini)
    elif i == 20:
        janela, qtd, local, ativo, volume = agua(b, raiz, ini)
    elif i == 11:
        janela, qtd, local, ativo, volume = megalo(b, cab, raiz, ini)
    elif i == 17:
        janela, qtd, local, ativo, volume = estatua(b, cab, raiz, ini)
    else:
        janela, qtd, local = fase(b, ini, contato if segmento else secao)
    if segmento:
        ativo = janela
        reg = 60 if i == 12 else 104 if i in (46,47) else 0
        pos = {12: 0xF38, 37: 0x432, 43: 0x43C, 44: 0x438, 48: 0x3DC, 38: 0x3FC, 46: 0x11C0, 47: 0x120C}[i]
        volume = vetor(b, pos, reg, GLOBAL)
        if i == 12:
            conferir_estatica(b,raiz,ini,local,qtd)
        if i == 47:
            exige(pos == cab[2]+12, "Posição do volume de Buster Dive.")
            conferir_mergulho(b,raiz,ini,local,qtd,pos,janela)
        if i == 46:
            exige((raiz, ini, local, qtd) == (0xBC4, 0xBF6, 0xC58, 1) and pos == cab[2] + 12,
                  "Bloco de Megaton Punch.")
            exige(ler(b, 0xC68, "8H") == (0xCD00,0,0,0x407,116,GLOBAL,0xC52,GLOBAL),
                  "Retorno do contato de Megaton Punch.")
            for tocou in (False, True):
                for t in range(1, 16):
                    chamadas, fim = eventos(b, ini, t, tocou)
                    fluxo = ([(0xC06,0x5F)] if t == 11 else []) + [(0xC08,0x58)]
                    if t == 11:
                        fluxo.append((0xC42,0x1C))
                    if 11 <= t <= 14:
                        fluxo.extend([(0xC44,5),(0xC58,0x59),(0xC66,11)])
                        if tocou:
                            fluxo.extend([(0xC7E,28),(0xC80,0xD70)])
                    exige(chamadas == fluxo and fim == (t == 15), f"Fluxo do punho no ciclo {t}.")
            for sec, inicio, aux in [(0xC98,0xCA4,0xCF4),(0xD70,0xD7C,0xF10)]:
                exige(rotina(b, sec, inicio) == aux, "Efeito auxiliar inesperado.")
                for t in range(1,12):
                    chamadas, fim = eventos(b, aux, t)
                    exige(fim == (t == 11) and all(op in (0x31,0x33,0x34) for _,op in chamadas),
                          "Efeito auxiliar do punho não deve gerar outro contato.")
        if i == 38:
            exige((raiz, ini, local, qtd) == (0x20C, 0x23E, 0x298, 1), "Bloco de Danger Sting.")
            for tocou in (False, True):
                for t in range(1, 15):
                    chamadas, fim = eventos(b, ini, t, tocou)
                    fluxo = [0x58] if t < 10 else ([0x5F] if t == 10 else [])
                    if 10 <= t <= 13:
                        fluxo.extend([5, 0x59] + [0x1C] * tocou + [0x0B])
                    exige([op for _, op in chamadas] == fluxo and fim == (t == 14),
                          f"Fluxo de Danger Sting no ciclo {t}.")
            exige(ler(b, 0x2AA, "4H") == (0xCD0A, 20, 0, 0x1C0E), "Evento pós-contato do ferrão.")
        if i in (44, 48):
            # O homônimo 48 tem fluxo próprio e uma janela mais tardia.
            r, inicio, pos, primeiro = {44: (0x240, 0x272, 0x2D4, 11),
                                        48: (0x1E4, 0x216, 0x278, 23)}[i]
            exige((raiz, ini, local, qtd) == (r, inicio, pos, 1), f"Bloco do chute {i} diferente.")
            for tocou in (False, True):
                for t in range(1, primeiro + 5):
                    chamadas, fim = eventos(b, ini, t, tocou)
                    exige(chamadas.count((local, 0x59)) == int(primeiro <= t < primeiro + 4)
                          and fim == (t == primeiro + 4), f"Fluxo do chute {i} no ciclo {t}.")
        # O bloco 59 pode ser reavaliado até o encerramento da janela.
        flags, ponta = (20,8) if i == 12 else (reg+12,124 if i in (46,47) else 16)
        exige(ler(b, local-18, "9H") == (0x40C, reg, GLOBAL, 0x40C, flags, GLOBAL, 0x40C, ponta, GLOBAL),
              f"Argumentos de {NOMES[i]} divergentes.")
    elif i not in (1,4,5,7,9,10,11,13,14,15,16,17,18,19,20,22,23,24,32,36,40,49,50,54):
        exige(ler(b, secao+12, "H") == (0x050E,), "Não copiou a origem.")
        movimento = rotina(b, secao, secao+14)
        ativo, n, local = fase(b, movimento, contato)
        exige(n == 1 and eventos(b, movimento, 1, True)[1], "A partícula deveria parar ao tocar.")
        reg = 32 if i == 2 else 20
        volume = vetor(b, cab[2]+12, reg, GLOBAL)
        args = local - (12 if i == 2 else 18)
        exige(ler(b, args, "6H") == (0x40C, reg, GLOBAL, 0x40C, 0, GLOBAL),
              "Caixa do projétil divergente.")
    d2, _, _, inv, alcance = ler(exe, 0x8012623C - SLUS + 16*i, "ih3B")
    out = dict(id=i, nome=NOMES[i], distancia2=d2, alcance=alcance,
               invulnerabilidade=inv, origens=origens(exe, b, raiz),
               volume=volume, janela=janela, contato=ativo,
               teste="raio_xz" if i in (7,15,22) else "segmento_xz" if segmento else "alvo_direto" if i in (4,10) else "alvos_diretos" if i in (5,14,18,32,36) else "caixa_xyz",
               offset_efe=TAMANHO*i, offset_contato=local, opcode=contato)
    if i in (1,5,7,9,14,15,19,22,23,24,32,40,50):
        out.update(opcoes)
    elif i == 13:
        out.update(emissoes=qtd,preparacao=[1,15],disparo=janela[0],vetor=passo,vida=valor(b,0x84A))
    elif i == 18:
        out.update(emissoes=qtd,disparo=janela[0],vida=vida)
    elif i == 16:
        out.update(opcoes)
    elif i == 10:
        out.update(emissoes=qtd, preparacao=[1,1], disparo=janela[0])
    elif i == 54:
        out.update(emissoes=qtd, preparacao=[1,janela[0]], disparo=janela[0],
                   altura_entre_globos=valor(b,0x788), vetor=vetor(b,0xECC,28),
                   deslocamento_bits=valor(b,0xEFE))
    elif i == 36:
        out.update(emissoes=qtd,disparo=janela[1])
    elif i == 4:
        out.update(emissoes=qtd)
    elif i == 49:
        out.update(spray)
    elif not segmento:
        ini_v, reg, rot = {2: (0xB3E, 28, 0xB6E), 3: (0x18D4, 32, 0x1904), 17: (0x760, 28, 0x790), 11: (0xDAE, 40, 0xDDE),
                           20: (0x3B8, 28, 0x3E8)}[i]
        exige(ler(b, rot, "H") == (0x70E,), "Faltou a rotação do vetor.")
        bits = vetor(b, rot+2, reg, 0, 0x7404)
        exige(bits == [3]*3, "Deslocamento do vetor inesperado.")
        out.update(emissoes=qtd, vetor=vetor(b, ini_v, reg), deslocamento_bits=bits[0])
    if i == 3:
        exige(ler(b, 0x17E2, "5H") == (0x4203, 0x26, GLOBAL, 0, 0), "Curva de Red Inferno.")
        n = valor(b, 0x17D2)
        out.update(curva=list(ler(b, BASE+0x26+2, f"{n}h")),
                   lateral=[valor(b, 0x174A), valor(b, 0x1756)],
                   vertical=[valor(b, 0x1836), valor(b, 0x1842)],
                   giro_inicial=[valor(b, 0x1884), valor(b, 0x1890)],
                   giro_continuo=[valor(b, 0x18B0), valor(b, 0x18BC)])
        exige(valor(b, 0x186C) == n+1 and valor(b, 0x185C) == ativo[1]-1,
              "Curva incompatível com a vida da chama.")
    return out


def conferir_soco(jab):
    exige(jab["janela"] == jab["contato"] == [9, 14] and jab["volume"] == [110, 710, 110]
          and jab["opcode"] == 0x59 and jab["teste"] == "segmento_xz"
          and len(jab["origens"]) == 47 and [3, 0, 0, -85, -335] in jab["origens"],
          "Perfil de Sonic Jab alterado.")


def conferir_abertura():
    """Referência da partida sem comandos. Somente leitura do disco e da amostra."""
    with DISC.open("rb") as f:
        d = Disc(f)
        exe, btl, ef = d["SLUS_010.32"], d["BTL_REL.BIN"], d["ETCHI/EFEDAT.EFE"]
    conferir_motor(exe, btl)
    jab = tecnica(exe, ef, 43)
    conferir_soco(jab)
    with ((PC if (PC / "testes").is_dir() else RAIZ / "pc") / "testes/duelo-ps1-mayo00.tsv").open(encoding="utf-8") as f:
        ataques = list(csv.DictReader(f, delimiter="\t"))
    exige(len(ataques) == 20, "A amostra de MAYO00 mudou.")
    contatos = [a for a in ataques if a["tick_contato"]]
    exige(len(contatos) == 15 and all(int(a["tick_reacao"]) == int(a["tick_contato"])+1
          for a in contatos), "No duelo, a reação vem no ciclo seguinte ao contato.")
    tempos = [int(a["ate_contato"]) for a in contatos if a["tecnica"] == "43"]
    exige(tempos == [jab["janela"][0]-1]*4, "Tempo até o soco de Agumon diferente.")
    pares = []
    for acao in ataques:
        if acao["resultado"] != "interrompido":
            continue
        causas = [a for a in contatos if a["autor"] != acao["autor"]
                  and a["frame_reacao"] == acao["frame_fim_anim"] and a["resultado"] == "dano"]
        exige(len(causas) == 1, "Interrupção sem reação a dano do adversário.")
        causa = causas[0]
        idade = int(causa["tick_reacao"]) - int(acao["tick_inicio"])
        exige(idade == int(acao["ticks_anim"]), "Duração do ataque interrompido diferente.")
        pares.append((causa["nome"], acao["nome"], idade))
    esperado = [("Spit Fire","Sonic Jab",4), ("Sonic Jab","Spit Fire",4), ("Sonic Jab","Spit Fire",1)]
    exige(pares == esperado, "As interrupções de MAYO00 divergiram.")
    print("Sonic Jab no PS1. Quatro contatos após oito ciclos. Reações conferidas em 15 contatos.")
    for primeiro, segundo, idade in pares:
        print(f"{primeiro} interrompeu {segundo} após {idade} ciclo(s) da animação interrompida.")


def dados():
    with DISC.open("rb") as f:
        disco = Disc(f)
        exe, btl, ef = disco["SLUS_010.32"], disco["BTL_REL.BIN"], disco["ETCHI/EFEDAT.EFE"]
    conferir_motor(exe, btl)
    tecnicas = [tecnica(exe, ef, i) for i in ATIVOS_PC]
    esperado = {24: ([21,21],[1,25],[200,800,200]),
                7: ([7,7],[41,41],[1630,1630,1630]),
                22: ([1,1],[64,64],[2000,2000,2000]),
                50: ([21,21],[1,19],[100,700,100]),
                23: ([5,12],[9,29],[50,50,50]),
                40: ([23,23],[1,38],[80,180,80]),
                14: ([25,25],[24,24],[0,0,0]),
                32: ([11,11],[50,50],[0,0,0]),
                12: ([12,14],[12,14],[100,700,100]),
                5: ([21,21],[15,15],[0,0,0]),
                15: ([24,24],[31,35],[1000,1000,1000]),
                1: ([28,28],[1,30],[120,720,120]),
                47: ([23,33],[23,33],[110,750,110]),
                19: ([13,13],[1,20],[120,680,120]),
                9: ([24,27],[1,23],[100,700,100]),
                13: ([14,14], [2,59], [160,50,160]),
                18: ([10,10], [47,47], [0,0,0]),
                16: ([27,41], [1,19], [31,91,31]),
                10: ([21,21], [20,20], [0,0,0]),
                54: ([36,36], [1,19], [100,120,100]),
                36: ([6,21], [16,16], [0,0,0]),
                4: ([27,27], [20,20], [0,0,0]),
                20: ([20,20], [1,29], [91,691,91]),
                49: ([15,35], [1,19], [31,31,31]),
                11: ([16,16], [1,33], [180,780,180]),
                17: ([16,16], [1,10], [80,160,80]),
                46: ([11, 14], [11, 14], [104, 704, 104]),
                38: ([10, 13], [10, 13], [120, 720, 120]),
                48: ([23, 26], [23, 26], [120, 720, 120]),
                44: ([11, 14], [11, 14], [120, 720, 120]),
                37: ([6, 9], [6, 9], [120, 720, 120]),
                2: ([11, 11], [1, 41], [100, 700, 100]),
                3: ([21, 37], [1, 46], [50, 50, 50])}
    for t in tecnicas:
        if t["id"] == 43:
            conferir_soco(t)
        else:
            exige((t["janela"], t["contato"], t["volume"]) == esperado[t["id"]],
                  f"Verifique {t['nome']}.")
        if t["id"] in (2, 3):
            exige([3, 4, 4, 34, 0] in t["origens"], "Âncora de Agumon incorreta.")
            exige(t["vetor"] == [0, 0, -280] and t["emissoes"] == {2: 1, 3: 2}[t["id"]],
                  "Vetor ou número de emissões divergente.")
        # Sem inferir uma origem para espécies ausentes na tabela. Na edição
        # USA, Tankmon tem Spit Fire no catálogo, mas falta na lista EFE.
        ancorados = {o[0] for o in t["origens"]}
        utilizam = {i for i in range(177) if t["id"] in ler(exe, 0x8012CED7-SLUS+i*52, "16B")}
        if t["id"] == 44:
            exige(len(ancorados) == 53 and len(utilizam) == 40 and t["distancia2"] == 0
                  and t["alcance"] == 1, "Cadastro do chute inesperado.")
        if t["id"] == 48:
            exige(len(ancorados) == 19 and utilizam == {26, 33, 36, 75, 148}
                  and t["distancia2"] == 0 and t["alcance"] == 1, "Cadastro do chute 48 inesperado.")
        if t["id"] == 38:
            exige(len(ancorados) == 24 and len(utilizam) == 16
                  and ancorados - utilizam == {46, 86, 134, 147, 164, 167, 169, 175}
                  and t["distancia2"] == 0 and t["alcance"] == 1
                  and all(o[1:3] == [0, 0] for o in t["origens"] if o[0] in utilizam),
                  "Cadastro de Danger Sting inesperado.")
        if t["id"] == 46:
            exige(len(ancorados) == 62 and len(utilizam) == 49
                  and ancorados - utilizam == {79,100,138,144,149,154,160,161,162,165,166,170,171}
                  and t["distancia2"] == 0 and t["alcance"] == 1
                  and {o[0]: o[1] for o in t["origens"] if o[0] in utilizam and o[1]}
                  == {40: 7, 80: 13, 97: 13, 103: 13}, "Cadastro de Megaton Punch inesperado.")
        if t["id"] == 17:
            exige(len(ancorados) == 30 and len(utilizam) == 18
                  and t["distancia2"] == 490000 and t["alcance"] == 2
                  and t["emissoes"] == 1 and t["vetor"] == [0,0,-2000]
                  and {o[0]:o[1] for o in t["origens"] if o[0] in utilizam and o[1]}
                  == {6:2,100:2,130:2}, "Cadastro de Ice Statue inesperado.")
        if t["id"] == 11:
            exige(len(ancorados)==41 and len(utilizam)==26 and t["distancia2"]==160000
                  and t["alcance"]==2 and t["emissoes"]==1 and t["vetor"]==[0,0,-480]
                  and [5,4,160,-190,0] in t["origens"] and [50,0,0,-140,-260] in t["origens"],
                  "Cadastro de Megalo Spark inesperado.")
        if t["id"] == 49:
            exige(utilizam == {11,39,53,73,87,135} and ancorados - utilizam == {159,171}
                  and t["distancia2"] == 10000 and t["alcance"] == 2 and t["invulnerabilidade"] == 1
                  and t["origens"] == [[11,3,0,-45,-120],[39,14,50,50,0],[53,2,-50,14,0],
                    [73,14,50,50,0],[87,3,0,-45,-120],[135,3,0,-45,-120],
                    [159,14,50,50,0],[171,2,-50,14,0]]
                  and t["raios"] == [31,38,44,51,57,64,69,74,79,84,90,96,102,104,107,109,112,114,117],
                  "Cadastro de Odor Spray inesperado.")
        if t["id"] == 20:
            exige(ler(exe,0x8012623C-SLUS+16*20,"ih10B") == (360000,211,34,1,2,4,0,74,0,0,0,0)
                  and t["emissoes"] == 1 and t["vetor"] == [0,0,-480] and t["deslocamento_bits"] == 3
                  and t["offset_efe"] == 0x64000 and t["opcode"] == 6 and t["teste"] == "caixa_xyz"
                  and utilizam == {4,10,23,24,25,35,46,49,52,57,61,78,81,83,86,91,109,110,128,164}
                  and ancorados - utilizam == {77,93,99,108,112,134,145,146,147,155,167,170,176}
                  and [23,3,30,-100,0] in t["origens"] and [164,3,18,-58,0] in t["origens"],
                  "Cadastro de Water Blit inesperado.")
        if t["id"] == 4:
            exige(ler(exe,0x8012623C-SLUS+16*4,"ih10B") == (640000,279,44,1,2,0,2,50,4,1,0,0)
                  and t["emissoes"] == 1 and t["teste"] == "alvo_direto"
                  and t["offset_efe"] == 0x14000 and t["opcode"] == 9 and t["offset_contato"] == 0x972
                  and utilizam == {3,5,9,10,21,22,34,36,56,58,59,69,80,84,89,97,98,101,113,129,133,154,175}
                  and ancorados - utilizam == {8,42,65,71,72,103,104,105,106,132,134,143,144,156,162,174}
                  and [3,4,4,34,0] in t["origens"] and [175,10,-130,0,0] in t["origens"],
                  "Cadastro de Magma Bomb inesperado.")
        if t["id"] == 36:
            exige(ler(exe,0x8012623C-SLUS+16*36,"ih10B") == (360000,180,70,1,3,3,2,75,57,2,0,0)
                  and t["emissoes"] == 1 and t["teste"] == "alvos_diretos" and t["disparo"] == 21
                  and t["offset_efe"] == 0xB4000 and t["opcode"] == 9 and t["offset_contato"] == 0x984
                  and utilizam == {10,19,24,25,28,35,38,46,51,55,57,58,60,77,86,91,99,111,141,175}
                  and ancorados - utilizam == {79,93,134,146,147,150,155,158,164,169,173,176}
                  and [46,0,0,-170,30] in t["origens"] and [175,10,20,-80,0] in t["origens"],
                  "Cadastro de Charm Perfume inesperado.")
        if t["id"] == 54:
            exige(ler(exe,0x8012623C-SLUS+16*54,"ih10B") == (250000,122,72,1,3,6,1,50,10,2,0,0)
                  and t["emissoes"] == 5 and t["teste"] == "caixa_xyz" and t["disparo"] == 36
                  and t["offset_efe"] == 0x10E000 and t["opcode"] == 6 and t["offset_contato"] == 0xFE6
                  and t["vetor"] == [0,0,-1040] and t["deslocamento_bits"] == 3
                  and t["altura_entre_globos"] == 80 and t["preparacao"] == [1,36]
                  and utilizam == {11,39,53,73,87} and ancorados - utilizam == {135,159,171}
                  and t["origens"] == [[11,3,0,-255,-175],[39,12,35,-20,0],[53,2,133,-13,0],
                     [73,12,35,-20,0],[87,3,0,-255,-175],[135,3,0,-255,-175],
                     [159,12,35,-20,0],[171,2,133,-13,0]], "Cadastro de Rnd Spd Toss inesperado.")
        if t["id"] == 10:
            exige(ler(exe,0x8012623C-SLUS+16*10,"ih10B") == (810000,120,23,1,2,2,3,60,9,1,0,0)
                  and t["emissoes"] == 1 and t["teste"] == "alvo_direto" and t["disparo"] == 21
                  and t["offset_efe"] == 0x32000 and t["opcode"] == 9 and t["offset_contato"] == 0x16F6
                  and t["preparacao"] == [1,1]
                  and utilizam == {4,6,7,14,18,20,32,33,37,41,45,50,59,67,75,83,95,107,128,140,152}
                  and ancorados - utilizam == {74,85,90,100,130,131,138,142,153,157,161,163,168}
                  and [6,3,300,-50,50] in t["origens"] and [14,4,200,0,0] in t["origens"]
                  and all(not a[1] for a in t["origens"] if a[0] in utilizam-{6,14}),
                  "Cadastro de Electric Cloud inesperado.")
        if t["id"] == 16:
            exige(ler(exe,0x8012623C-SLUS+16*16,"ih10B") == (40000,264,40,5,2,4,3,65,10,0,0,0)
                  and t["emissoes"] == 1 and t["teste"] == "caixa_xyz" and t["vida"] == 22
                  and t["offset_efe"] == 0x50000 and t["opcode"] == 0x5B and t["offset_contato"] == 0xB5A
                  and utilizam == {4,6,10,22,23,24,26,35,37,49,52,54,57,61,64,66,72,80,93,94,
                                   100,101,103,104,105,107,110,112,130,144,172}
                  and ancorados - utilizam == {9,34,69,78,81,83,89,91,97,108,128,133,134,145,146,
                                             148,154,155,157,167,170,176}
                  and [6,3,70,-70,0] in t["origens"] and [104,12,25,10,0] in t["origens"]
                  and [172,4,90,0,0] in t["origens"], "Cadastro de Giga Freeze inesperado.")
        if t["id"] == 18:
            exige(ler(exe,0x8012623C-SLUS+16*18,"ih10B") == (360000,120,55,1,3,4,3,90,15,2,0,0)
                  and t["emissoes"] == 1 and t["teste"] == "alvos_diretos"
                  and t["disparo"] == 10 and t["vida"] == 65
                  and t["offset_efe"] == 0x5A000 and t["opcode"] == 9 and t["offset_contato"] == 0x4E2
                  and utilizam == {4,10,22,23,24,26,35,37,49,52,54,57,61,64,71,80,101,103,105,108,110,112}
                  and ancorados - utilizam == {3,69,78,81,83,91,93,97,98,128,134,144,
                                             145,146,148,155,157,167,170,172,176}
                  and len(t["origens"]) == 43 and all(o[1:] == [0,0,0,0] for o in t["origens"]),
                  "Cadastro de Winter Blast inesperado.")
        if t["id"] == 13:
            exige(ler(exe,0x8012623C-SLUS+16*13,"ih10B") == (640000,178,31,1,2,2,0,62,0,1,0,0)
                  and t["emissoes"] == 1 and t["teste"] == "caixa_xyz"
                  and t["disparo"] == 14 and t["vida"] == 60 and t["vetor"] == [0,0,128]
                  and t["offset_efe"] == 0x41000 and t["opcode"] == 6 and t["offset_contato"] == 0x8A4
                  and utilizam == {7,18,19,20,21,31,33,37,45,50,51,55,59,61,67,89,95,96,106,151}
                  and ancorados - utilizam == {34,72,75,85,112,131,140,141,142,143,153,154,157,163,168,169,173}
                  and len(t["origens"]) == 37 and [21,1,0,100,-100] in t["origens"]
                  and [55,2,330,0,0] in t["origens"] and [151,0,0,-125,0] in t["origens"],
                  "Cadastro de Wind Cutter inesperado.")
        if t["id"] == 9:
            exige(ler(exe,0x8012623C-SLUS+16*9,"ih10B") == (640000,389,50,1,2,2,0,77,0,1,0,0)
                  and t["emissoes"] == 3 and t["teste"] == "caixa_xyz"
                  and t["offset_efe"] == 0x2D000 and t["opcode"] == 6 and t["offset_contato"] == 0x1188
                  and utilizam == {5,6,7,20,21,31,33,37,42,45,50,51,55,56,59,65,67,85,95,96,102,106,151,162,169}
                  and ancorados - utilizam == {61,75,100,112,129,130,131,142,143,153,157,163,168,173,174}
                  and len(t["origens"]) == 40 and [33,2,0,0,0] in t["origens"]
                  and [6,0,1,2,3] in t["origens"] and [169,1,0,0,0] in t["origens"],
                  "Cadastro de Spinning Shot inesperado.")
        if t["id"] == 19:
            exige(ler(exe,0x8012623C-SLUS+16*19,"ih10B") == (640000,126,26,1,2,4,3,50,5,0,0,0)
                  and t["emissoes"] == 1 and t["teste"] == "caixa_xyz"
                  and t["offset_efe"] == 0x5F000 and t["opcode"] == 6 and t["offset_contato"] == 0x512
                  and utilizam == {4,10,22,23,24,35,49,52,57,61,71,72,93,94,101,104,108}
                  and ancorados - utilizam == {3,9,34,69,78,81,83,89,91,98,105,112,128,133,134,144,145,146,154,155,167,170,176}
                  and len(t["origens"]) == 40 and [22,4,70,0,20] in t["origens"]
                  and [23,0,0,-200,-250] in t["origens"] and [104,0,-130,-270,-60] in t["origens"],
                  "Cadastro de Ice Needle inesperado.")
        if t["id"] == 47:
            exige(ler(exe,0x8012623C-SLUS+16*47,"ih10B")== (360000,500,86,1,2,1,2,80,14,0,0,0)
                  and t["teste"] == "segmento_xz" and t["offset_efe"] == 0xEB000
                  and t["opcode"] == 0x59 and t["offset_contato"] == 0xC8E
                  and utilizam == {8,12,13,14,22,26,27,31,34,38,40,41,42,48,60,63,65,68,70,72,
                                   76,79,90,96,105,132,136,137,144,148,149,151,162}
                  and ancorados - utilizam == {50,89,95,138,154,158,160,161,166,168}
                  and len(t["origens"]) == 43
                  and [r for r in t["origens"] if r[1]] == [[42,4,180,0,0],[65,4,180,0,0],[162,4,180,0,0]]
                  and [22,0,0,-170,-490] in t["origens"] and [48,0,0,-140,-390] in t["origens"],
                  "Cadastro de Buster Dive inesperado.")
        if t["id"] == 24:
            exige(ler(exe,0x8012623C-SLUS+16*24,"ih10B")== (490000,226,42,1,2,5,0,53,0,1,0,0)
                  and t["teste"]=="caixa_xyz" and t["offset_efe"]==0x78000
                  and t["opcode"]==6 and t["offset_contato"]==0x696 and t["offset_ponta"]==0x77C
                  and t["emissoes"]==1 and t["disparo"]==21 and t["vida"]==35
                  and utilizam=={12,13,28,40,41,54,64,92,161}
                  and ancorados-utilizam=={6,90,100,130,136,137,150,160,172}
                  and len(t["origens"])==18 and [40,7,220,0,0] in t["origens"]
                  and [92,11,160,15,0] in t["origens"] and [161,10,270,0,0] in t["origens"],
                  "Cadastro de Power Crane inesperado.")
        if t["id"] == 7:
            exige(ler(exe,0x8012623C-SLUS+16*7,"ih10B")== (360000,400,106,1,3,0,3,86,24,2,0,0)
                  and t["teste"]=="raio_xz" and t["offset_efe"]==0x23000
                  and t["opcode"]==0x5A and t["offset_contato"]==0xDC6
                  and t["emissoes"]==1 and t["disparo"]==7 and t["vida"]==41
                  and utilizam=={5,12,21,36,47,56,59,88,113,136,174}
                  and ancorados-utilizam=={106,129,143,156,165}
                  and len(t["origens"])==16 and all(o[1:]==[0,0,0,0] for o in t["origens"]),
                  "Cadastro de Meltdown inesperado.")
        if t["id"] == 22:
            exige(ler(exe,0x8012623C-SLUS+16*22,"ih10B")== (360000,430,86,1,3,4,4,81,24,2,0,0)
                  and t["teste"]=="raio_xz" and t["offset_efe"]==0x6E000
                  and t["opcode"]==0x5A and t["offset_contato"]==0x116E
                  and t["emissoes"]==1 and t["disparo"]==1 and t["vida"]==93
                  and t["preparacao"]==[1,56] and utilizam=={23,24,35,52,61,66,108,112,115}
                  and ancorados-utilizam=={12,78,81,91,136,145,146,155,170}
                  and len(t["origens"])==18 and all(o[1:]==[1,0,0,0] for o in t["origens"]),
                  "Cadastro de Aurora Freeze inesperado.")
        if t["id"] == 50:
            exige(ler(exe,0x8012623C-SLUS+16*50,"ih10B")== (490000,122,32,1,2,6,1,40,11,0,0,0)
                  and t["teste"]=="caixa_xyz" and t["offset_efe"]==0xFA000
                  and t["opcode"]==6 and t["offset_contato"]==0x708
                  and t["emissoes"]==1 and t["disparo"]==21 and t["vida"]==20
                  and t["preparacao"]==[1,21] and utilizam=={11,39,53,87}
                  and t["origens"]==[[11,0,0,-110,0],[39,12,35,-20,0],[53,0,-42,0,-100],
                    [73,12,35,-20,0],[87,0,0,-110,0],[135,0,0,-110,0],
                    [159,12,35,-20,0],[171,0,-42,0,-100]],
                  "Cadastro de Poop Spd Toss inesperado.")
        if t["id"] == 23:
            exige(ler(exe,0x8012623C-SLUS+16*23,"ih10B")== (160000,60,14,1,2,4,4,44,46,1,0,0)
                  and t["teste"]=="caixa_xyz" and t["offset_efe"]==0x73000
                  and t["opcode"]==6 and t["offset_contato"]==0xD74
                  and t["emissoes"]==1 and t["disparo"]==12 and t["vida"]==60
                  and t["preparacao"]==[1,14] and utilizam=={10,23,24,35,46,49,56,61,81,86,91,109,110}
                  and ancorados-utilizam=={108,112,134,145,146,155,164,167,174}
                  and len(t["origens"])==22 and all(o[1:]==[0,0,0,0] for o in t["origens"]),
                  "Cadastro de Tear Drop inesperado.")
        if t["id"] == 40:
            exige(ler(exe,0x8012623C-SLUS+16*40,"ih10B")== (360000,178,56,1,3,1,0,60,0,2,0,0)
                  and t["teste"]=="caixa_xyz" and t["offset_efe"]==0xC8000
                  and t["opcode"]==6 and t["offset_contato"]==0x146A
                  and t["emissoes"]==6 and t["disparo"]==25 and t["vida"]==39
                  and utilizam=={8,12,13,14,17,26,27,34,38,40,42,47,48,50,63,65,68,79,82,88,113,132,139,154,158}
                  and ancorados-utilizam=={72,89,95,136,137,138,148,149,160,162,165,166,168}
                  and len(t["origens"])==38 and [8,0,0,0,-250] in t["origens"]
                  and [12,9,0,75,50] in t["origens"] and [154,10,50,-210,0] in t["origens"],
                  "Cadastro de Tremar inesperado.")
        if t["id"] == 14:
            exige(ler(exe,0x8012623C-SLUS+16*14,"ih10B")== (160000,225,72,1,3,2,2,87,60,3,0,0)
                  and t["teste"]=="alvos_diretos" and t["offset_efe"]==0x46000
                  and t["opcode"]==9 and t["offset_contato"]==0xE78
                  and t["emissoes"]==1 and t["disparo"]==25 and t["preparacao"]==[60,81]
                  and t["vida"]==64
                  and utilizam=={7,14,20,31,33,45,50,55,56,59,61,85,95,112,131,168,173,174}
                  and ancorados-utilizam=={75,96,138,142,151,153,163}
                  and len(t["origens"])==25 and [7,11,130,0,0] in t["origens"]
                  and [20,9,18,-135,59] in t["origens"] and [112,3,-126,0,283] in t["origens"],
                  "Cadastro de Confused Storm inesperado.")
        if t["id"] == 32:
            exige(ler(exe,0x8012623C-SLUS+16*32,"ih10B")== (360000,117,57,1,3,3,1,77,62,2,0,0)
                  and t["teste"]=="alvos_diretos" and t["offset_efe"]==0xA0000
                  and t["opcode"]==9 and t["offset_contato"]==0xA42
                  and t["emissoes"]==1 and t["disparo"]==11 and t["preparacao"]==[11,31]
                  and t["intervalo"]==10
                  and utilizam=={10,19,24,25,32,35,46,51,55,58,60,74,77,86,91,99,164,169}
                  and ancorados-utilizam=={134,141,146,147,152,155,173,175}
                  and len(t["origens"])==26 and [10,3,50,0,90] in t["origens"]
                  and [58,10,20,-80,0] in t["origens"] and [169,3,100,-25,0] in t["origens"],
                  "Cadastro de Poison Powder inesperado.")
        if t["id"] == 12:
            exige(ler(exe,0x8012623C-SLUS+16*12,"ih10B")== (0,85,15,1,1,2,3,55,15,0,0,0)
                  and t["teste"]=="segmento_xz" and t["offset_efe"]==0x3C000
                  and t["opcode"]==0x59 and t["offset_contato"]==0x790
                  and utilizam=={4,7,14,18,20,32,33,37,40,48,50,59,63,75,83,89,95,107,128,140,152}
                  and ancorados-utilizam=={34,72,74,85,131,138,142,153,154,157,160,166,168}
                  and len(t["origens"])==34 and [4,0,0,-130,-320] in t["origens"]
                  and all(osso==x==0 and y<0 and z<0 for _,osso,x,y,z in t["origens"]),
                  "Cadastro de Static Elect inesperado.")
        if t["id"] == 5:
            exige(ler(exe,0x8012623C-SLUS+16*5,"ih10B")== (360000,84,35,1,3,0,4,80,32,2,0,0)
                  and t["teste"]=="alvos_diretos" and t["offset_efe"]==0x19000
                  and t["opcode"]==9 and t["offset_contato"]==0x55A
                  and t["emissoes"]==1 and t["disparo"]==21
                  and utilizam=={3,5,7,9,12,17,21,36,45,47,56,69,84,88,98,101,133}
                  and ancorados-utilizam=={71,82,104,106,129,131,136,139,143,156,163,165,174}
                  and len(t["origens"])==30 and [3,3,105,-157,0] in t["origens"]
                  and [45,3,120,0,0] in t["origens"] and [88,4,0,80,-280] in t["origens"],
                  "Cadastro de Heat Laser inesperado.")
        if t["id"] == 15:
            exige(ler(exe,0x8012623C-SLUS+16*15,"ih10B")== (160000,366,85,1,3,2,2,73,13,2,0,0)
                  and t["teste"]=="raio_xz" and t["offset_efe"]==0x4B000
                  and t["opcode"]==0x5A and t["offset_contato"]==0x718
                  and t["emissoes"]==1 and t["disparo"]==24 and t["vida"]==38
                  and utilizam=={7,19,20,21,33,37,45,50,55,56,59,61,66,85,89,102,106,131,143}
                  and ancorados-utilizam=={34,72,75,95,112,141,142,153,154,157,163,168,173,174}
                  and len(t["origens"])==33 and all(x[1:]==[0,0,0,0] for x in t["origens"]),
                  "Cadastro de Hurricane inesperado.")
        if t["id"] == 1:
            exige(ler(exe,0x8012623C-SLUS+16,"ih10B")== (640000,444,61,1,2,0,4,75,3,0,0,0)
                  and t["teste"]=="caixa_xyz" and t["offset_efe"]==0x5000
                  and t["opcode"]==6 and t["offset_contato"]==0x108C
                  and t["emissoes"]==1 and t["preparacao"]==[1,28] and t["disparo"]==28
                  and t["vetor"]==[0,0,-688] and t["deslocamento_bits"]==3
                  and utilizam=={5,7,8,9,19,21,36,47,56,59,60,88,92,104,106,141,143}
                  and ancorados-utilizam=={42,65,76,129,131,132,133,156,162,165,174}
                  and len(t["origens"])==28 and [5,5,100,30,0] in t["origens"]
                  and [36,9,115,0,0] in t["origens"] and [56,0,0,-180,-58] in t["origens"],
                  "Cadastro de Prominence Beam inesperado.")
        faltantes = utilizam - ancorados
        exige(faltantes == ({76} if t["id"] == 2 else set()), "Verifique as origens do efeito.")
        print(f"{t['nome']} ({t['id']})   janela {t['janela']}   contato {t['contato']}   "
              f"volume {t['volume']}   {len(t['origens'])} origens")
        if faltantes:
            print("  Tankmon (76) possui Spit Fire no catálogo, sem origem no efeito do disco.")
    return dict(hz=20, tecnicas=tecnicas)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    modos = parser.add_mutually_exclusive_group()
    modos.add_argument("--abertura", action="store_true", help="Confere o duelo de MAYO00 no PS1.")
    modos.add_argument("--gerar", action="store_true", help="Grava o recurso depois das verificações.")
    args = parser.parse_args()
    if args.abertura:
        conferir_abertura()
        sys.exit(0)
    resultado = dados()
    if args.gerar:
        DESTINO.write_text(json.dumps(resultado, ensure_ascii=False, separators=(",", ":")) + "\n",
                           encoding="utf8")
    exige(json.loads(DESTINO.read_text(encoding="utf8")) == resultado,
          "O recurso diverge do disco. Confira antes de usar --gerar.")
    print(f"{len(resultado['tecnicas'])} roteiros EFE conferidos. "
          "Contadores locais a 20 Hz, antes da rolagem de acerto.")
