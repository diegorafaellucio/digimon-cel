"""Roteiros da Terra Gelada e do Santuário. Dados da edição norte-americana."""
AVISOS=[
 (23,[2058,2166],["Frigimon veio à cidade e falou em abrir uma lanchonete.","Adoro um bom lanche."]),
 (20,[4372,4488],["Angemon veio à cidade e falou em registrar as conversas.","Ele está por perto."]),
 (52,[5374,5498],["Mojyamon veio à cidade para abrir uma loja de variedades.","Mas a loja dele tem algo diferente."])
]
TEXTOS={
97:(40,1116,"""Ei, aquela estátua...
Ah!
Ufa, finalmente...
Você voltou à vida! Que bom!
Sou Angemon, um anjo que veio proteger vocês. Despertei para cumprir meu dever.
Do que ele está falando?
Conheço a verdade dos céus.
Ofereço minha alma para seguir os desígnios da terra.
O que isso quer dizer? Você vem para a cidade?
Tua missão é meu dever. Eu irei.
Desculpe, pode falar de um jeito que eu entenda?
Vou para a cidade. Continue se esforçando.
Entendi. Obrigado!
Angemon entrou para a cidade!"""),
137:(120,1092,"""Olá de novo.
O que aconteceu com o seu outro Digimon?
É o mesmo de antes.
É mesmo? Não entendo.
Vim pedir um favor. Quero que venha para a cidade.
O que tem lá para mim? Alguma coisa interessante?
Você pode abrir a loja que quiser.
Sempre quis fazer isso! Tudo bem, vou com vocês!
Ótimo! Então vamos agora.
Uma loja! Raspadinhas e sorvetes. Vai ser incrível!
Frigimon entrou para a cidade!
Esse Digimon não aguenta muito bem o frio!
Vou voltar depois!"""),
133:(454,746,"""Olá, {jogador}!
Ei, {jogador}!
Oi, {jogador}!
Obrigado por vir!
Olá, sou Mojyamon!
{jogador}, estou muito feliz! Você fez tanto por nós.
Decidi ir para a cidade. Vamos trabalhar juntos, está bem?
Mojyamon entrou para a cidade!""")
}
IGLU="""Onde estamos? Estou sonhando?
Quem é você? Onde está {parceiro}?
Calma. Meu nome é Frigimon. Esta é minha casa. Sou um Digimon de gelo e neve.
Encontrei vocês desmaiados na neve. Trouxe os dois para casa e cuidei de vocês.
Ah, {parceiro}! Ainda bem que você está bem.
Está me ouvindo? Se eu não tivesse encontrado vocês, já estariam mortos!
Ah, desculpe. Muito obrigado.
{parceiro}, até bati a cabeça quando você caiu de repente!
Seu Digimon não suporta o frio. Você foi imprudente!
Eu não sabia. Desculpe, {parceiro}.
Obrigado, Frigimon. Posso pedir mais um favor?
E se o seu Digimon cair de novo? É melhor voltar logo para casa!
Certo, entendi. Vou fazer {parceiro} evoluir.
Evoluir?"""

def carregar(g):
    npc,ev,ini,inds,exe,fala=(g[k] for k in ("npc","eventos","inicio","indices","exe","fala"))
    def linhas(a,k,pt,atores=None):
        s=ev(a)[k]
        pos=[i for i in inds(s,(26,)) if i+1<len(s) and s[i+1]>=255 and i<next((j for j in range(len(s)-1) if s[j:j+2]==(254,255)),len(s))]
        frases=pt.splitlines()
        assert len(frases)==len(pos),(a,k,pos)
        return [dict(ator=atores[j] if atores else 0, texto=t,original=fala(s,i),offset=ini(a,k)+i*2,final=False) for j,(i,t) in enumerate(zip(pos,frases))]
    assert inds(ev(92)[51],(25,8,621)) and inds(ev(94)[52],(25,1,133))
    assert inds(ev(97)[51],(28,324)) and inds(ev(97)[52],(28,323))
    assert inds(ev(102)[52],(28,322)) and inds(ev(137)[51],(28,133))
    marcos=next(m for m in g["MARCOS"] if m["flags"]==[252])["offsets"]
    trocas=[]
    # Duas tabelas paralelas de nove itens em SLUS_010.32.
    ofertas=exe[0xa0438:0xa0441]
    premios=exe[0xa0444:0xa044d]
    assert list(ofertas)==[44,41,69,39,65,17,9,1,62]
    assert list(premios)==[1,9,97,22,11,14,19,20,21]
    for i,(a,n) in enumerate([(134,1),(133,0),(133,1)]):
        p=npc(a,n)[0]
        s=ev(a)[p["evento"]]
        assert s[2]==5+3*i and inds(s,(30,249+256*i,612))
        fim=inds(s,(28,252,28,107+i,31,513))[0]
        assert ini(a,p["evento"])+2*(fim+4) in marcos
        trocas.append(dict(**p,primeira=s[2],partida=107+i,ofertas=list(ofertas[i*3:i*3+3]),premios=list(premios[i*3:i*3+3])))
    frio=[]
    for a in [*range(88,97),132,133,134,135]:
        k={88:53,92:52,93:53}.get(a,51)
        s=ev(a)[k][:73]
        assert s[:5]==(25,35,320,64,133) and inds(s,(23,203,51))
        ids=[v>>8 for v in s if v&255==103]
        assert len(ids)==(16 if a==134 else 17)
        frio.append(dict(area=a,celula=k,especies=ids))
    portais=[]
    for a,k in [(100,51),(101,52),(101,53),(101,54),(101,55),(102,51),(103,52),(103,53)]:
        t,p,end=ev(a)[k][:3]
        assert t&255==75 and p>>8==255 and end==254
        portais.append(dict(area=a,celula=k,destino=t>>8,entrada=p&255))
    assert inds(ev(99)[81],(30,254,30,246)) and inds(ev(99)[84],(30,1022,30,246))
    return dict(trocas=trocas,frio=frio,portais=portais,
        estatua=linhas(97,51,"Uau, parece viva!\nEla se mexe quando nos movemos. Espere!"),
        segredo=linhas(97,52,"O que foi, {parceiro}? Encontrou alguma coisa?\nMuito bem, {parceiro}!"),
        luz=linhas(102,52,"Essa luz está me cegando!\nChegou a hora de ajudar quem me procura. Recebam a bênção de minhas asas!\nDe onde veio essa voz?\nAh!\nA luz desapareceu. Não há mais nada aqui. Será que está lá em cima?",[0,254,0,0,0]),
        iglu=linhas(137,51,IGLU,[0,0,145,145,0,145,0,0,145,0,0,145,0,145]))
