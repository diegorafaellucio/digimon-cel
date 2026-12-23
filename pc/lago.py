"""MAYO06, BETL e as duas varas de pesca da edição americana."""
AVISOS=[
    (19,[6036,6162],["Kabuterimon veio falar de treinos e reformas.","Será que foi para a Academia Verde?"]),
    (51,[6246,6348],["Kuwagamon chegou perguntando por Kabuterimon.","Para onde ele foi?"]),
]
TEXTOS={
6:(1168,1196,"""Seadramon!
Nos encontramos de novo. Tem algum pedido?
Vamos ser amigos? Ensine uma técnica. Quero um item.
Já somos amigos. Tem outro pedido?
Mas o que... É o guardião do lago!
Sou eu, Seadramon.
É você que anda pescando tanto por aqui! Quer me pedir alguma coisa?
Agora entendi por que chamam você de guardião. Tenho um pedido!
Vamos ser amigos? Ensine uma técnica. Quero um item.
Está bem!
Agora somos amigos. Fique com esta flauta como prova da nossa amizade.
Minha mochila está cheia. Preciso abrir espaço.
Recebi a Flauta azul do guardião do lago!
Toque a flauta perto do lago e eu virei buscar você. Posso levar você à outra margem.
Dá para chegar ao outro lado? Obrigado!
Depois do lago há uma floresta estranha. Quer ir até lá agora?
Sim, vamos! Agora não.
Vou ensinar uma técnica.
Aprendi Magia aquática!
Aprendi Rajada de inverno!
Aprendi Giga congelamento!
Acho que já ensinei todas as minhas técnicas.
Até logo!
Vou dar a você a Garrafa de água.
Mochila cheia. Preciso abrir espaço.
Recebi a Garrafa de água!
Até logo!
Suba nas minhas costas.
Até mais!"""),
107:(570,708,"""Cansei de treinar aqui. O que eu faço?
O que fazer?
Onde você treina?
Em uma academia?
Cansei de treinar. Quero uma luta de verdade.
Talvez na academia. Talvez na arena.
Cansei de treinar. Quero uma luta de verdade.
Eu quero ir para lá. Vou treinar por lá!
Kabuterimon entrou para a cidade!"""),
108:(384,670,"""Quero vencer Kabuterimon. Como faço para ganhar?
Fique mais forte. Tem um jeito infalível. Boa sorte.
Entendi. Certo, vou treinar.
É mesmo? Então eu vou treinar você!
É só vir para a cidade.
...
Você é muito gentil! Vou para a cidade.
Kuwagamon foi para a cidade!
Poxa, que decepção!""")
}
def carregar(g):
    ev,ind,npc=(g[n] for n in ("eventos","indices","npc"))
    assert ind(ev(165)[51],(28,45,28,320))
    assert ind(ev(141)[81],(41,373,28,46))
    assert ind(ev(6)[82],(28,210,31,513,40,371))
    assert ind(ev(6)[82],(40,347)) and ind(ev(107)[5],(25,1,205))
    assert ind(ev(6)[81],(26955,65280)) and ind(ev(105)[81],(1611,65280))
    for a,k,i in [(107,81,0),(107,83,1),(108,84,3),(108,85,2),(165,82,4)]:
        assert ind(ev(a)[k],(30,254+i*256,30,246))
    tecnicas=[v>>8 for v in ev(6)[82][:1250] if v & 255==45 and v>=256]
    assert tecnicas==[21,18,16]
    itens=g["json"].loads((g["PC"]/"recursos/dados/compendio.json").read_text("utf8"))["itens"]
    return dict(atores=[npc(a,k)[0] for a in (107,108) for k in range(3)]+[npc(141,0)[0],npc(106,0)[0]],
                tecnicas=tecnicas, premios=[[i["id"],i["merito"]] for i in itens if i["merito"]>0])
