"""Túneis no DG.SCN do disco USA. Os índices dos textos são palavras de 16 bits."""
TEXTOS = {
    26: (30, 222, """Hoje é dia de cavar.
Amanhã também vamos cavar.
É tão divertido!
Acho que ainda vai demorar. Enquanto isso, vá explorar outro lugar."""),
    31: (754, 1990, """!
O que aconteceu com a ilha?
As tribos se separaram. Todos perdem a memória e ficam selvagens.
Nem sei por quanto tempo vou continuar lúcido.
Isso precisa parar! Eles têm que perceber o perigo!
Pare! Quer destruir a ilha?!
Quem é você? Saia da frente! É a única saída!
Está dizendo que há outro jeito?
Se a ilha for destruída, de que adiantou tudo isso? Escute.
O quê?
Estamos construindo uma cidade. Vamos reunir os Digimon para salvar a ilha.
Ouvi dizer que, unidos, podemos livrar a ilha desse perigo.
Talvez tenha razão, mas reunir todos os Digimon é uma tarefa tão...
Já começamos. Nada é impossível!
É um trabalho enorme! Vocês me comoveram. Talvez consigam mesmo.
Se acredita em nós, venha para a cidade.
Está bem! Vou para a cidade. Acho que encontrei meu caminho!
Meramon se mudou para a cidade!
Sabia que vocês iam voltar. Preciso saber a resposta!
Acho que perdi...
Tenho algo para te contar."""),
    32: (902, 902, """Ei, falta pouco para abrir o túnel!
Finalmente! O túnel está aberto!
Agora ninguém vai precisar escalar a montanha. Obrigado!
Eu que agradeço. Nunca teria movido aquela rocha sozinho.
E agora, o que vou fazer?
Venha para a cidade. Vai encontrar muito o que fazer lá!
Ainda tenho energia de sobra. Aceito o convite!
Já, já o túnel fica pronto!
Drimogemon se mudou para a cidade!"""),
    27: (346, 1084, """Consertei a placa da entrada.
Que calor! Faça alguma coisa!
O que está acontecendo?
Está quente demais! Não aguento mais!
Esse calor mexeu com a minha cabeça.
Eu sei que está quente, mas tente manter a calma!
Quanto mais cavamos, mais quente fica. O túnel passa por um vulcão.
Mas acho que tem outra causa. Talvez haja fogo aqui perto.
Hum...
Não tenho escolha. Preciso aguentar o calor e continuar cavando.
Vamos investigar. Seria ótimo se conseguíssemos abrir o túnel.
Você é muito gentil! Vou cavar o mais rápido que puder!
Hoje é minha vez de cozinhar."""),
    28: (38, 38, """Parece que já tiramos quase toda a terra.
O trabalho está indo bem. Obrigado! Espere só mais um pouco.
Obrigado pelo trabalho! Aqui está o pagamento.
Recebi 500 Bits pelo trabalho!
PV máximos +50   Ataque +5   Defesa +5
Despeje a terra fora do túnel.
Pegue uma caixa na pilha de terra.
Quer carregar terra?
Seu parceiro parece cansado. Deixe-o descansar primeiro.
Quer carregar terra?
[X] Sim     [C] Não
Aqui não é lugar para amadores. Afaste-se, é perigoso demais.
O túnel ainda está fechado. Não atrapalhe a obra.
Desculpe. Sabe quando vai abrir?
Não sei. Vai levar algum tempo.
Que pena! Podemos ajudar?
Querem ficar com a parte divertida? Bem, podem carregar terra.
Como funciona?
Levem a terra que eu escavei e despejem lá fora.
É trabalho pesado. Vou pagar 500 Bits por viagem completa.
Assim a obra anda mais rápido, ganho dinheiro e ainda treinamos.
[X] Aceitar     [C] Recusar
Use X na pilha para pegar a caixa. Despeje a terra na entrada do túnel e volte para receber o pagamento.
Ficou com medo?"""),
    29: (778, 1150, """Droga! Encontramos uma rocha enorme!
Minha broca não atravessa isso.
Não consegue? E agora?
Temos que descobrir como movê-la. Consegue ajudar?
Não sei.
{parceiro}, preciso da sua ajuda.
Conseguimos!
Que força incrível! Movemos a rocha!
Acho que há um espaço vazio logo adiante.
É um rio de lava! Que perigo!
Tem uma trilha junto ao rio. Vamos lá!
Vão entrar? Tomem cuidado!
Vão entrar? Tomem cuidado!
Volte quando crescer mais, {parceiro}."""),
}

