"""GCAN11, turno de vendas. O disco USA fornece cada teste de negociação.
Leitura de DG.SCN em palavras de 16 bits, com os argumentos dos opcodes
STORE_RANDOM, IF e SET/ADD_PSTAT na ordem original.
"""
AVISOS = [(47, [3162, 3324], [
    "Monochromon veio trabalhar como gerente da loja de itens.",
    "Ele entende mesmo do assunto.",
])]
FALAS = {
    81: {
        20: "Bem-vindo! É a primeira vez que vejo você. De onde veio?",
        80: "Da cidade. Na verdade, eu vim de outro mundo.",
        127: "Você entende o que eu falo?",
        158: "Sim.",
        172: "Está difícil vender por aqui.",
        223: "Entendo.",
        233: "Muitos clientes pararam de vir.",
        266: "Deve ser por causa dos problemas na ilha.",
        307: "Você pode me ajudar?",
        332: "Com o quê?",
        347: "Aceita trabalhar na minha loja?",
        375: "Na sua loja?",
        389: "Só por um turno. Você fala a nossa língua. Quanto mais vender, mais eu pago.",
        467: "E se eu der prejuízo?",
        492: "Não se preocupe. Vai me ajudar muito. Que tal trabalhar por oito horas?",
        748: "Que pena. Volte quando tiver tempo.",
        798: "Quer trabalhar na loja por oito horas?",
    },
    82: {
        19: "Já chegamos à metade do turno.",
        98: "Desse jeito não vamos ter lucro. Tente um pouco mais!",
        171: "As vendas vão bem. Podemos ganhar um bom dinheiro.",
        223: "Há muito tempo eu não vendia tanto! Continue assim!",
        294: "Está na hora. Obrigado pelo trabalho.",
        348: "Podia ter sido melhor, mas não foi tão ruim. Não desista!",
        459: "Sei que você pode fazer melhor. Volte para outro turno!",
        545: "É de gente com a sua inteligência, seu caráter e sua coragem que a ilha precisa.",
        618: "Do que você está falando?",
        649: "Eu estava testando se você seria capaz de salvar a ilha.",
        710: "É importante saber lutar.",
        750: "Além de força, precisamos de coragem e sabedoria.",
        804: "Passamos no teste?",
        829: "Sim. Vou ajudar vocês no que puder.",
        869: "Vai para a cidade? E a loja?",
        931: "Posso abrir outra loja mais tarde. Esta já cumpriu seu papel.",
        987: "Monochromon entrou para a cidade!",
        1017: "Recebi 2.000 Bits!",
    },
}


def encontro(g):
    n, _ = g["npc"](49, 0)
    eventos, inicio = g["eventos"](49), g["inicio"]
    falas = []
    for evento, textos in FALAS.items():
        s = eventos[evento]
        for i, txt in textos.items():
            assert s[i] == 26
            ator = 165 if s[i-1] == 1307 else 0
            falas.append(dict(ator=ator, texto=txt, original=g["fala"](s, i),
                              offset=inicio(49, evento) + 2*i, **{"final": evento == 82 and i >= 545}))
    de, h = g["ativar"](49)
    assert (h[8], h[12], h[13]) == (247, 42310, 42311)
    marco = next(m for m in g["MARCOS"] if m["flags"] == [247])
    assert marco["pontos"] == 2 and marco["offsets"] == [inicio(49, 82) + 2*1044]
    return dict(n, nome=g["catalogo"][47], especie=47, flag=247, pontos=2,
                evento=81, exclusivo=False, vitorias=0, maphead=de + 26,
                inicio=inicio(49, 81), prosperidade=marco["offsets"][0],
                batalhas=[], falas=falas)


def cliente(g, k):
    ind = g["indices"]
    ator = g["npc"](49, k + 1)[0]
    base, s = g["script_externo"](199 + k, 51)
    s = s[:s.index(255)]
    assert s[:2] == (31, 379) and s[2] >> 8 == ator["id"]
    assert ind(s, (31, 379, 23, 49, 82, 254))
    assert s[14:18] == (36, 25454, 25, 11)
    pedido = [s[i] // 256 + 1 for i in (18, 26)]
    assert pedido[0] < pedido[1] < 100
    # As três mercadorias têm tabelas próprias, inclusive a exceção
    # de Weedmon ao comprar remédio. Não tirar uma média por espécie.
    chances = [s[i+4] // 256 + 1 for i in ind(s, (36, 25454, 25, 11))
               if i > 14 and s[i+5] == 24 and s[i+8] == 22]
    assert len(chances) == 27
    saidas = [[s[i+j] // 256 + 1 for j in (26, 16, 6)]
              for i in ind(s, (31, 375, 36, 25454))]
    assert len(saidas) == 3 and saidas[0] == saidas[1] == saidas[2]
    assert len(ind(s, (36, 1134))) == len(ind(s, (36, 622))) == 3
    # O lucro é acumulado com os dois bytes nos pstats 243 e 244.
    valores = [(s[i+1] & 0xff00) + (s[i+3] >> 8) for i in ind(s, (30,))
               if s[i+1] % 256 == 243 and s[i+2] == 30 and s[i+3] % 256 == 244]
    assert valores == [n*v for v in (5, 30, 100) for n in range(8, 0, -1)]
    return dict(ator=ator, secao=199+k, inicio=base, pedido=pedido, saida=saidas[0],
                compra=[chances[i:i+9] for i in range(0, 27, 9)])


def carregar(g):
    ev, ind = g["eventos"](49), g["indices"]
    ops = g["r"]["ops"]
    assert ops[44][112] == [(49, 0)] and ops[49][110] == [(44, 2)]
    assert ind(ev[81], (28, 136))
    s = ev[82][:1057]
    assert s[:3] == (25, 10, 5243) and s[8:13] == (25, 10, 2683, 129, 101)
    assert ind(s, (36, 2158))
    assert [s[i+1] for i in ind(s, (23,)) if s[i+2] == 51] == [199, 200, 201, 202]
    limites = [s[i+2] // 256 + 1 for i in ind(s, (25, 11)) if s[i+2] % 256 == 110]
    assert limites == [3, 6, 8]
    faixas = [(s[i+2] // 256 + 1)*256 for i in ind(s, (25, 11)) if s[i+2] % 256 == 243]
    assert faixas == [768, 1536, 1792, 3072]
    assert len(ind(s, (26917, 26936, 480, 0, 26935))) == 3
    salarios = [s[i+1] for i in ind(s, (42,)) if s[i+2] == 0]
    assert salarios == [500, 1500, 2000]
    return dict(clientes=[cliente(g, k) for k in range(4)], limites=limites,
                faixas=faixas, salarios=salarios)
