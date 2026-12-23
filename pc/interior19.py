"""ROOM19 • Área 223, recepção da arena com bar, depois do Monte Infinito.

Nesta versão o balcão ocupa toda a ala oeste. A planta da arena, bilheteria,
escada, letreiros e acesso sul continuam com a mesma perspectiva de ROOM13.
As mudanças respeitam o piso útil de 82 (terminal), 83 e 84 (recrutados).
Gerar com python -B pc/interior19.py, sem gravar novamente a sala anterior.
"""
import struct
from interior_comum import *
from interior13 import piso,fundo,escada,recepcao,espetos

verde=0x40ed9c
resina=0x133f42
grafite=0x213041
amora=0x74213e
agua=0x43b8b2
jade=0x1e705e


def espeto():
    # Em ROOM19 resta o espeto direito. Aproveitamos a escultura da arena
    # original e a posicionamos ao lado da faixa 83, sem ocupar o gatilho.
    espetos()
    dados=bytes(scene._faces)
    apoios=bytes(scene._shadows)
    scene._faces.clear()
    scene._shadows.clear()
    for triag in struct.iter_unpack("<9fI",dados):
        a=list(triag)
        if max(a[0],a[3],a[6])<200:continue
        for j in (0,3,6):
            a[j]-=3
        scene._faces.extend(struct.pack("<9fI",*a))
    for x,y,z,w,h,o in struct.iter_unpack("<6f",apoios):
        if x>200:shadow(x-3,y,z,w,h,o)


def revestimento():
    # Lambris de metal sob a sombra do balcão, com a luz verde da prateleira.
    # A projeção acompanha a haste da grade lateral e os postes do minijogo.
    p=bilinear([(-16,319),(113,209),(152,427),(-16,469)])
    for j in range(70):
        for i in range(39):
            x,y,_=p((i+.5)/39,(j+.5)/70,0)
            r=max(0,1-abs(y+.83*x-315)/123)
            c=mix(0x223344,0x397e67,r**1.1)
            c=mix(c,0x3edc83,max(0,1-hypot((x-55)/108,(y-307)/72))*.48)
            placa(p,i/39,j/70,.0257,.01435,.13,tint(c,u(.966,1.033)))
    for j in range(6):
        percurso(p,[(0,j*.2),(1,j*.2)],.48,ferro,.26,5)
    # O primeiro painel termina acima das garrafas. O segundo fecha
    # o nicho vermelho atrás do acesso 51.
    for x,y,a,b in [(-8,269,106,169),(163,166,267,63)]:
        p=parede((x,y),(a,b),360,noite)
        for i in range(14):
            for j in range(37):
                for t in (0,1):
                    beam(p((i+t)/14,j*9,1.45),p((i+1-t)/14,j*9+9,1.45),
                         .52,aco if t else ferro,4)
        for z in (5,142,261):
            beam(p(0,z,2),p(1,z,2),3.5,ferro,8)
            for j in range(5):porca(*p(j/4,z,5),1.51,prata)
        for j in (0,1):
            beam(p(j,0,2),p(j,370,2),5.13,ferro)
            for k in (5,142,261):porca(*p(j,k,6),1.27,prata)
    for j in range(28):
        x=106+j*57/28
        y=215-.9*(x-106)
        c=mix(0x2773c7,0x8fffff,1-abs(j/28-.5)*2)
        quad((x,y,0),(x+2.1,y-1.89,0),(x+2.1,y-1.89,241),(x,y,241),c)
    for x,y in [(108,212),(163,164)]:
        beam((x,y,0),(x,y,241),2.1,ferro,8)
        beam((x+1,y+1,0),(x+1,y+1,241),.76,ceano,6)
    p=fachada(104,59,54,63,230,-39)
    quadro(p,.036,[noite,0xb539af,0x3868af])
    texto(p,"ICE",.16,.15,.68,.29,3,0x8fffff)
    texto(p,"GAME",.09,.54,.82,.3,3,branco)
    for j in range(6):
        roda(p,.128+.146*j,.916,.015,.013,4,ceano)


