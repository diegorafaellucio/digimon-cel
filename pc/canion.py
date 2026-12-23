"""Encontros fixos do cânion. A posição dos três combatentes vem dos
registradores 251, 252 e 253 antes de BATTLE (DG.SCN), inclusive os reservas."""
TEXTOS = {
    25: (726, 2172, """Ei, se querem passar por aqui, deixem tudo que têm!
Quanto tempo!
Vocês de novo!
É o que eu ia dizer! Foi fácil achar você. Pronto para perder?
Perder? Vou mostrar o que faço quando levo a sério!
Vamos resolver isso de uma vez!
Por que eu nunca consigo vencer?
O que houve? Não vai fugir?
Estou cansado demais.
...
Virei bandido porque achei que a ilha estava perdida. Comecei a fazer o que queria.
Você sabia que a ilha corria perigo?
Sim. Aí você apareceu. Seria ridículo começar a ajudar agora.
Não acho. Venha para a cidade.
Não posso. Ninguém vai me perdoar por tudo que fiz.
Ah, cale a boca e venha comigo!
Você pode ajudar! Todo mundo tem algo a oferecer.
!!!
Dá para salvar a ilha? Você vai salvar todos nós, certo?!
Claro! Sabe onde fica a cidade?
Sei! Estarei lá!
Ogremon entrou para a cidade!"""),
    127: (2, 764, """Você me salvou!
Então era você!
Perfeito!
O quê?
Eu ia para a sua cidade para aproveitar melhor o meu talento!
Que talento?
Não me conhece? Os Digimon dizem que eu sei de tudo!
Sério? Nunca ouvi falar.
Vou para a cidade.
Será que ela pode mesmo nos ajudar?
Até mais!
Shellmon entrou para a cidade!"""),
    142: (54, 3026, """Espere!
Por que eu esperaria?!
Ha, ha, ha!
Que susto!
Boa, Whamon!
Renda-se!
Argh!
Venha trabalhar na cidade. Assim pode compensar o que fez.
Está bem. Vou para a cidade.
Ha, ha! Era brincadeira. Tchau!
Droga, ele me enganou!
Pelo menos recuperamos a caverna.
Acho que a caverna está segura agora.
Você tem um bom coração. Um dia eles vão perceber que estavam errados.
Vou te dar meu tesouro. Está lá no fundo.
Espere! É o seu tesouro. Não posso aceitar.
Não preciso mais dele. Quero ir para sua cidade.
Então por que tivemos de recuperar a caverna...? Foi tudo em vão?
Desculpe, agora eu só quero ajudar.
Entendi. Obrigado, você é muito gentil.
Vou direto para a cidade. Quando quiser, posso te levar de barco.
Whamon entrou para a cidade!"""),
    129: (422, 1310, """Hmm...
Parece um ninho de pássaro. O que acha?
Ouvi um barulho.
Você é bom!
Então era o seu ninho.
Sim.
Desculpe por entrar sem pedir.
Não se preocupe.
Hein?
Já ouvi falar de você.
Não sabia que era famoso.
Você deve ser o único humano que restou na ilha.
Restou...? Já houve outros?
Não vai me convidar para a cidade?
Ah, sim! Quer vir para a cidade?
Está bem. Vamos ao trabalho. Segure firme!
Birdramon entrou para a cidade!"""),
    43: (820, 902, """Ouvi dizer que os bandidos atacam nesta estrada.
Vamos, {parceiro}.
Iuhuu!
Ha, ha!
Iáá!
Entreguem tudo que têm! Ou então...
Eu é que digo, rendam-se!
O quê?! Você...?
Não pode ser.
Chefe, o que vamos fazer?
Calma. Temos mais força e estamos em maior número. Peguem eles!
Um dia vou me vingar!
Olha como correm! Vão demorar para voltar."""),
    48: (370, 890, """Ei!
O quê?
Veio aqui para perder?
Essa é a minha fala!
Desta vez vou com tudo. Vou fazer você chorar!
Nossa!
Ah, não!
Droga!
O que é isso?
Até mais, seus bobos!
Droga, ele escapou!
Um elevador de fuga. Agora não adianta mais correr atrás."""),
    143: (1142, 1196, """Argh!
O quê?
Como?!
Chefe, estamos encrencados!
O que fazem aqui?
Impressionante. Você encontrou a nova fortaleza!
Vão cometer mais crimes?
Claro! He, he!
De jeito nenhum! Saiam desta caverna!
Agora vai ser diferente!
Chefe, é ele?
É. Vá!
O que é isso?!
Mestre WaruSeadramon! Acabe com eles, por favor!
Então esse é seu guarda-costas?
He, he! Acabou para você!
Droga!
Aaaah!
Não vou deixar você escapar!"""),
}
TEXTOS[128] = (888, 952, TEXTOS[43][2])
AVISOS = [
    (21,[2392,2488],["Birdramon veio trabalhar como mensageiro.","Parece uma boa ideia."]),
    (24,[5198,5332],["Whamon vai servir de balsa para a cidade.","Excelente!"]),
    (34,[6572,6672],["Ogremon veio vender a força dos braços.","Que olhar feroz!"]),
    (35,[2542,2660],["Shellmon quer instalar quadros de avisos.","Caminhamos para uma sociedade bem informada!"]),
]