AVISOS = [
    (9, [1850, 1972], ["Meramon chegou dizendo que é o mestre das chamas.", "Está cheio de entusiasmo!"]),
    (38, [4546, 4708], ["Drimogemon veio falar em trabalhar como caçador de tesouros.", "É um trabalhão!"]),
]


def carregar(g):
    npc, eventos, inicio, indices = (g[k] for k in ("npc", "eventos", "inicio", "indices"))
    dados = {}
    # TUNN02/52 testa a flag de Meramon e o PStat de prosperidade.
    sul = eventos(25)[52]
    assert sul[116:120] == (25, 0, 209, 138) and sul[120] % 256 == 1
    assert sul[128:] == (32331, 65280, 64846, 65431, 63336, 0, 6731, 65280)
    dados["prosperidade_sul"] = sul[120] >> 8
    assert dados["prosperidade_sul"] == 45 and eventos(26)[5][:2] == (28, 44)
    # Nos dois trechos, pstat 17 >= 3 troca a ameaça por um incentivo.
    dados["ajudantes"] = []
    for area, evento, frase in [(24, 5, "Vamos, continue assim!"), (25, 5, "Ah, muito obrigado!"),
                                (25, 6, "Valeu mesmo!"), (25, 7, "Não se esforce demais!")]:
        ev = eventos(area)[evento]
        n = npc(area, evento - 5)[0]
        assert n["id"] == 80 and ev[:3] == (25, 10, 785) and ev[7] == 26
        dados["ajudantes"].append(dict(**n, offset=inicio(area, evento)+14,
                                      original=g["fala"](ev, 7), texto=frase))
    dados["lava_fria"] = []
    for area, indice, frase in [
        (123, 0, "Ei, como vai?"), (33, 0, "Ainda está com calor? Alguns Digimon passam mal quando esquenta demais."),
        (33, 1, "A lava endureceu."), (125, 0, "Olá! Conhece as cartas de Digimon? Coleciono cartas de Meramon. Pago 1.500 Bits por uma.")
    ]:
        n = npc(area, indice)[0]
        ev = eventos(area)[n["evento"]]
        assert n["id"] == 127 and ev[1] == 26
        dados["lava_fria"].append(dict(**n, offset=inicio(area, n["evento"])+2,
            original=g["fala"](ev, 1) + (" " + g["fala"](ev, 49) if area == 125 else ""), texto=frase))
    for area, evento, nome in [(26, 5, "sul"), (27, 5, "cozinha"), (28, 51, "terra"), (29, 5, "rocha")]:
        n, a = npc(area, 0)
        assert n["id"] == 158
        ev = eventos(area)[evento]
        n["evento"] = evento
        n["falas"] = list(g["falas"](n, ev, inicio(area, evento)))
        dados[nome] = n
        if area == 27:
            assert indices(ev, (39, 103, 1, 102)) and indices(ev, (28, 140, 254))
            tabela = g["un"]("16B", g["exe"], 0x9CEB4 + 52 * n["id"] + 35)
            dados["duelo"] = dict(pv=a[11],pm=a[12],atq=a[15],vel=a[17],int=a[18],bits=a[19],
                golpes=[255 if v == 255 else tabela[v - 46] for v in a[22:26]],
                pesos=a[26:30], **{"def": a[16]})
        if area == 28:
            n["falas"][22]["ator"] = 255
            assert indices(ev, (42, 500, 0, 53, 5, 309, 5, 1077, 50, 2101, 10))
            assert indices(ev, (31, 274, 30, 273)) and indices(ev, (25, 8, 273, 160, 520, 70))
            assert indices(eventos(28)[254], (25, 10, 1310, 141, 785, 138, 273))
            assert indices(eventos(28)[254], (25, 10, 2578))
            assert indices(eventos(28)[81], (30, 785)) and indices(eventos(24)[51], (30, 1041))
        if area == 29:
            assert indices(ev, (28, 120, 7755, 65280))
            assert eventos(area)[51][-6:] == (7755, 65280, 254, 31307, 65280, 254)
            pequenos = [v >> 8 for v in ev[207:267] if v % 256 == 103]
            assert pequenos == [1,2,3,4,15,16,17,18,29,30,31,32,43,44,45,46,57]
            dados["pequenos"] = pequenos
    dados["trabalhador"] = npc(28, 1)[0]
    return dados