def garrafa(x,y,z,r,c,faixa=creme,rotulo=0):
    # Ombro arredondado, gargalo, cápsula e reflexo no vidro.
    h=3.42*r
    cylinder(x,y,z,.91*r,.31*r,tint(c,.73),14,top=r)
    cylinder(x,y,z+.31*r,r,2.58*r,c,14)
    cylinder(x,y,z+2.89*r,r,.53*r,c,14,top=.42*r)
    cylinder(x,y,z+h,.42*r,1.31*r,tint(c,.81),14)
    cylinder(x,y,z+4.66*r,.49*r,.42*r,ouro if not rotulo else prata,14)
    ring(x,y,z+.27*r,.98*r,r*.069,aco,14)
    cylinder(x,y,z+.79*r,r*1.017,1.57*r,faixa,16)
    if rotulo==0:
        for a in (.8,2.26):ring(x,y,z+a*r,r,.042*r,ouro,14)
        ball(x,y+.61*r,z+1.56*r,r*.376,r*.119,r*.54,c,10,5)
        ball(x,y+.68*r,z+1.72*r,r*.167,r*.082,r*.23,luz,8,4)
    else:
        for i in range(3):
            box(x,y+.59*r,z+(1.26+.26*i)*r,(1.04-i*.18)*r,.23,.073*r,c)
    for a,b in ((.41,.64),(2.52,2.92)):
        beam((x-.46*r,y+.54*r,z+a*r),(x-.46*r,y+.54*r,z+b*r),.063*r,branco,5)
    beam((x-.2*r,y+.242*r,z+3.47*r),(x-.2*r,y+.242*r,z+4.32*r),.07*r,gelo,6)


def taca(x,y,z,r=4.5,invertida=False):
    s=-1 if invertida else 1
    def haste(a,b,r,c,top=None):
        if s==1:cylinder(x,y,z+a,r,b-a,c,14,top=top)
        else:cylinder(x,y,z-b,r if top is None else top,b-a,c,14,top=r)
    haste(0,.71,r*.91,prata)
    haste(.7,1.24*r,.143*r,branco)
    haste(1.2*r,1.95*r,.23*r,aco,r)
    haste(1.95*r,2.76*r,r,ceano,r*.82)
    ring(x,y,z+s*2.76*r,r*.82,r*.069,branco,14)
    cylinder(x,y,z+s*2.76*r,.75*r,.17,0x2c626a,14)
    beam((x-.48*r,y+.48*r,z+s*2.5*r),(x-.51*r,y+.49*r,z+s*2.02*r),.41,branco)


def adega():
    # A garrafeira em diagonal fica atrás do espaço de MetalGreymon.
    pts=[(-18,281),(82,189),(113,212),(-15,327)]
    p=bilinear(pts)
    tabua(pts,0,53,resina)
    tabua(pts,53,6,ferro)
    tabua(pts,59,2,terra)
    for v0 in (.16,.48,.81):
        beam(p(0,v0,61),p(1,v0,61),.62,mel,5)
    for j in range(22):
        placa(p,j/22,.814,.041,.178,61.13,verde if j%2 else ceano)
        placa(p,j/22+.007,.847,.021,.089,61.23,branco)
    for z,r,c in [(48,1.82,0x168d60),(51,1.7,verde),(54,.94,0xcaffba)]:
        beam(p(0,1,z),p(1,1,z),r,c,8)
    for j in range(8):
        a=(.1+j*.116)
        x,y,_=p(a,1,0)
        taca(x,y+3,46.2,4.9,True)
        beam((x,y,47),(x+4,y+5,47),.67,aco)
    for i in range(8):
        x,y,z=p(.145+.102*i,.396,61)
        cor=(azul,jade,amora,menta,azul,vinho,jade,azul)[i]
        garrafa(x,y,z,5.2+(i%3)*.76,cor,creme if i%3!=2 else ceano,i%2)
    for j,i in enumerate((.14,.36,.54,.83)):
        x,y,z=p(i,.68,61)
        garrafa(x,y,z,5.53+j*.48,(jade,azul,vinho,jade)[j],gelo,j%2)
    # Medalha com brasão de taça sobre o balcão.
    p=fachada(49,109,35,49,182,-26)
    quadro(p,.047,[preto,ouro,terra,vinho])
    for x in (.32,.68):roda(p,x,.361,.131,.097,2.4,ouro)
    placa(p,.34,.26,.32,.28,2.71,luz)
    placa(p,.47,.49,.06,.23,2.8,ouro)
    placa(p,.31,.71,.38,.057,2.94,luz)
    for x in (.064,.94):
        for y in (.079,.92):roda(p,x,y,.024,.016,3.13,prata)


