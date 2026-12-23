"""Eventos do monumento de Leomon e da árvore de Etemon, disco USA."""
TEXTOS = {
    3: (266, 782, """Até os macacos caem das árvores!
Joelhada voadora!
Eu perdi, mas vocês não são de nada!
Não seja mau perdedor! Você até atacou a gente de surpresa.
Argh! Não me deixam outra escolha...
Vou mostrar na cidade de vocês como sou forte! Podem esperar!
Etemon entrou para a cidade!"""),
    78: (1008, 1578, """Já ouvi falar de vocês.
Se já ouviu falar de nós e da cidade, por que não vem com a gente?
Também penso no futuro da ilha. Estou procurando uma coisa.
O que está procurando?
Algo que meus ancestrais deixaram. Ainda não sei o que é.
Entendo. Se encontrar, aviso você.
Estou procurando há muito tempo. Não vai ser fácil.
Mas, se encontrar, prometo ir para a sua cidade.
É isto aqui?
Ah, é isso!
É o que meus ancestrais escreveram. Deixe-me ver.
Quando a ilha estiver em perigo, vá para a cidade.
Meus ancestrais dizem que devo ir!
Você vai nos ajudar?
Contem comigo!
Leomon entrou para a cidade!""")
}
AVISOS = [
    (48,[6746,6848],["Leomon veio aqui e perguntou muito sobre a cidade.","Parece que ele continua patrulhando a savana!"]),
    (42,[7160,7268],["Etemon veio falar em abrir uma loja bem legal.","Parece suspeito."])
]


def carregar(g):
    ev, npc, inicio, indices, fala = (g[k] for k in ("eventos","npc","inicio","indices","fala"))
    def trecho(a,k,atores,trad):
        s=ev(a)[k]
        offsets=[i for i,v in enumerate(s[:-1]) if v==26 and (s[i+1]&255 in range(0x81,0x89) or s[i+1]==1793)]
        assert len(offsets)==len(atores)==len(trad.splitlines()), (a,k,offsets)
        return [dict(ator=id, offset=inicio(a,k)+i*2,original=fala(s,i),texto=t)
                for id,i,t in zip(atores,offsets,trad.splitlines())]
    ataque=ev(3)[51]
    assert ataque[:5]==(25,0,242,77,12801) and indices(ataque,(30,7880,51305))
    assert indices(ev(76)[51],(28,196,38727,0,32071,1)) and indices(ev(76)[52],(28,338))
    assert indices(ev(78)[51],(25,0,248,65,196)) and indices(ev(78)[51],(25,36,630,1,24,764,25,41,374))
    assert len(indices(ev(113)[52],(40,374)))==2 and indices(ev(113)[52],(28,135))
    assert indices(ev(113)[51],(28,134))
    # O portão leste da praça exige Kunemon. MAYO08B tem o vão aberto.
    assert indices(ev(180)[53],(25,1,232)) and indices(ev(180)[53],(25,0,185))
    assert indices(ev(1)[51],(25,1,185)) and indices(ev(11)[53],(28,185))
    assert indices(g['ativar'](9)[1],(25,0,242,128,258))
    oferta=ev(9)[8]
    assert indices(oferta,(43,50000,0,40,365)) and indices(oferta,(42,50000,0))
    return dict(vendedor=npc(9,3)[0],preco=oferta[indices(oferta,(43,50000,0))[0]+1],
        venda=trecho(9,8,[162,0,162,162,162,162,162,0,162,0,162,162],"""Ei, você!
O que está fazendo aqui?
Ei, {jogador}!
Tentei montar um harém na cidade e me expulsaram!
Ouvi dizer que você anda bem de vida. Tenho uma coisa boa para vender!
É a valiosíssima Banana dourada.
São 50.000 Bits e não vendo fiado.
[X] Pagar    [C] Não pagar
Sua mochila já está cheia!
Opa! Estou carregando coisas demais.
Muito obrigado!
Vocês, humanos, deviam aproveitar melhor o dinheiro."""),
        minimo=ataque[4]>>8, dano=ataque[indices(ataque,(51305,))[0]-1]>>8,
        vitima=npc(76,0)[0], inimigo=npc(76,1)[0], heroi=npc(76,2)[0], mineiro=npc(114,0)[0],
        resgate=trecho(76,51,[0,151,0,166,0,166,151,166,166,151,0],"""O que foi?
SOCORRO!
Ele está em apuros! Tenho que ajudá-lo!
Enfrente alguém do seu tamanho!
Quem é aquele?
Você está bem?
Obrigado!
Chame quando estiver em perigo. Virei na mesma hora!
Até mais!
Ei, espere!
Parece um herói. Levou todo o mérito."""),
        pedra=trecho(113,52,[0,0,0,0,0,255],"""Ei, tem uma tabuleta de pedra aqui. Vamos ver...
Está escrito Leomon. Não consigo ler o resto.
Consigo entender o que falam, mas não o que escrevem...
Vamos levar.
Opa! Preciso liberar um espaço na mochila.
Peguei a Pedra de Leomon!"""),
        porta=trecho(3,81,[0,255,0],"""Há letras gravadas aqui.
Não tem ninguém em casa! Vá embora!
Será que alguém mora aqui?"""))