def carregar(g):
    npc, ativar, ev, inicio, indices, un, exe = (g[k] for k in ("npc","ativar","eventos","inicio","indices","un","exe"))
    assert indices(ev(168)[5],(25,10,1537,24,3204,25,28,124))
    assert indices(ev(168)[5],(25,1,198,128,103,24,3014,25,28,197))
    assert indices(ev(36)[53],(28,103)) and indices(ev(37)[53],(28,180,29,181))
    assert indices(ev(48)[54],(29,180,28,181)) and indices(ev(39)[51],(28,182))
    assert indices(ativar(127)[1],(25,0,181,128,182,129,235))
    assert indices(ev(135)[81],(36427,15361)) and indices(ev(168)[55],(38987,65281,36427,15618))
    assert indices(ev(71)[51],(25,0,328)) or indices(ev(71)[51],(25,1,328))
    def lutador(a,k):
        n,b=npc(a,k)
        tab=un("16B",exe,0x9CEB4+52*b[0]+35)
        golpes=[255 if x==255 else tab[x-46] for x in b[22:26]]
        assert all(x==255 or x<121 for x in golpes)
        n["ficha"]=dict(pv=b[11],pm=b[12],atq=b[15],vel=b[17],int=b[18],bits=b[19],
                        golpes=golpes,pesos=b[26:30],**{"def":b[16]})
        return n
    grupos=[]
    for a,k,ids in [(43,51,[154,3,3]),(128,51,[154,3,3]),(48,52,[154,3,3]),
                    (143,51,[154,139,112]),(25,51,[3,3,154])]:
        s=ev(a)[k]
        i=indices(s,(39,103,1,102))[0]
        assert s[i-6:i:2]==(30,30,30) and [x%256 for x in s[i-5:i:2]]==[251,252,253]
        grupo=[lutador(a,(v>>8)-5) for v in s[i-5:i:2]]
        assert [n["id"] for n in grupo]==ids
        falas=list(g["falas"](dict(area=a,id=154),s,inicio(a,k))) if a!=25 else []
        for t in falas:
            j=(t["offset"]-inicio(a,k))//2
            if s[j-1]%256==27 and 5<=s[j-1]>>8<=10:
                t["ator"]=npc(a,(s[j-1]>>8)-5)[0]["id"]
        grupos.append(dict(area=a,grupo=grupo,falas=falas,batalha=inicio(a,k)+2*i))
    for a,flag in [(43,198),(48,175),(143,150),(25,234)]:
        assert indices(ev(a)[52 if a==48 else 51],(28,flag))
    baus=[]
    for area in (39,45,46,48,127,130,143,161,162):
        s=ev(area)[254]
        # FACT09 abre o acesso permanente antes de criar os baús.
        if area==161: assert s[:2]==(28,332)
        for i in range(2 if area==161 else 0,len(s),6):
            if s[i]%256!=117: break
            item,x,y,z,ang,flag=s[i:i+6]
            assert y==0 and (666<=flag<=683 or 714<=flag<=716)
            assinado=lambda x: x if x<32768 else x-65536
            baus.append(dict(area=area,item=item//256,flag=flag,p=g["ponto"](area,assinado(x),assinado(z))))
    assert len(baus)==15 and len(set(b["flag"] for b in baus))==14
    return dict(baus=baus,grupos=grupos,guarda=lutador(40,0),alto=npc(39,0)[0],gelo=npc(135,1)[0],
                porto=npc(152,4)[0],vila=npc(168,7)[0],barco=g["ponto"](142,1457,2916),
                cais=[[int(x),int(y)] for (y,x),c in __import__("numpy").ndenumerate(g["r"]["terrenos"][168].grade) if c==55])