def balcao():
    # A curva assenta-se na lacuna da grade entre os gatilhos 82 e 84.
    # Patamar de madeira nas pontas, tampo metálico escovado junto às torneiras.
    perto=[(130,297),(150,317),(151,371),(68,430)]
    frente=[(159,294),(179,319),(193,384),(132,454)]
    for i in range(3):
        a,b=perto[i],perto[i+1]
        v0,v1=frente[i],frente[i+1]
        pts=[a,v0,v1,b]
        p=bilinear(pts)
        tabua(pts,0,37,grafite)
        tabua(pts,37,4,terra)
        tabua(pts,41,2.7,ouro)
        tabua(pts,43.7,3.6,ferro)
        for j in range(8):
            def painel(v,w,z):return p(1.007,(j+v)/8,w)
            placa(painel,.07,5,.86,27,.01,resina)
            for z in (7,30):porca(*painel(.5,z,0),1.32,aco)
        for z,r,c in [(4,1.36,cobre),(34,1.41,aco),(36,1.1,ceano),(46,.81,mel)]:
            beam(p(1,0,z),p(1,1,z),r,c,8)
        if i==1:
            # Reflexo âmbar do placar do torneio sobre o metal do tampo.
            for j in range(28):
                for k in range(31):
                    t,w=j/28,k/31
                    l=max(0,1-hypot((t-.57)*1.71,(w-.14)*1.6))
                    c=mix(0x52717a,0xe4c291,l)
                    placa(p,t,w,.03585,.03241,47.33,tint(c,u(.93,1.08)))
            for j in range(104):
                x,y=u(.02,.86),u(.02,.973)
                tri(p(x,y,47.45),p(x+.097,y+.012,47.45),p(x+.02,y+.015,47.45),pick([prata,aco,creme]))
        else:
            for j in range(7):
                def q(t,w,z):return p(t,(w+j)/7,z+47.34)
                madeira(q,tint(pinho,.75+.05*(j%4)),11)
        for t in (.059,.945):
            for w in (.05,.95):cylinder(*p(t,w,47.65),1.42,.6,ouro,8)
        shadow(*p(1,.5,.63),23,16,.43)
    for x,y in frente:
        cylinder(x,y,0,3.31,37,ferro,10)
        for z in (2,28):ring(x,y,z,3.35,.64,ouro)
    # Bandeja e dois chopeiros baixos, afastados do posto do atendente.
    chanfro(150,306,47.61,28,12,2.4,2.1,aco)
    box(150,306,50,25,10,.4,grafite)
    for x in (142,156):
        cylinder(x,305,50,3.6,1.44,cobre)
        cylinder(x,305,51.44,1.77,12,ouro)
        tubo([(x,305,63),(x+1,307,66),(x+6,312,66),(x+6,312,63)],1.4,prata)
        ball(x,305,67,2.34,1.63,3.83,laca if x==122 else verde)
    garrafa(161,364,48,7.61,jade,branco)
    taca(176,355,48)
    # Descanso de cortiça e moeda encaixada no tampo.
    cylinder(149,398,48,6,.31,cafe,16)
    ring(149,398,48.31,5.76,.27,mel)
    cylinder(147,398,48.5,2,.54,ouro,10)
    # Barril reforçado no canto da sala.
    x,y=29,462
    cylinder(x,y,0,17,49,aco,18,top=21)
    for z,r in [(2,17),(28,19.3),(48,21)]:
        ring(x,y,z,r,1.12,ferro)
    cylinder(x,y,49,21,.96,prata,18)
    cylinder(x-7,y,50,4.43,1.48,cobre,12)
    cylinder(x-7,y,52,2.9,.56,ferro,12)


