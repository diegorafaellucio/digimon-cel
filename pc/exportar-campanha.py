"""Extrai o início e os eventos da campanha a partir do disco local USA.
Uso: python -B pc/exportar-campanha.py. Não inicia jogo nem lê saves.

A fonte de cada linha é um deslocamento em bytes no DG.SCN. A tradução
brasileira é editorial. O jogo usa apenas a seleção compilada, não emula
o interpretador original. Referências para os opcodes (em especial
scriptIfInstruction, scriptCompareValue e SCRIPT_OP_STORE_RANDOM):
https://github.com/jype0/dw_decomp/blob/main/include/dw/script.h
https://github.com/jype0/dw_decomp/blob/main/src/main/script_interp.c
"""

import hashlib
import json
import math
import runpy
import struct
import unicodedata
from pathlib import Path
import numpy as np

PC = Path(__file__).resolve().parent
r = runpy.run_path(str(PC / "exportar-ilha.py"))
scn, head, exe, un, eventos, nomes = (
    r[k] for k in ("scn", "head", "exe", "unpack", "eventos", "names")
)
catalogo = {
    int(i): n
    for i, n in (
        a.split("|") for a in (PC / "recursos/atores/lista.txt").read_text("utf8").splitlines()
    )
}


def ativar(area):
    de, _, ate = un("3H", head, 4 * (area + 1))
    return de, un(f"{(ate-de)//2}H", head, de)


def inicio(area, evento):
    _, (op, sid, local, *_) = ativar(area)
    assert (op, local) == (251, area)
    base = un("I", scn, sid * 4)[0]
    tam = un("H", scn, base)[0]
    tabela = dict(un("2H", scn, base + i) for i in range(2, tam - 2, 4))
    return base + tabela[evento]


def fala(s, i):
    """Lê somente os códigos presentes nas falas selecionadas."""
    assert s[i] == 26
    i += 1
    texto = ""
    while s[i]:
        h = s[i]
        if h == 13:
            texto += " "
        elif h in (257, 1793):
            pass  # fim da cor, cor do cabeçalho do interlocutor
        elif (h, s[i + 1]) in ((1537, 5), (2561, 6)):
            texto += "{jogador}" if h == 1537 else "{parceiro}"
            i += 1
        elif h == 1537:
            pass  # cor de destaque do nome de um item
        else:
            texto += struct.pack("<H", h).decode("cp932")
        i += 1
    return unicodedata.normalize("NFKC", texto).replace("「", "'").replace("。", ".").strip()


def marcos():
    # Opcode 0x1f, pstat=1 (prosperidade), incremento no byte alto.
    w = np.frombuffer(scn, "<u2")
    indices = np.flatnonzero(
        (w[:-1] == 31) & (w[1:] % 256 == 1) & (w[1:] >= 257) & (w[1:] < 2048)
    )
    out = {}
    for i in indices.tolist():
        pontos = int(w[i + 1]) >> 8
        if w[i - 2] == 28 and 200 < w[i - 1] < 266:
            flags = [int(w[i - 1])]
        elif w[i + 2] == 28 and w[i + 3] in (213, 247):
            flags = [int(w[i + 3])]  # Mamemon e Monochromon, ordem inversa
        else:
            assert tuple(w[i - 4 : i - 1]) == (28, 252, 28) and w[i - 1] in (107, 108, 109)
            flags = [252]  # permutas alternativas de Mojyamon
        if pontos == 7:
            assert tuple(w[i - 6 : i]) == (28, 212, 28, 207, 28, 206)
            flags = [212, 207, 206]  # um incremento conjunto
        m = out.setdefault(
            tuple(flags),
            dict(
                flags=flags,
                pontos=pontos,
                nomes=[catalogo[f - 200] for f in flags],
                offsets=[],
            ),
        )
        assert pontos == m["pontos"]
        m["offsets"].append(i * 2)
    assert (
        len(indices) == 95 and len(out) == 48 and sum(m["pontos"] for m in out.values()) == 100
    )
    return list(out.values())


def npc(area, indice):
    b = r["get"](area)[-2]
    assert indice < un("H", b, 120)[0]
    k = 122
    for _ in range(indice):
        k += 84 + 6 * un("h", b, k + 66)[0]
    a = un("42h", b, k)
    uid, evento = a[0], a[10]
    mat = r["proj"](r["mapas"][area][2], a[3])
    u, v = 50 + a[2] / 100, 50 - a[4] / 100
    x, y = r["uv"](mat, u, v)
    theta = a[6] * math.pi / 2048
    x1, y1 = r["uv"](mat, u - math.sin(theta), v + math.cos(theta))
    out = dict(
        area=area,
        mapa=nomes[area],
        indice=indice,
        id=uid,
        evento=evento,
        p=[round(float(x), 3), round(float(y), 3)],
        ang=round(math.atan2(x1 - x, y1 - y), 5),
    )
    return out, a


def indices(s, grupo):
    return [i for i in range(len(s) - len(grupo) + 1) if s[i : i + len(grupo)] == grupo]


# As citações são preservadas pelo valor original no disco. As falas do
# treinador e cada troca de locutor continuam no mesmo ponto da cena.
EXTERIOR = """Ele chegou! Deu certo!
Um humano! Como você disse, Jiji.
Hummm...
Psiu, ele está acordando.
Hã? Onde estou?
Boas-vindas ao Mundo Digimon!
O quê?
Ai!
O que houve?
Quem são vocês?
Estes são Digimon.
Digi... o quê?
Ué? Achei que você conhecesse os Digimon.
Já sei! Isso é um sonho.
Não é um sonho.
Espere aí, você é o Tokomon! Que sonho realista.
{jogador}, isso não é um sonho, mas também não é a realidade.
Do que você está falando? Quem é você?
Eu sou Jijimon.
Não conheço nenhum Digimon com esse nome.
Existem mais Digimon do que você conhece. Este é o Mundo Digimon.
Mundo Digimon?!
Este mundo não é sonho nem realidade. É o nosso mundo.
Puxa... Parece real demais para ser um sonho.
Olhe para trás. Você vai entender.
O quê?
É o {parceiro}?
Agora lembrei! Fui sugado para dentro daquele chaveiro Digimon!
Isso mesmo.
Por que estou aqui?
Venha até minha casa. Lá eu explico.""".splitlines()

INTERIOR = """Eu trouxe você aqui para nos salvar.
Salvar vocês de quê?
Estamos na Cidade Arquivo, no centro da Ilha Arquivo.
Uma cidade? Aqui?
Bem, já foi uma cidade. Aqui viviam Digimon de todos os tipos.
Os Digimon começaram a perder o ânimo e foram embora da cidade.
Como assim?
Não sei o que causou isso. Os Digimon começaram a perder a capacidade de falar.
Alguns ainda falam, mas todos se esqueceram de que moravam aqui.
Então era isso que você queria dizer com perder o ânimo.
Se não fizermos nada, estaremos em perigo.
Mas por que eu?
Você sabe criar Digimon, certo?
Sei sim, e muito bem!
Ainda não percebeu que está falando a língua dos Digimon?
Hã? Impossível! Estou falando inglês, como sempre.
Para nós, parece a língua dos Digimon.
Isso mesmo!
Neste mundo, seu amor pelos Digimon vai lhe dar força.
Obrigado.
Foi por isso que escolhi você. Você pode reunir todos os Digimon da ilha!
O quê?
Hum?
Pode contar comigo!
Oba!
Obrigado. Você é nossa única esperança.
Por onde começo?
Leve {parceiro} com você e explore a ilha.
Descubra a causa desse perigo e faça os Digimon voltarem.
Vamos lá, {parceiro}!
Espere, ainda não terminei de falar!""".splitlines()


