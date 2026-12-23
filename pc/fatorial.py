"""Cidade Fatorial. Conferir as duas salas, o turno e as variantes dos atores no disco USA."""
TEXTOS = {
    157: (96, 272, """Tudo em ordem por aqui. Boa sorte!
Também preciso ajudar. Vou me dividir entre aqui e a cidade sempre que puder.
Andromon entrou para a cidade!
Terminei de recuperar os dados. Vamos ler.
Por favor.
Há cem anos, os humanos analógicos apareceram na Ilha Arquivo.
Os humanos e os Digimon da ilha travaram uma guerra.
Depois de dez anos de luta, os humanos foram derrotados e desapareceram.
Nos dez anos seguintes, por algum mistério, a ilha quase dobrou de tamanho.
Então os humanos lutaram contra os Digimon?
Sinto muito. Só conseguimos recuperar isso.
Já ajuda muito! Agora entendo melhor o que aconteceu.
É mesmo?
Aqueles humanos podem estar por trás da confusão na ilha.
Os humanos conseguem viver cem anos?
Parece que, para nós, o tempo passa mais devagar neste mundo.
Talvez seja por isso que não preciso comer nem dormir aqui.
Cem anos é muito tempo. Eles devem ser durões.
Acha que estão escondidos em algum lugar?
Vou encontrá-los e dar um jeito.
Agora entendo por que estou aqui. Como sou humano, cabe a mim cuidar disso.
Sentimos muito. Vamos fechar a fábrica por um tempo.
Com tanta confusão, ninguém sabe o que pode acontecer. A culpa não é sua.
Acho que alguém está controlando o Giromon.
Destruíram os computadores e o esgoto começou a vazar.
A água enlouqueceu os Digimon. Duvido que seja coincidência.
Aqueles computadores eram muito importantes.
Talvez seja tarde demais, mas acho que alguém queria nos atingir.
O quê?!
Acho que eles guardavam dados sobre o passado da ilha.
A fúria do Giromon destruiu os dados.
Você nunca viu os arquivos?
Não. Talvez eu consiga recuperar uma parte. Vou tentar reconstruí-los.
Obrigado! Quanto tempo vai levar?
Vai demorar. Vou reabrir a entrada da cidade. Volte depois.
Obrigado. Até mais!
Terminou de recuperar os dados?
Ainda preciso de mais tempo. Volte depois.
Certo. Eu volto.
Ei, Andromon!
Preciso pedir desculpas.
Depois! Desligue as máquinas agora!
Está bem.
A fábrica acaba de parar.
Ótimo. Vou ver como está o esgoto. Até mais!
Preciso me desculpar.
Estamos sem tempo!
Nosso computador é perfeito.
Será que a fábrica é segura mesmo? O que vamos fazer?
Só tem um jeito. Precisamos passar pelos guardas!
Como você entrou na cidade?
Se não tem nada para resolver aqui, vá embora!
Depois a gente conversa. Preciso inspecionar a fábrica agora.
É uma questão de vida ou morte. Me dê uma autorização!
Não entendi o que pretende fazer. Não posso autorizar.
Há Digimon à beira da morte por causa da água que sai da fábrica!
Da fábrica? Impossível! O tratamento de água funciona perfeitamente.
Como pode ter certeza sem conferir?
Nosso computador é perfeito. Numa emergência, o guardião da rede desliga tudo.
E se o guardião da rede falhar?
O guardião da rede é Giromon, um Digimon de nível Perfeito.
O julgamento e a capacidade dele são impecáveis.
Ele é um Digimon?! Então o perigo é ainda maior. Por favor, me dê a autorização!
Vá embora! Agora!
Ah... que droga!"""),
    159: (272, 712, """Estava esperando por você!
Já voltou a si?
Estou me sentindo meio esquisito.
Ei, a coisa é séria!
A fábrica está fechada e agora tenho tempo de sobra. Vou te ajudar!
Ele voltou a si, mas ainda parece maluco!
Ah, me desculpe! Até mais!
Giromon entrou para a cidade!"""),
    220: (370, 1330, """Que bom, o esgoto voltou ao normal.
Ele vai ficar bem. Resolvi o problema!
Tem alguma coisa errada!
Tã, tã, tã!
Cansei. O que aconteceu com vocês?
Ele parece mais bobo! Será que voltou ao normal?
Me chamou de bobo? Que grosseria! Meu nome é Numemon.
Se não é bobo, o que é?
Desculpe, Numemon. Sabe quem salvou sua vida?
Hein? Quer que eu salve a sua? Está bem.
Ele não entendeu nada! Deixa pra lá.
Vou ser um salvador! Legal!
Venha para a nossa cidade. Sabe onde fica?
Mais ou menos.
Numemon entrou para a cidade!"""),
    160: (1698, 1760, """Tem alguém aqui! Quem é?!
He, he! Vou acabar com esse computador malvado!
É ele... Ei! O que você está fazendo?!
Isso! Vou destruir! Vou destruir tudo que é mau!
Ele enlouqueceu! É um Digimon de nível Perfeito, mas temos que detê-lo!
He, he! Vou destruir todos vocês!
Aaah... Estou perdendo energia.
A energia está acabando. Vamos pedir ao Andromon que interrompa o despejo da fábrica."""),
}
AVISOS = [
    (40, [9098, 9198], ["Andromon veio se apresentar.", "Parece que ele nunca pode ficar por muito tempo."]),
    (41, [6410, 6506], ["Giromon veio aqui e pediu que escolhêssemos uma música!", "Faça um pedido."]),
    (11, [5820, 5958], ["Numemon quer abrir uma loja, mas é segredo.", "Agora já não é mais segredo."]),
]