def terminal():
    # Consulta agora no canto da adega, com os três botões luminosos.
    x,y=89,464
    shadow(x,y,.55,39,18,.52)
    for dx in (-26,26):
        for k in (-1,1):
            beam((x+dx,y+k*15,0),(x+dx*.87,y+k*11,36),2.64,terra,8)
        for h in (7,18,29):beam((x+dx,y-14,h),(x+dx,y+14,h),1.91,mel,7)
    chanfro(x,y,35,65,39,6,4,terra)
    chanfro(x,y,40,63,35,2,3,mel)
    chanfro(x,y,42,58,35,60,5,vinho)
    chanfro(x,y+2,43,56,37,59,4.5,laca)
    for i in range(5):
        box(x-14,y+21,61+i*4.4,15,1.52,1.47,vinho)
    p=fachada(86,411,25,26,109,-7)
    quadro(p,.057,[vinho,luz,preto,ceano])
    placa(p,.207,.23,.59,.111,1.67,gelo)
    for j in range(3):placa(p,.27,.46+j*.113,.408-.06*j,.046,2.27,azul)
    for i in range(3):
        a,b=x+i*9,y+21
        porca(a,b,54,2.53,ferro)
        ball(a,b+1.67,54,1.55,1.18,1.56,verde)
    for k in range(8):
        box(77,455+2.1*k,102,15,1,.26,vinho)
    for a in (-1,1):
        for b in (49,96):porca(x+22*a,y+20,b,1.31,prata)


def mesas():
    # Três bases cromadas nas ilhas 2x2 bloqueadas. O centro das tampas foi
    # recuado alguns pixels para que não encubra o chão ao norte de cada mesa.
    for x,y,n in [(449,377,0),(487,420,1),(348,441,2)]:
        shadow(x+7,y+3,.64,30,11,.6)
        cylinder(x,y,0,14,2,ferro,24)
        cylinder(x,y,2,13,4,aco,20,top=5)
        cylinder(x,y,6,4.6,9,prata,14)
        ring(x,y,6,5.74,.94,ouro)
        cylinder(x,y,14,5,4,ferro,18,top=17.3)
        cylinder(x,y,18,20,3.51,aco,22)
        cylinder(x,y,21.5,20.53,2.68,gelo,24)
        ring(x,y,21.9,20.5,.71,ouro,24)
        cylinder(x,y,24.18,18.93,.18,branco,24)
        box(x+2,y,24.42,23,11,.14,0xdac69d,.62)
        for i in range(2):
            a=x+2+i*6
            beam((a-6,y+6,24.86),(a+3,y-2,24.86),.81,aco,7)
            ball(a+4,y-2.5,24.94,1.59,1.44,.77,prata,9,4)
        if not n:
            cylinder(x-6,y-1,24.85,5.7,.44,menta,14)
            cylinder(x-6,y-1,25.41,4.9,.21,branco,14)
            ball(x-5.8,y-1.3,25.96,3.4,2.4,1.3,ouro,12,5)
            for dx,dy in ((-1,0),(1,.7),(0,-1)):ball(x-6+dx,y-1+dy,27.2,.44,.31,.33,terra,6,3)
        for j in range(n):
            a=x-6.1+13.53*j
            b=y+3-2.6*j
            cylinder(a,b,24.75,5.41,.62,cobre,16)
            cylinder(a,b,25.4,3.88,6.33,prata,14,top=4.26)
            ring(a,b,26.9,4,.37,azul,14)
            cylinder(a,b,31.73,3.62,.26,terra,14)
            ring(a,b,31.92,4.14,.47,gelo,14)
            tubo([(a+3,b,30.1),(a+5.52,b,30.67),
                   (a+5.52,b,27),(a+3.1,b,26)],.62,aco)


def montar():
    inicio(223,640,768)
    espeto()
    # Iluminação do placar, chapa do salão e escadas idênticas às de ROOM13.
    rng.seed(208)
    piso()
    fundo()
    escada()
    recepcao()
    rng.seed(223)
    revestimento()
    adega()
    balcao()
    terminal()
    mesas()
    salvar("interior19",640,768)


if __name__=='__main__':
    montar()