def abertura():
    assert eventos(218)[54] == (23, 193, 55, 254)
    for ev, sala, fim, elenco, pt in (
        (54, 238, 2280, {8: 117, 10: 30, 12: 29, 253: 0}, EXTERIOR),
        (55, 218, 2946, {5: 117, 6: 30, 253: 0}, INTERIOR),
    ):
        s = eventos(238)[ev]
        assert s[fim // 2 : fim // 2 + 2] == ((55883, 13825) if ev == 54 else (52299, 65282))
        falas = [i for i in range(1, fim // 2) if s[i] == 26 and s[i - 1] % 256 == 27]
        assert len(falas) == len(pt) == 31
        for i, t in zip(falas, pt):
            ator = s[i - 1] >> 8
            if ator != 253:
                assert npc(sala, ator - 5)[0]["id"] == elenco[ator]
            orig = fala(s, i)
            for marca in ("{jogador}", "{parceiro}"):
                assert orig.count(marca) == t.count(marca)
            yield dict(
                ator=elenco[ator],
                casa=ev == 55,
                texto=t,
                original=orig,
                offset=inicio(238, ev) + 2 * i,
            )


# Trechos pós-vitória ou de aceite nas conversas. Os números são
# deslocamentos relativos em bytes dentro de cada evento do disco.
TRADUCAO = {
    17: (
        28,
        738,
        """!!!
É incrível que tenham conseguido atravessar a floresta!
Sou Centarumon. Desculpem pelo que fiz.
Eu não testei vocês por diversão. Quero trabalhar com vocês.
Podem seguir em frente. Vou esperar vocês na cidade.
Centarumon entrou para a cidade!
{parceiro}, acho que estamos ficando famosos!
Vamos continuar assim!
Errou!""",
    ),
    233: (
        694,
        1330,
        """Trouxe alguma coisa para cuidar do ferimento?
Só um instante. Deixe-me ver...
Minha asa está doendo!
O que aconteceu?
Machuquei a asa. Tem alguma coisa para tratar o ferimento?
Parece grave. Espere um pouco. O que eu faço?
Não tenho nada agora.
Ah, não. Isto não vai servir!
Está bem melhor. Obrigado.
Já consegue voar?
Acho que não consigo voar muito longe.
Tem uma clínica na cidade. Vá até lá. Não fica longe daqui.
Já ouvi falar da cidade. É maior do que eu pensava.
Vá descansar na cidade.
Obrigado. Quem sabe um dia eu possa ajudar vocês.
Unimon entrou para a cidade!
Vou trazer algo para tratar seu ferimento. Espere por mim.
Obrigado. Por favor, volte logo!""",
    ),
    14: (
        2284,
        2948,
        """Ah, não! Se eu não fizer nada, vai secar...
Tomara que chova...
Olha só! Está brotando.
Mexeu um pouco. Será que é a planta misteriosa de que todos falam?
Está murchando. Se eu não fizer nada, vai morrer.
Vai usar algum item?
Sim / Não
Não tenho nada agora.
Nada do que tenho serve.
Isso não vai funcionar...
He, he, he.
Ei, eu sou Vegiemon!
O quê? Um Digimon planta?
A propósito, você gosta de legumes?
Por que está me perguntando sobre legumes? Bem...
Gosto / Não gosto
Quer saber? Mudei de ideia.
Quem gosta de legumes só pode ser gente boa.
Não, não! Legumes são bons!
? ? ?
Pronto, decidi. Vou com você!
Que sujeito insistente... Ei, espere!
Então não vou! Tchau!
Decida-se!
O que quer que eu faça?
Que tal vir para a cidade nos ajudar?
Está bem, parece uma boa ideia. Já passei tempo demais aqui.
Vegiemon entrou para a cidade!""",
    ),
    168: (
        770,
        1104,
        """Achei você!
Ah, não! Ele está vindo direto na nossa direção!
Finalmente nos encontramos! Sou Greymon. Vamos acertar as contas!
O quê?!
Vim atrás dos rumores sobre você. Quero lutar!
Se eu ganhar, quero a placa desta rua!
Não tem placa nenhuma.
Não importa, vamos lutar mesmo assim!
Vocês são bons! Mas, para atingir seu objetivo, ainda são amadores.
Hummm...
Vou ficar e treinar vocês. Vão melhorar bastante!
Greymon entrou para a cidade!""",
    ),
    9: (
        952,
        1604,
        """Espere!
Eu me chamo Ninjamon!
Você é {jogador}? E você deve ser {parceiro}!
A fama de vocês chegou até a Vila Ninja. Aceitem meu desafio!
Claro / Outra hora
Ha, é o que você pensa!
Você é tão forte quanto dizem. Por favor, deixe que eu seja seu discípulo!
Discípulo? Bem, não faço isso. Mas você pode nos ajudar a construir uma cidade.
Está bem. Esse também é um bom treino. Vou me esforçar.
Ninjamon entrou para a cidade!""",
    ),
    95: (
        1302,
        1756,
        """Se quer passar, precisa aceitar meu desafio.
Baixei a guarda, mas dois contra um não é justo.
Pode ser / Saiba perder
Ninguém me vence numa luta justa.
Vamos lutar de igual para igual. Volte amanhã às quatro da tarde. Só os Digimon vão lutar.
Está bem / Não, obrigado
Combinado, então. Até amanhã!
Você voltou, que bom. Hoje vamos lutar de igual para igual!
Você se atrasou, mas tive tempo de cuidar do meu ferimento. Agora vamos lá.
Vou só assistir. Podem começar!
Vai, {parceiro}!
Você é bom! Quem é você?
Estamos explorando a ilha e tentando salvá-la do perigo.
O quê?
O treinador se esforça para convencê-lo!
Vou ajudar. Mas primeiro quero conhecer essa cidade.
Garurumon entrou para a cidade!""",
    ),
    5: (
        170,
        844,
        """Ah, é você! A ponte foi consertada.
Soube que você está construindo uma cidade.
Tenho um pedido. Quero que me ajude, assim como ajudei você.
?
Construir uma cidade significa salvar esta ilha. Todos serão salvos.
Isso quer dizer que você vai para a cidade?
Sim. Vou para a sua cidade.
Coelamon entrou para a cidade!
Ei, você é humano?
Sou Coelamon, o Digimon peixe. Veio me ver?
Sim, procuramos por toda parte / Agora que você mencionou...
Ha, ha, foi mesmo?
Já sei o que você quer.
A ponte rio acima está quebrada e você quer atravessar, certo?
Entendi. Está bem, vou ajudar.
Ah, você voltou.
Agora, pisem nas nossas cabeças. Não se preocupem.
Está bem, lá vamos nós!
Este mundo precisa de mais trabalho em equipe. Até a próxima.""",
    ),
    73: (
        358,
        994,
        """Talvez seja melhor esperar aqui.
Esperar / Ir embora
Certo, {parceiro}, espante Biyomon!
Ele foi para o lugar errado!
A emboscada deu certo!
Socorro!
Calma. Não somos os vilões aqui.
Você é o famoso sequestrador de Digimon?
Acho que todos entenderam errado.
O treinador tentou explicar tudo.
Entendi. Foi um engano meu.
Vou para a cidade.
Biyomon entrou para a cidade!""",
    ),
    109: (
        176,
        802,
        """Nossa!
...? ...!
O quê? Agora?! Está bem, vamos lutar!
Perdi. Droga!
Eu devia convidá-lo para a cidade.
Ah, com licença...
Você poderia... vir para a cidade...?
O quê? A cidade?!
Aquele... lugar velho?
Bem...
Ah...
Hummm...
Está bem. Eu sou Agumon. Prazer em conhecer você.
Agumon entrou para a cidade!
Legal! Vale a pena tentar. Vou continuar convidando!""",
    ),
    2: (
        352,
        714,
        """...
Uma flor.
Eu sou uma flor.
Eu disse que sou uma flor! Não está ouvindo?!
Odeio brigar.
Nesse caso, venha para a cidade.
Lá é tranquilo.
A cidade?
Parece divertido. Sou Palmon. Vou ser muito útil!
Palmon entrou para a cidade!""",
    ),
    1: (
        464,
        866,
        """Estou com fome.
Dar comida / Não dar comida
Não tenho comida agora.
Ops, não posso dar isso a você.
Que delícia...
Vamos lutar!
Isso não é bom. O que eu faço?
Venha trabalhar na cidade para pagar o que comeu!
Está bem, eu vou. Sou Kunemon, um Digimon inseto. Prazer em conhecer você.
Kunemon entrou para a cidade!
Traga um pouco da próxima vez.""",
    ),
    120: (
        70,
        810,
        """...!
Não, eu não quero! Eu não quero lutar!
Se não quer lutar, então fuja.
Que pena.
Não entendo você.
Quer saber? Por que não vem para a nossa cidade? É melhor que se esconder aqui.
Hã, cidade?
Não vamos obrigar você.
Agora fiquei com vontade. Está bem, eu vou!
Gabumon entrou para a cidade!
Que sujeito estranho.""",
    ),
    15: (
        2,
        822,
        """Gruun.
Gruun.ru.ru...
Algo voltou à vida!
?
Eu morava na cidade. Você tem o cheiro de lá.
Puxa!
Que medo. Saí da cidade e perdi a memória.
Mas agora, graças a você, me lembro de tudo.
Vou voltar para a cidade, tudo bem?
Claro. Tenho certeza de que a cidade está mais animada do que antes.
É mesmo? Está bem! Vou dar o meu melhor!
Betamon entrou para a cidade!""",
    ),
    71: (
        358,
        868,
        """Ha, ha! Se encostar em mim, vai levar um choque!
Você não quer ficar aqui?
Uau, incrível! Ele tem coragem.
Você vai longe! Está bem, vou ajudar.
Que tal usar sua eletricidade para ajudar a cidade?
Cidade? O que é isso? Parece familiar, mas...
Vou ajudar. Sou Elecmon, prazer em conhecer você.
Elecmon entrou para a cidade!""",
    ),
    72: (
        428,
        1058,
        """Vou derrubar você!
Vamos de novo?
Sim / Não
Só mais um pouco... Vamos, mais uma vez!
Sim / Não
Não consigo vencer!
Por que quer vencer?
O que eu devia fazer?
O que quer dizer? Não tem nada para fazer?
Tenho muito tempo.
Se tem tempo de sobra, venha para a cidade. Tem Digimon de todos os tipos por lá.
Parece ótimo. Eu vou. Meu nome é Patamon. Até mais!
Patamon entrou para a cidade!
Assim não tem graça!""",
    ),
    117: (
        82,
        1456,
        """Ei, você!
Hum, você é mesmo incrível! Foi muito bem para uma hora tão cedo.
Ei, não venha fingir que isso não é com você!
Eu sei! Sei do que está falando.
Soube que você está se esforçando pela ilha, reunindo os Digimon.
Então você sabe. Por que não me ajuda?
E é para fazer o quê, onde?
Ah, você não entende mesmo! É para trabalhar na cidade, lembra?!
Bem, como dizem... passarinho que acorda cedo pega o inseto.
Isso não tem nada a ver! E, para começar, é uma minhoca, não um inseto!
Só estou brincando. Bem, a gente se vê na cidade...
Kokatorimon entrou para a cidade!
Será que dá para confiar nele? Não sei...""",
    ),
    35: (
        362,
        558,
        """Bakke-bakke?
Parece que ele está perguntando alguma coisa.
?...Sim / ?...Não
Bakke! Bakke bakke?
Sim / Não
Bakkeee... bakke bakke?
Sim / Não
Bakke bakke! Bakkeee bakke bakkeee!
Bakemon entrou para a cidade!
Acho que deu certo.
Será que deixei ele bravo?""",
    ),
    165: (
        22,
        264,
        """Ei, vocês são daquela... como é mesmo o nome... cidade?
Só entre nós, estou um pouco interessado.
Um dia vou visitar vocês lá.
Ei, vocês conhecem a técnica especial da tribo Sukamon?
A gente absorve o cocô do chão e o transforma em energia!""",
    ),
    12: (
        470,
        622,
        """Ei, é você quem está construindo uma cidade?
Sim.
Ah, você deu muita sorte de me encontrar.
Não parece, mas sou um Digimon de nível Ultimate. Se me vencer, vou ajudar.
Está bem, eu aceito / Não, obrigado
Puxa, perdi! Bem, vejo você na cidade.
Piximon entrou para a cidade!
Ah, que covarde! Até a próxima!""",
    ),
    19: (
        190,
        630,
        """Vamos lutar? Está com medo?!
Vamos lutar / Espere um pouco
Ah, não! Perdi!
Ele era bem forte.
Você é legal. Sou Mamemon. Vou com você.
Vai com a gente? Que tal ir para a cidade?
Está bem. Vou para lá.
Mamemon entrou para a cidade!
Volte quando estiver mais forte.""",
    ),
    153: (
        416,
        638,
        """Quem é você?
Sou MetalMamemon, invicto em 99 batalhas! Você será a centésima!
Não acredito que alguém como {jogador} fosse fugir.
Vamos lutar / Desculpe, até mais
Você é melhor do que eu pensava.
Você é um rival à altura!
Um dia vou vencer você!
MetalMamemon entrou para a cidade!
Sabia que ia amarelar. Vamos nos encontrar quando tiver mais coragem.""",
    ),
}


escavacao = runpy.run_path(str(PC / "escavacao.py"))
TRADUCAO.update(escavacao["TEXTOS"])
fatorial = runpy.run_path(str(PC / "fatorial.py"))
TRADUCAO.update(fatorial["TEXTOS"])
canion = runpy.run_path(str(PC / "canion.py"))
TRADUCAO.update(canion["TEXTOS"])
savana = runpy.run_path(str(PC / "savana.py"))
TRADUCAO.update(savana["TEXTOS"])
bosque=runpy.run_path(str(PC / "bosque.py"))
TRADUCAO.update(bosque["TEXTOS"])
inverno=runpy.run_path(str(PC / "inverno.py"))
TRADUCAO.update(inverno["TEXTOS"])
lago=runpy.run_path(str(PC / "lago.py"))
TRADUCAO.update(lago["TEXTOS"])
brinquedos=runpy.run_path(str(PC / "brinquedos.py"))
TRADUCAO.update(brinquedos["TEXTOS"])
balcao = runpy.run_path(str(PC / "balcao.py"))
mansao = runpy.run_path(str(PC / "mansao.py"))


def falas(n, s, base):
    a, b, texto = TRADUCAO[n["area"]]
    # No último evento de cada seção, o índice pode apontar para o fim
    # do setor inteiro. Parar antes da próxima tabela (fim 0xfe, 0xff).
    fim = next((i + 1 for i in range(len(s) - 1) if s[i : i + 2] == (254, 255)), len(s))
    offsets = [
        i
        for i in range(fim)
        if s[i] == 26
        and s[i + 1] & 255 in range(0x81, 0x89)
        or s[i : i + 2] in ((26, 1793), (26, 1537), (26, 2561))
    ]
    assert a // 2 in offsets and b // 2 in offsets
    assert len(offsets) == len(texto.splitlines()), (n["area"], offsets)
    ator = None
    for i, t in zip(offsets, texto.splitlines()):
        # Os menus de resposta têm os offsets de cada opção seguidos pela
        # lista de textos. São sempre apresentados pelo treinador.
        if i >= 4 and s[i - 3] == 528:
            ator = 0
        elif s[i - 1] % 256 == 27:
            codigo = s[i - 1] >> 8
            ator = {253: 0, 255: 255}.get(codigo, n["id"])
        assert ator is not None
        original = fala(s, i)
        if base + i * 2 == 98914:
            # TUNN02. Um zero isolado antes de "?nt" interrompe a primeira
            # linha. SLUS 80101CB0 termina a caixa só após 000D 0000.
            assert s[i+40:i+45] == (0, 0x4881, 0x8E82, 0x9482, 13)
            original += " " + fala((26,) + s[i+45:], 0)
        yield dict(
            offset=base + i * 2, ator=ator, original=original, texto=t, final=a <= i * 2 <= b
        )


# Área, registro, espécie da variante e bloqueio do grupo comum de inimigos.
REGRAS = [
    (109, 2, 3, True),
    (2, 2, 46, True),
    (1, 1, 32, False),
    (120, 0, 17, True),
    (15, 0, 4, False),
    (71, 0, 18, True),
    (72, 0, 31, True),
    (117, 0, 50, True),
    (35, 0, 37, False),
    (165, 2, 39, False),
    (12, 0, 55, False),
    (19, 0, 13, True),
    (153, 4, 27, True),
    (168, 4, 5, False),
    (9, 1, 58, False),
    (95, 0, 22, True),
    (5, 0, 49, False),
    (73, 0, 45, True),
    (14, 1, 25, False),
    (17, 0, 36, False),
    (233, 0, 33, False),
    (31, 0, 9, True),
    (32, 0, 38, False),
    (157, 0, 40, False),
    (159, 0, 41, False),
    (220, 1, 11, False),
    (25, 3, 34, True),
    (127, 0, 35, False),
    (142, 0, 24, False),
    (129, 0, 21, False),
    (3, 0, 42, False),
    (78, 0, 48, False),
    (82, 1, 8, False),
    (234, 0, 28, False),
    (97, 0, 20, False),
    (137, 0, 23, False),
    (133, 0, 52, False),
    (6,0,10,False), (107,0,19,False), (108,0,51,False),
    (146,0,14,False),
    (49, 0, 47, False),
    (67, 0, 26, False),
]


def ponto(area, x, z):
    u, v = r["uv"](r["terrenos"][area].hom, 50 + x / 100, 50 - z / 100)
    return [round(float(u), 3), round(float(v), 3)]


def script_externo(secao, evento):
    base, limite = un("2I", scn, secao * 4)
    tam = un("H", scn, base)[0]
    tabela = dict(un("2H", scn, base + i) for i in range(2, tam - 2, 4))
    base += tabela[evento]
    return base, un(f"{(limite-base)//2}H", scn, base)


def verificar_evento(n, s, h):
    """Confere os predicados do roteiro USA antes de gerar o arquivo."""
    area = n["area"]
    if area == 17:
        # Os três corredores usam o mesmo marcador de prosperidade. A ficha
        # de encontro contém a conversa do corredor esquerdo (evento 68).
        entrada = eventos(17)[51]
        assert indices(entrada, (36, 622)) and indices(entrada, (28, 137))
        assert indices(eventos(17)[10], (25, 32, 6, 1, 24, 924))
        n["corredores"] = []
        for i in range(3):
            assert indices(entrada, (30, 116 + 256 * i, 87, 38 + i))
            ev = eventos(17)[68 + i]
            assert ev[:10] == (25, 0, 236, 24, ev[4], 25, 254, 25, 8, 116 + 256 * i)
            assert indices(ev, (40007, i)) and indices(ev, (28, 236, 31, 513))
            assert indices(ev, (20299, 65280, 254)) and ev[-3:] == (4427, 65280, 254)
            ator = npc(17, i)[0]
            assert ator["id"] == 156
            n["corredores"].append(dict(celula=68 + i, inicio=inicio(17, 68 + i), p=ator["p"]))
        for ev, pos, ator, texto in [
            (51, 172, 255, "Alerta de invasão!"),
            (51, 212, 255, "Alerta de invasão!"),
            (51, 252, 255, "Vou atirar!"),
            (10, 86, 0, "Você está bem, {parceiro}?!"),
            (10, 134, 0, "Vamos voltar."),
            (10, 194, 0, "Ah, não! Preciso reanimar {parceiro}."),
        ]:
            n["falas"].append(dict(offset=inicio(17, ev) + pos, ator=ator, texto=texto,
                                   original=fala(eventos(17)[ev], pos // 2), final=False))
    elif area == 31:
        assert indices(s, (28, 209, 31, 513)) and indices(s, (28, 230))
        assert len(indices(s, (39, 103, 1, 102))) == 2  # uma revanche alternativa
    elif area == 32:
        assert indices(s, (28, 353, 30, 30)) and indices(s, (25, 0, 353, 138, 798))
        assert indices(s, (28, 238, 31, 513))
    elif area == 233:
        # 53 vem da primeira conversa na clínica, não da adesão de Centarumon.
        assert indices(h, (25, 1, 233, 128, 53, 24, 13404, 25, 39238, 39239, 0))
        assert s[:7] == (28, 44, 25, 0, 229, 24, 326)
        assert indices(s, (28, 3, 100, 25, 0, 3, 24, 694))
        aceitos = []
        for desvio in [724, 758]:
            i = indices(s, (24, desvio, 25, 3172, 22, 816))[0]
            assert s[i-9] == 25 and all(v % 256 == 254 for v in s[i-7:i:2])
            assert s[i-8:i:2] == (8, 72, 72, 72)
            aceitos.extend(v >> 8 for v in s[i-7:i:2])
        assert aceitos == [0, 1, 2, 3, 7, 9, 13, 14]
        assert indices(s, (28, 233, 31, 513)) and indices(s, (28, 229, 22, 1712))
        n.update(itens=aceitos, requisito=53, retomada=229)
    elif area == 168:
        # O jogador retorna à mesma rua. No disco é a variante de TWNA01
        # com o banco aberto. A malha PC mantém a grade de TWNA01.
        i, portao = script_externo(210, 51)
        assert indices(eventos(218)[5], (25, 0, 203, 24, 2000, 25, 23, 210, 51))
        assert indices(portao, (25, 1, 87, 129, 205, 138, 3841, 24, 162, 25, 28, 87))
        iniciantes = [w >> 8 for w in portao[:61] if w % 256 == 103]
        assert iniciantes == [i + j for i in (1, 15, 29, 43) for j in range(4)]
        assert s[:5] == (25, 0, 87, 129, 205) and indices(s, (33095, 4))
        assert indices(s, (2382, 432, 63300, 0))
        n.update(
            area=204,
            p=ponto(204, 432, 63300 - 65536),
            ang=round(math.pi, 5),
            requisito=i,
            origem_mapa=area,
            ponto_entrada=ponto(204, 256, -3385),
        )
    elif area == 95:
        assert indices(h, (25, 0, 195, 138, 3947, 141, 4459, 129, 222, 138, 285))
        assert indices(h, (25, 0, 195, 138, 4459, 129, 222, 138, 285))
        assert indices(s, (28, 195, 7461)) and indices(s, (28, 2, 28, 1))
        _, rev = npc(95, 5)
        assert rev[11] == 4200 and rev[13] == 2100
        n["pv_revanche"] = rev[13]
    elif area == 9:
        assert indices(s, (25, 0, 206, 64, 211, 64, 252, 64, 213)) and indices(s, (44871, 257))
        assert indices(s, (528, 1170, 1106)) and indices(s, (22, 1170, 28, 1))
    elif area == 5:
        assert s[:4] == (25, 0, 185, 129)
        assert indices(s, (25, 10, 3947, 139, 4971, 129, 249))
        assert indices(s, (28, 96)) and indices(s, (3147, 65284))
        assert indices(eventos(11)[53], (28, 185))
        n["ponte"] = inicio(11, 53)
    elif area == 73:
        # A primeira fuga é fixa. A partir da segunda, o script sorteia
        # um dos quatro cantos, repetindo se escolheu o mesmo de antes.
        e = eventos(73)[5]
        assert indices(e, (1358, 65296, 64460, 1))
        assert indices(e, (36, 878)) and indices(e, (31, 367, 30, 368))
        assert indices(e, (30, 623, 28, 191, 28, 192, 28, 193, 28, 194))
        n["fuga"] = ponto(73, -240, -1076)
        n["cantos"] = []
        for i in range(4):
            seq = eventos(73)[51 + i]
            assert seq[:10] == (25, 10, 623, 137, 112 + i * 256, 129, 191 + i, 129, 245, 24)
            assert eventos(73)[61 + i][:3] == (29, 191 + i, 254)
            j = indices(e, (25, 8, 110 + 256 * i, 137, 112 + 256 * i))[-1]
            assert e[j + 8] == 1358
            x, z = struct.unpack("<hh", struct.pack("<HH", *e[j + 9 : j + 11]))
            n["cantos"].append(ponto(73, x, z))
        n["perseguicao"] = [
            dict(offset=inicio(73, 5) + pos, original=fala(e, pos // 2))
            for pos in [14, 60, 92, 202, 294, 322, 360, 394, 476, 568, 660, 752]
        ]


def encontro(area, k, especie, exclusivo):
    if area == 67:
        return mansao["encontro"](globals())
    if area == 49:
        return balcao["encontro"](globals())
    n, a = npc(area, k)
    flag = 200 + especie
    if area in (31, 32):
        n["evento"] = 51 if area == 31 else 52
    if area==6:
        n["evento"]=82
    if area==234:
        n["evento"]=51
    if area in (3,25,78,129,142):
        n["evento"]=6 if area==142 else 51
    if area in (5, 9, 14, 17, 73, 168):
        n["evento"] = {5: 51, 9: 51, 14: 51, 17: 68, 73: 54, 168: 57}[area]
    s = eventos(area)[n["evento"]]
    if area == 168:
        s = s[:585]  # o evento seguinte é o de Airdramon
    base = inicio(area, n["evento"])
    de, h = ativar(area)
    if area==6:
        mostra=None
        assert indices(s,(28,210,31,513,40,371))
    elif area==146:
        mostra=None
        assert indices(s,(28,214,31,769))
    elif area==97:
        mostra=None
        assert indices(s,(28,220,31,513)) and indices(eventos(97)[52],(25,0,322,128,220))
    elif area in (129,142,234):
        mostra=None
        assert indices(h,(70+256*a[0],))
    elif area in (168, 9, 5, 14, 17):
        mostra = next(
            i for i, w in enumerate(s[:-1]) if w == 71 + 256 * a[0] and s[i + 1] % 256 == k
        )
        n["ativacao_evento"] = base + mostra * 2
        mostra = None
    else:
        mostra = next(
            i for i, w in enumerate(h[:-1]) if w == 71 + 256 * a[0] and h[i + 1] % 256 == k
        )
        assert flag in h[:mostra] or especie in (39, 22, 40, 52)
    if especie == 50:
        assert (25, 10, 1131, 139, 1643, 129, 250) == h[9:16]
    if especie in (13, 27, 55):
        t = 110 if especie == 27 else 100
        assert indices(h, (36, 99 * 256 + t, 25, 11, 2 * 256 + t))
    if especie == 46:
        assert s[2:4] == (24 + 256 * 32, 4) and len(indices(s[:155], (31, 288))) == 3
    if especie == 18:
        assert s[:2] == (24 + 256 * 33, 3)
    if especie == 32:
        assert indices(s, (25, 8, 38 * 256 + 254))
    if especie == 37:
        assert [(s[i + 1], s[i + 2]) for i, v in enumerate(s) if v == 528] == [
            (666, 1112),
            (750, 1112),
            (1112, 848),
        ]
    m = next(m for m in MARCOS if m["flags"] == [flag])
    pos = min(v for v in m["offsets"] if base <= v < base + len(s) * 2)
    trecho = s[: (pos - base) // 2 + 4]
    assert indices(trecho, (28, flag))
    batalhas = indices(trecho, (39, 103, 1, 102))
    n.update(
        especie=especie,
        nome=catalogo[especie],
        flag=flag,
        pontos=m["pontos"],
        exclusivo=exclusivo,
        vitorias=len(batalhas),
        maphead=de + 2 * mostra if mostra is not None else de,
        inicio=base,
        prosperidade=pos,
        batalhas=[base + 2 * b for b in batalhas],
        falas=list(falas(n, s, base)),
    )
    verificar_evento(n, s, h)
    if area==82:
        for i in [10,11,13,16,19,25]:n["falas"][i]["ator"]=124
    if area==142:
        for f in n["falas"]:
            i=(f["offset"]-base)//2
            if s[i-1]==1563:
                f["ator"]=154
    if area == 220 and especie == 11:
        # O treinador convida Numemon. O gesto 19 e a espera vêm após FD1B.
        i = (n["falas"][12]["offset"] - base) // 2
        assert s[i-5:i] == (0xFD1B, 0x56, 0x13FD, 0x67, 15)
        n["falas"][12]["ator"] = 0
    if especie == 41:
        # A vitória em FACT08B só deixará Giromon disponível depois do conserto.
        luta = eventos(160)[51]
        assert indices(luta, (28, 344)) and npc(160, 0)[1][11:30] == a[11:30]
        batalhas = indices(luta, (39, 103, 1, 102))
        n.update(vitorias=len(batalhas), batalhas=[inicio(160,51)+2*b for b in batalhas])
    if batalhas:
        tabela = un("16B", exe, 0x9CEB4 + 52 * a[0] + 35)
        golpes = [255 if g == 255 else tabela[g - 46] for g in a[22:26]]
        assert all(g == 255 or g < 121 for g in golpes)
        n.update(
            ficha=dict(
                pv=a[11],
                pm=a[12],
                atq=a[15],
                vel=a[17],
                int=a[18],
                bits=a[19],
                golpes=golpes,
                pesos=a[26:30],
                **{"def": a[16]},
            )
        )
    return n


# Ramo de Jijimon chamado pela casa quando Agumon já chegou. A ordem
# aqui é validada contra os predicados de SCN, inclusive a flag de
# "já contei". Sukamon não tem anúncio correspondente na seção 221.
NOTICIAS = [
    (
        36,
        (662, 772),
        (
            "Centarumon chegou e pretende abrir uma clínica.",
            "Chega de se preocupar com doenças e ferimentos!",
        ),
    ),
    (
        33,
        (3394, 3512),
        (
            "Unimon veio para cá dizendo que quer ajudar no comércio.",
            "Gosto dessa atitude!",
        ),
    ),
    (
        3,
        (18, 56, 178),
        (
            "Você conseguiu!",
            "Agumon veio para a cidade. Ele abriu um negócio por ali.",
            "Tomara que mais Digimon sigam o exemplo dele!",
        ),
    ),
    (
        46,
        (288, 400),
        ("Palmon chegou e quer ampliar a horta de carne.", "Assim teremos carne de sobra!"),
    ),
    (
        32,
        (488, 578),
        ("Kunemon veio para cá e quer comer grama.", "Espero que ele coma as ervas daninhas!"),
    ),
    (
        4,
        (1068, 1180),
        (
            "Betamon veio para cá e disse que gostaria de abrir uma loja.",
            "A cidade vai prosperar!",
        ),
    ),
    (37, (1256, 1376), ("Bakemon chegou e disse algo que eu não entendi.", "Bem, tudo bem.")),
    (
        18,
        (2766, 2874),
        (
            "Elecmon chegou e vai ligar a eletricidade.",
            "Espero que a cidade fique bem iluminada.",
        ),
    ),
    (
        50,
        (2960, 3076),
        (
            "Kokatorimon chegou e falou em fazer uma estátua.",
            "Um lugar onde se pode descansar.",
        ),
    ),
    (
        31,
        (3590, 3692),
        ("Patamon chegou perguntando por trabalhos interessantes.", "Sugeri a loja de itens."),
    ),
    (
        17,
        (4758, 4904),
        (
            "Gabumon chegou, preocupado com o que poderia fazer.",
            "Sugeri que escolhesse um trabalho de grande porte.",
        ),
    ),
    (
        13,
        (5608, 5726),
        (
            "Mamemon chegou e falou em vender itens preciosos.",
            "O que será que ele entende por preciosos?",
        ),
    ),
    (
        55,
        (6964, 7102),
        ("Piximon chegou e perguntou se eu queria um item secreto.", "Esse me preocupa."),
    ),
    (
        27,
        (7334, 7490),
        (
            "MetalMamemon chegou perguntando se havia algum trabalho em que pudesse competir com você.",
            "Ele tem espírito competitivo!",
        ),
    ),
]


NOTICIAS.extend(
    [
        (
            25,
            (1450, 1574),
            (
                "Vegiemon chegou e quer ampliar ainda mais a horta de carne.",
                "Não precisamos mais nos preocupar com comida.",
            ),
        ),
        (
            49,
            (890, 992),
            ("Coelamon veio para cá e quer abrir uma loja.", "A cidade vai prosperar!"),
        ),
        (
            22,
            (2224, 2322),
            ("Garurumon chegou e disse que sabe cozinhar.", "Ele tem bastante talento."),
        ),
        (
            45,
            (3772, 3888),
            ("Biyomon chegou e me pediu uma sugestão de trabalho.", "Sugeri a loja de itens."),
        ),
        (
            5,
            (3968, 4070),
            ("Greymon veio falar sobre construir uma arena.", "Faço questão de ver isso."),
        ),
        (
            58,
            (5012, 5108),
            ("Ninjamon veio falar sobre treinamento.", "É bom ver quem se esforça."),
        ),
    ]
)
NOTICIAS.extend(escavacao["AVISOS"])
NOTICIAS.extend(fatorial["AVISOS"])
NOTICIAS.extend(canion["AVISOS"])
NOTICIAS.extend(savana["AVISOS"])
NOTICIAS.extend(bosque["AVISOS"])
NOTICIAS.extend(inverno["AVISOS"])
NOTICIAS.extend(lago["AVISOS"])
NOTICIAS.extend(brinquedos["AVISOS"])
NOTICIAS.extend(balcao["AVISOS"])
NOTICIAS.append((53, (7920, 7980), ("Nanimon chegou e logo foi embora.", "Onde será que ele está?")))
NOTICIAS.append((57, (4160, 4286), ("Penguinmon quer montar uma pista de curling na cidade.", "Agora temos um pouco de tudo.")))
NOTICIAS.sort(key=lambda x: x[1][0])


def noticias():
    base, limite = un("2I", scn, 221 * 4)
    tam = un("H", scn, base)[0]
    tabela = dict(un("2H", scn, base + i) for i in range(2, tam - 2, 4))
    base += tabela[5]
    s = un(f"{(limite-base)//2}H", scn, base)
    ultimo = -1
    for especie, loc, pt in NOTICIAS:
        i = indices(s, (25, 0, 200 + especie, 129))[0]
        flag = s[i + 4]
        assert i > ultimo and i + 9 == loc[0] // 2 and len(pt) == len(loc)
        assert indices(s[i : i + 300], (28, flag, 254))
        ultimo = i
        yield dict(
            especie=especie,
            flag=flag,
            textos=pt,
            offsets=[base + j for j in loc],
            originais=[fala(s, j // 2) for j in loc],
        )


def cidade():
    # Após o recrutamento, a arte da horta e a presença de Palmon vêm da
    # variante TWNA03. A versão PC compartilha o piso de TWNA01.
    for area, k in [(169, 6), (170, 6), (180, 0), (180, 2), (180, 3), (180, 5)]:
        n = npc(area, k)[0]
        if area == 169:
            assert n["id"] == 164 and eventos(169)[11][:3] == (23, 207, 11)
            n["area"] = 204
        elif area == 170:
            assert n["id"] == 147 and eventos(170)[11][:3] == (23, 207, 11)
            n["area"] = 204
        yield n


def horta():
    # TWNA03 e TWNA04 compartilham com TWNA01 a câmera e um trecho livre.
    # A seleção usa as células exatas, nunca a distância até o objeto.
    def celulas(codigo):
        lin, col = np.where(r["terrenos"][169].grade == codigo)
        assert np.all(r["terrenos"][204].grade[lin, col] != 128)
        return np.stack([col, lin], axis=1).tolist()

    def frases(evento, offsets):
        ev = eventos(169)[evento]
        return [
            dict(offset=inicio(169, evento) + i, original=fala(ev, i // 2)) for i in offsets
        ]

    t = eventos(169)[81]
    assert t[:3] == (25, 1, 246) and t[7:11] == (85, 944, 0, 1158)
    assert indices(t, (25, 10, 2561, 129, 225, 24, 5540, 25, 28, 86))
    assert indices(t, (25, 10, 5121, 24, 5822, 25))
    assert indices(eventos(169)[254], (25, 0, 246, 136, 3690, 129, 76, 24, 1070, 25, 87, 72))
    colheita = eventos(169)[83]
    assert colheita[:5] == (25, 0, 76, 65, 246)
    assert indices(colheita, (25, 9, 3690)) and indices(colheita, (40, 377))
    assert indices(colheita, (28, 76, 254))
    broto = eventos(14)[51]
    assert broto[:10] == (25, 0, 225, 24, 372, 25, 254, 25, 1, 86)
    assert indices(broto, (28, 186)) and indices(broto, (25, 8, 31230, 24, 1196, 25, 39, 3172))
    assert indices(broto, (528, 2462, 2570)) and indices(broto, (28, 225, 31, 513, 254))
    banca = script_externo(207, 11)[1]
    assert indices(banca, (40, 1320)) and indices(banca, (40, 808))
    return dict(
        tanemon=celulas(81),
        fruta=celulas(83),
        pos=ponto(169, t[8], t[10]),
        rumor=frases(81, [62, 114, 270, 292, 372, 512, 552, 618]),
        colheita=frases(83, [34, 90, 134]),
        item=121,
        dia=14,
        origem=169,
    )


def tiros():
    # O parâmetro de 0x69 é uma porcentagem dos PV máximos (pstat 200).
    # O eixo 2 de 0x73 recebe um valor assinado em unidades do mapa.
    for celula in range(52, 68):
        s = eventos(17)[celula]
        assert indices(s, (28, 106 + celula))
        i, = indices(s, (30, 13000, 51305))
        eixos = indices(s, (64883,))
        assert len(eixos) in (1, 2) and all(s[j + 2] % 256 == 2 for j in eixos)
        if len(eixos) == 2:
            assert indices(s[:i], (36, 366)) and s[i+3:i+6] == (25, 8, 110)
        yield dict(
            celula=celula,
            recuos=[struct.unpack("<h", struct.pack("<H", s[j + 1]))[0] for j in eixos],
            inicio=inicio(17, celula),
        )


def clinica():
    assert eventos(213)[5] == (23, 216, 51, 254)
    base, s = script_externo(216, 51)
    assert s[:8] == (25, 1, 53, 24, 282, 25, 28, 53)
    assert indices(s, (25, 35, 288, 163, 320))
    assert len(indices(s, (43, 300, 0))) == 2 and indices(s, (8293, 16485))
    assert indices(s, (25, 32, 520, 50, 24, 896, 25, 2100, 50))
    assert indices(s, (26917, 26936, 60, 0, 26935, 1589, 500, 1845, 500, 2102, 20, 54603, 65281))
    for item, preco in [(13, 400), (14, 1200)]:
        assert indices(s, (40, 256 + item)) and indices(s, (43, preco, 0))
    assert indices(s, (36, 2414)) and all(indices(s, (25, 11, 110 + i*256)) for i in range(6))
    assert eventos(180)[56] == eventos(183)[56] == (64846, 64245, 63673, 0, 54603, 65280, 254)
    praca = r["terrenos"][183]
    lin, col = np.where(praca.grade == 56)
    assert np.array_equal(praca.hom, r["terrenos"][180].hom)
    assert len(col) == 8 and np.all(r["terrenos"][180].grade[lin, col] == 0)
    textos = """Olá, {jogador}. Surpresa! Abri uma clínica!
Trato doenças e ferimentos. Não é de graça, mas cobro barato.
Seu Digimon não parece bem. Você precisa cuidar da saúde dele.
Vou tratá-lo agora e dar um desconto. São 300 bits.
Não tem bits suficientes? Pague o que puder.
Está tudo bem agora. Tenha mais cuidado daqui em diante.
Seu Digimon parece bem. De que precisa?
Descansar / Comprar remédio / Nada
{parceiro} está exausto. Precisa descansar agora.
{parceiro} está cansado. É melhor descansar agora.
{parceiro} parece um pouco cansado. Não exija muito dele.
{parceiro} está bem. Fique de olho no cansaço.
Ele está mais relaxado?
Precisa de mais alguma coisa?
Descansar mais / Comprar remédio / Nada
Ele deve ficar bem.
Curativo por 400 bits / Remédio por 1.200 bits / Não comprar
Quando ele não se sentir bem, venha me procurar.
Se continuar cansado, reduza os treinos e mantenha horários regulares para comer e dormir.
Passar muito tempo em lugares frios ou quentes demais pode causar doenças.
Curativos só servem para ferimentos.
O remédio trata doenças, mas não diminui o cansaço.
Com poucos PV no fim de uma batalha, seu Digimon pode se ferir com facilidade.
Equilibrar a felicidade e o cansaço ajuda seu Digimon a viver mais.
Você não tem bits suficientes. Não posso vender isso.
Você está carregando itens demais.
Você não tem bits suficientes. Não posso vender isso.
Você está carregando itens demais.
Precisa de mais alguma coisa?
Descansar / Comprar mais remédio / Nada""".splitlines()
    fim = indices(s, (254, 255))[0]
    offsets = indices(s[:fim], (26,))
    assert len(offsets) == len(textos) == 30
    falas = []
    for i, texto in zip(offsets, textos):
        escolha = s[i-4] == 784
        falas.append(dict(offset=base + 2*i, ator=0 if escolha else 156, original=fala(s, i),
                          texto=texto, final=False))
    return dict(ator=npc(213, 0)[0], falas=falas,
                porta=np.stack([col, lin], axis=1).tolist(),
                retorno=[round(float(x), 3) for x in praca.spawn[5]])


def tesouros():
    # No prólogo 54 fica ao sul da vila. Após a abertura é a porta de
    # ROOM14, habilitada pela flag 238. Transportar a grade da variante.
    assert eventos(168)[54] == (25, 0, 238, 24, 6336, 25, 64846, 401, 3992, 0, 53579, 65280, 254)
    vila, prologo, loja = (r["terrenos"][i] for i in (168, 204, 209))
    lin, col = np.where(vila.grade == 54)
    assert np.array_equal(vila.hom, prologo.hom)
    assert len(col) == 9 and np.all(prologo.grade[lin, col] == 0)
    assert (loja.grade == 81).sum() == 21 and (loja.grade == 51).any()
    assert eventos(209)[51][10:12] == (52299, 65285)
    assert indices(ativar(209)[1], (25, 0, 217))
    s = eventos(209)[81]
    assert s[10:18] == (25, 1, 90, 24, 384, 25, 28, 90)
    assert all(s[i:i+3] == (25, 0, 217) for i in (1067, 1416))
    planos = []
    for n, (custo, sorteio, tabela) in enumerate(((682, 754, 1075), (765, 835, 1424))):
        flag = 178+n
        bits = s[custo+3]
        assert s[custo:custo+5] == (25, 37, 1280, bits, 0)
        assert s[custo+10:custo+17] == (43, bits, 0, 28, flag, 30, 30)
        k = 912 + n*10
        dias = s[k+2] >> 8
        assert s[k:k+5] == (25, 13, dias*256 + 30, 128, flag)
        # STORE_RANDOM inclui o limite. Cada entrada de DG.SCN contém
        # comparação <=, prêmio de uma unidade e nome do item no pstat 110.
        assert s[sorteio:sorteio+2] == (36, 49*256 + 22 + n)
        premios = []
        for inicio_tabela in (tabela, tabela + 144):
            itens = []
            for i in range(inicio_tabela, inicio_tabela + 144, 12):
                limite, item = s[i+2] >> 8, s[i+7] & 255
                assert s[i:i+3] == (25, 11, limite*256 + 22 + n)
                assert s[i+6:i+12] == (40, 256 + item, 30, 256*item + 110, 22, 2802)
                itens.extend([item] * (limite + 1 - len(itens)))
                assert len(itens) == limite + 1
            assert len(itens) == 50
            premios.append(itens)
        planos.append(dict(bits=bits, dias=dias, premios=premios))
    assert [(p["bits"], p["dias"]) for p in planos] == [(1000, 3), (5000, 10)]
    falas = []
    for evento in (81, 6):
        script = eventos(209)[evento]
        for i in indices(script, (26,)):
            falas.append(dict(offset=inicio(209, evento) + 2*i, original=fala(script, i)))
    assert len(falas) == 23
    return dict(porta=np.stack([col, lin], axis=1).tolist(),
                atores=[npc(209, i)[0] for i in range(2)], planos=planos, falas=falas)


def maquinas():
    # Os blocos MAP ativos em TROP00 e GIAS05 têm a célula 81.
    # O script 82 da savana não tem célula correspondente nessa grade.
    for area in (8, 11, 74):
        local = inicio(area,81)
        s = eventos(area)[81]
        assert (r["terrenos"][area].grade == 81).any()
        assert s[:2] == (65307,26)
        g = dict(area=area, celula=81, offset=local, original=fala(s,1))
        if area == 11:
            pos = indices(s,(1845,100,43,200,0)) + indices(s,(1845,1000,43,1800,0))
            assert len(pos)==2
            g["pm"] = [s[i+1] for i in pos]
            g["precos"] = [s[i+3] for i in pos]
        elif area==8:
            pos = indices(s,(43,300,0))+indices(s,(43,600,0))
            assert len(pos)==2 and indices(s,(40,294)) and indices(s,(40,300))
            g.update(precos=[s[i+1] for i in pos],itens=[38,44])
        else:
            pos = indices(s,(43,200,0)) + indices(s,(43,500,0))
            assert len(pos)==2 and all(s[i+3:i+8] == (36,25446,25,13,2406) for i in pos)
            g["precos"]=[s[i+1] for i in pos]
            g["itens"]=[s[i+1] & 255 for i in (249,335)]
            assert g["itens"] == [0,32] and s[467:469]==(40,263)
            g["bonus"] = [s[pos[0]+7] >> 8, s[468]&255]
        yield g


def inicial():
    s = eventos(238)[55]
    assert s[9:12] == (25, 8, 871)
    stats = {}
    for id, i in [(3, 15), (17, 33)]:
        assert s[i : i + 16 : 2] == tuple(52 + j * 256 for j in range(8))
        stats[id] = s[i + 1 : i + 16 : 2]
    tok = eventos(218)[6]
    assert tok[:3] == (25, 1, 56) and tok[73:85:2] == (40,) * 6
    return dict(
        kit=[[x % 256, x // 256] for x in tok[74:85:2]],
        flag=56,
        stats=stats,
        offset=inicio(218, 6) + 146,
    )


MARCOS = marcos()
def relatorio(campanha, pasta):
    """O último grupo de três habitantes conta como um único marco."""
    encontros = {e["flag"]: e for e in campanha["encontros"]}
    registros = ["Marco\tDigimon\tPontos\tEstado\tMapa\tIdentificadores no disco"]
    for i, marco in enumerate(campanha["marcos"], 1):
        flags = marco["flags"]
        feitos = [encontros[f] for f in flags if f in encontros]
        estado = "Implementado" if len(feitos) == len(flags) else ("Parcial" if feitos else "Pendente")
        mapas = ", ".join(dict.fromkeys(e["mapa"] for e in feitos))
        registros.append("\t".join([str(i), ", ".join(marco["nomes"]), str(marco["pontos"]),
                                     estado, mapas, ", ".join(map(str, flags))]))
    pasta.mkdir(exist_ok=True)
    (pasta / "recrutamentos.tsv").write_text("\n".join(registros) + "\n", encoding="utf-8-sig")
    # Índice para Comparar.html em file://, sem servidor ou acesso aos cartões.
    dados = json.dumps([r.split("\t")[:5] for r in registros[1:]], ensure_ascii=False)
    (pasta / "recrutamentos.js").write_text(
        f"window.recrutamentos = {dados};\n", encoding="utf8"
    )


if __name__ == "__main__":
    campanha = dict(
        origem={
            n: hashlib.sha256(b).hexdigest()
            for n, b in [("SCN/DG.SCN", scn), ("SCN/MAPHEAD.SCN", head), ("SLUS_010.32", exe)]
        },
        abertura=list(abertura()),
        inicial=inicial(),
        marcos=MARCOS,
        moradores=[
            npc(a, i)[0]
            for a, idx in [(218, [0, 1, 2]), (204, [4, 6]), (238, [3, 5, 7])]
            for i in idx
        ],
        encontros=[encontro(*x) for x in REGRAS],
        noticias=list(noticias()),
        cidade=list(cidade()),
        horta=horta(),
        clinica=clinica(),
        tesouros=tesouros(),
        comercio=runpy.run_path(str(PC / "comercio.py"))["carregar"](globals()),
        tunel=escavacao["carregar"](globals()),
        fabrica=fatorial["carregar"](globals()),
        canion=canion["carregar"](globals()),
        savana=savana["carregar"](globals()),
        bosque=bosque["carregar"](globals()),
        inverno=inverno["carregar"](globals()),
        lago=lago["carregar"](globals()),
        brinquedos=brinquedos["carregar"](globals()),
        balcao=balcao["carregar"](globals()),
        mansao=mansao["carregar"](globals()),
        maquinas=list(maquinas()),
        tiros=list(tiros()),
    )
    assert [n["vitorias"] for n in campanha["encontros"]][-20:] == [0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    assert [n["vitorias"] for n in campanha["encontros"]][:-20] == [
        1,
        1,
        1,
        1,
        0,
        0,
        3,
        1,
        0,
        0,
        1,
        1,
        1,
        1,
        1,
        2,
        0,
        0,
        0,
        0,
        0,
        1,
        0,
    ]
    locais, marco = runpy.run_path(str(PC / "nanimon.py"))["carregar"](globals())
    campanha["nanimon"] = locais
    campanha["encontros"].append(marco)
    monte, marco_monte = runpy.run_path(str(PC / "monte.py"))["carregar"](globals())
    campanha["monte"] = monte
    campanha["encontros"].append(marco_monte)
    campanha["cidade"].append(monte["praca"])
    desfecho, finais = runpy.run_path(str(PC / "desfecho.py"))["extrair"](globals())
    campanha["desfecho"] = desfecho
    campanha["encontros"].extend(finais)
    curling, pinguim = runpy.run_path(str(PC / "curling.py"))["extrair"](globals())
    campanha["curling"] = curling
    campanha["encontros"].append(pinguim)
    destino = PC / "recursos/dados/campanha.json"
    temporario = destino.with_suffix(".json.tmp")
    temporario.write_text(
        json.dumps(campanha, ensure_ascii=False, indent=2) + "\n", encoding="utf8"
    )
    temporario.replace(destino)
    relatorio(campanha, PC / "testes")
    print(
        len(campanha["abertura"]),
        "falas na abertura,",
        len(MARCOS),
        "marcos do disco,",
        len(campanha["encontros"]),
        "encontros implementados,",
        sum(n["pontos"] for n in campanha["encontros"]),
        "pontos jogáveis.",
    )