def carregar(g):
    ev, npc, ativar, inicio, indices = (g[x] for x in ("eventos", "npc", "ativar", "inicio", "indices"))
    a = ev(157)[5]
    for flag in (240, 330, 328, 341, 343):
        assert indices(a[:3543], (28, flag, 254)) or indices(a[:3543], (28, flag, 31, 769))
    assert indices(ativar(192)[1], (25, 0, 328, 24, 9910, 25, 28, 329))
    assert indices(ev(204)[51], (49227, 65281, 254))  # TWNB13
    assert ev(161)[254][:2] == (28, 332)
    assert indices(ev(155)[11], (28, 347)) and indices(ev(155)[11], (28, 331))
    troca = ativar(155)[1]
    for hora, minuto, op in [(11, 55, 138), (12, 5, 139), (23, 55, 138), (0, 5, 139)]:
        assert indices(troca, (25, 8, hora * 256 + 107, op, minuto * 256 + 108))
    assert ev(158)[81][-7:] == (418, 25, 40779, 65280, 41035, 65280, 254)
    assert ev(158)[82][10:13] == (41547, 65280, 254)
    assert indices(ev(162)[5], (43, 2000, 0))
    assert indices(ev(162)[5], (36, 2670, 25, 11, 110))
    assert indices(ev(162)[5], (25, 11, 1390))
    assert indices(ativar(220)[1], (25, 0, 341, 129, 211))
    assert indices(ev(220)[5], (28, 342))
    assert indices(ev(220)[52], (28, 340))
    def textos(area, k, entradas):
        return [dict(offset=inicio(area,k)+i*2, original=g["fala"](ev(area)[k], i),
                     texto=t, ator=id, final=False) for i, id, t in entradas]
    luta = npc(160, 0)[0]
    luta["falas"] = list(g["falas"](luta, ev(160)[51], inicio(160,51)))
    return dict(giromon=luta, guardas=[npc(155,k)[0] for k in (6,7)],
                oficina=npc(162,0)[0], doente=npc(220,0)[0],
                nevoa=textos(220,52,[(15,0,"O que é isso?"),(39,0,"O que houve, {parceiro}?!"),
                        (67,0,"Essa névoa fede!"),(87,0,"Tem algo muito estranho aqui.")]),
                esgoto=textos(220,5,[(9,135,"Estou passando mal."),(31,0,"Você está bem?"),
                        (51,135,"Não me sinto bem."),(73,0,"Você mora aqui?"),
                        (100,135,"Estou doente. Sem forças."),(127,0,"Você está péssimo."),
                        (146,135,"Está piorando."),(169,0,"Preciso descobrir o motivo."),
                        (198,0,"De onde vem essa água? Vou investigar!")]))
