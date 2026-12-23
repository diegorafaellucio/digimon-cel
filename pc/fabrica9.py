"""Ponte sobre a chaminé da fábrica, FACT09 (161).
Gerar com python -B pc/fabrica9.py. As duas saídas e a travessia no fundo
têm o mesmo traçado na tela que a projeção da grade do disco.
"""
from math import sin,cos,pi,tau,hypot
from fabrica11 import (p, interp, duto, lampada, grade, tacha, rng, u, pick,
                       salvar, porca, ferro, estanho, mel, mix, noite)
escuro=noite
from scene import quad, tri, beam, box, ball, cylinder, ring, shadow, tint

aco,zinco,neve=0x4a6071,0x90a1ac,0xe7f0ee
lima,menta,alerta=0x79ff5c,0x63fcca,0xeaad41
grafite,verde,cobre=0x34435b,0x267468,0xb56a36


def parafuso(x,y,r,z=0):
    cylinder(x,y,z,r,1,noite,12)
    cylinder(x,y,z+1,r*.82,.43,aco,10)
    box(x,y,z+1.55,r*.26,r*.77,.4,noite,.68)
    box(x+r*.14,y+.07*r,z+1.59,r*.07,r*.64,.29,estanho,.68)


def iluminacao(x,y,c):
    # Reflexos largos de lâmpadas sobre a chapa polida. As posições são
    # contínuas de um segmento ao outro, inclusive na diagonal de encaixe.
    n=min(1,max(0,(x-185)/350))
    brilho=max(0,1-hypot(x-689,(y-265)*1.23)/188)**1.24
    brilho+=max(0,1-hypot(x-142,y-468)/201)**1.3
    brilho+=max(0,1-hypot(x-607,(y-53)*1.64)/112)**1.33
    base=tint(c,.81+n*.067+.03*sin(x*.026+y*.037))
    return mix(base,neve,.63*brilho)


def painel(a,b,c,d,tom,nu=9,nv=10,z=0,rebordo=True):
    def v(i,j,h=0):
        x,y=interp(interp(a,b,i/nu),interp(d,c,i/nu),j/nv)
        return x,y,z+h
    for i in range(nu):
        for j in range(nv):
            cor=iluminacao(*v(i+.5,j+.5)[:2],tom)
            quad(v(i,j),v(i+1,j),v(i+1,j+1),v(i,j+1),cor)
    if rebordo:
        for j in [0,nv]:
            beam(v(0,j),v(nu,j),.74,ferro,5)
        for i in [0,nu]:
            beam(v(i,0),v(i,nv),.76,ferro,5)


def friso(a,b,z,r,tom):
    beam((*a,z),(*b,z),r,tom,5)


def lateral(a,b,h):
    quad((*a,0),(*b,0),(*b,-h),(*a,-h),grafite)
    for z,r,c in [(-3,3,ferro),(-8,2,zinco),(-11,3,noite),(-15,1.5,aco)]:
        friso(a,b,z,r,c)


def exaustao(cx,cy,ax,ay,bx,by,n):
    def v(i,j,h):
        return cx+(i-.5)*ax+(j-.5)*bx,cy+(i-.5)*ay+(j-.5)*by,h
    for t,z,c in [(-.07,.25,ferro),(-.046,.62,zinco),(-.025,.79,aco),(.038,1.07,noite)]:
        quad(v(t,t,z),v(1-t,t,z),v(1-t,1-t,z),v(t,1-t,z),c)
    for i in range(n):
        k=i*(.85/n)+.07
        t=k+.41/n
        quad(v(.11,k,1.22),v(.89,k,1.22),v(.89,t,2.04),v(.11,t,2.04),aco)
        beam(v(.11,t,2.06),v(.89,t,2.06),.44,neve,5)
    for k in (.073,.93):
        beam(v(k,0,1.5),v(k,1,1.5),1.71,zinco,5)
        for t in (.06,.94):parafuso(*v(k,t,0)[:2],1.7,1.71)


def fosso():
    # Corte da fábrica em camadas. As superfícies inferiores recebem
    # profundidade negativa, deixando livres os pisos em z=0.
    for i in range(78):
        x=-19+i*13
        f=max(0,1-abs(x-269)/332)
        c=mix(0x122338,0x5d9a98,f*.78)
        quad(p(x,-30,-262),p(x+13,-30,-262),p(x+13,560,-262),p(x,560,-262),c)
    for x in [142,217,269,347,441]:
        duto([(x,-21,-181),(x+17,64,-173),(x+23,195,-166),(x+34,359,-159)],
             u(8,16),pick([0x57928a,0x396a6d,0x477b80]))
    for x in [99,157,193,356,371,405]:
        a=x+26
        beam(p(x,-80,-151),p(a,328,-151),6.1,0x366270,4)
        beam(p(x-2,-80,-146),p(a-2,328,-146),2.61,0x85b3a3,4)
    for k in range(11):
        y=k*37+7
        beam(p(266,y,-146),p(367,y-9,-146),4.84,0x558486,4)
        beam(p(266,y,-146),p(367,y+26,-146),2.89,0x38596a,4)
    for x,y,r in [(227,44,24),(404,81,45),(181,236,56),(273,261,35)]:
        beam(p(x,y,-158),p(x+6,y+r*.23,-122),r*.22,0x315767,10)
        ball(*p(x,y,-118),r*.21,r*.14,r*.19,0x649887,10,5)
        for i in range(12):
            a=tau*i/12
            def v(g,t,z):return p(x+r*cos(g)*t,y+.6*r*sin(g)*t,z)
            b=a+tau/12
            quad(v(a,.7,-124),v(a,1,-124),v(b,1,-124),v(b,.7,-124),0x427474)
            quad(v(a,.7,-124),v(a,.91,-121),v(a+.16,.95,-121),v(a+.13,.75,-124),0x629490)
            if i%3==0:beam(v(a,.09,-122),v(a,.77,-122),3,0x3d6e71,6)
    box(32,46,-126,122,166,297,0x142739)
    for x in (25,70,95):
        duto([(x,-15,-114),(x,253,-105),(x+16,348,-93)],13,0x254556)
        beam(p(x+1,23,-84),p(x+1,254,-84),2.85,0x68afa4)
    for i in range(9):
        x=117+2*i
        beam(p(x,121+i*22,-111),p(x+9,119+i*22,-94),8,aco,9)
        beam(p(x+8,119+i*22,-94),p(x+10,119+i*22,-92),6,0x78cfc4,9)
    for x,y in [(162,262),(295,56),(425,165),(537,139)]:
        lampada(x,y,-78,6,menta)
    # Carcaças e cabeça de um grande parafuso abaixo da travessia.
    for a,b,c,d in [((373,230),(526,206),(573,247),(383,261)),
                    ((428,194),(619,169),(661,219),(453,242))]:
        quad(p(*a,-78),p(*b,-78),p(*c,-78),p(*d,-78),aco)
        beam(p(*a,-78),p(*d,-78),4.12,ferro,5)
    parafuso(472,141,16,-76)
    for _ in range(202):
        x,y=u(98,522),u(0,288)
        r=u(.31,.96)
        tri(p(x-r,y,-51),p(x+r,y,-51),p(x,y-1.7*r,-51),pick([0x91d5bc,0x7dbab0,0x5aa498]))


def ponte():
    # Passagem sobre o vão até a plataforma sem saída a oeste.
    a,b,c,d=(218,78),(341,58),(392,188),(247,210)
    lateral(d,c,16)
    painel(a,b,c,d,0x364c5c,14,18)
    for de,ate in [(a,b),(d,c)]:
        friso(de,ate,1.1,1.5,aco)
    for x,y in [(232,86),(333,69),(259,200),(377,181)]:
        parafuso(x,y,3.48)
    for t in [1/3,2/3]:
        x,y=interp(a,d,t)
        X,Y=interp(b,c,t)
        friso((x,y),(X,Y),.11,.5,0x243d52)
    aa,bb,cc,dd=(348,104),(579,75),(608,112),(365,145)
    lateral(dd,cc,11)
    painel(aa,bb,cc,dd,grafite,22,6,.34)
    for l,r in [(aa,bb),(dd,cc)]:
        friso(l,r,.61,1.6,aco)
        for i in range(5):
            friso(interp(l,r,i/5+.06),interp(l,r,i/5+.14),1.96,.82,menta)
    for j in range(1,10):
        a=interp(aa,bb,j/10)
        b=interp(dd,cc,j/10)
        friso(a,b,.72,.58,ferro)
    for i in range(9):
        x,y=interp(dd,cc,.03+i*.115)
        parafuso(x+2,y-4,1.29,.44)


def base():
    # Roscas de fixação na espessura da plataforma e fitas de segurança
    # visíveis no recorte inferior, abaixo do plano de circulação.
    lateral((108,504),(594,417),151)
    lateral((593,417),(887,352),191)
    for i in range(15):
        x=131+i*32
        y=507-i*5.66
        box(x,y,-10,28,12,19,ferro)
        box(x,y+5,-13,25,8,14,zinco if i<7 else aco)
        box(x-14,y+8,-14,2,3.6,12,lima)
    for x,y in [(444,446),(699,391),(529,439)]:
        box(x,y,-65,48,21,105,aco)
        for i in range(7):
            z=-27-i*14
            quad((x-12,y+12,z),(x+12,y+12,z+10),(x+12,y+12,z-4),(x-12,y+12,z-14),
                 alerta if i%2 else noite)
    box(783,386,-87,122,21,144,grafite)
    for i in range(8):
        z=-37-i*13
        beam((738,399,z-8),(834,399,z+14),4.76,noite,8)
        beam((738,401,z-6),(834,401,z+16),1.3,aco,8)
    for i in range(4):
        x=449+i*50
        y=450-i*8
        box(x,y,-48,29,14,57,ferro)
        lampada(x,y+25,9,4.5,0xfe4336 if i==3 else menta)
    # Saída 111 na esquerda, passagem dentada e grelha da soleira.
    lateral((-17,458),(145,427),81)
    painel((-16,354),(141,332),(145,427),(-17,458),0xbac0c5)
    painel((-8,366),(87,351),(91,426),(-6,442),aco,z=.39)
    painel((-6,374),(81,360),(85,418),(-6,432),0x8196a4,z=.84)
    for j in range(10):
        box(111,344+9*j,.32,17,4,1.31,ferro,-.2)
    # Corredor de aço principal.
    a,b,c,d=(110,287),(507,224),(600,415),(117,506)
    painel(a,b,c,d,0x8696a3,42,24)
    for j in (.5,.97):
        friso(interp(a,d,j),interp(b,c,j),.47,.66,0x596469)
    for i in (.23,.68):
        friso(interp(a,b,i),interp(d,c,i),.41,.48,0x516377)
    for x,y in [(190,288),(187,369),(201,466),(439,423),(471,414),(471,239)]:
        parafuso(x,y,4.32)
    exaustao(154,379,48,-8,5,69,14)
    # Os três segmentos do cotovelo à direita preservam as posições dos
    # dois Guardromon e do Geremon que circula próximo à saída norte.
    painel((548,-15),(637,-22),(675,39),(562,51),0x9ca6a8)
    painel((514,32),(688,9),(801,110),(578,145),0x92a0a9,28,12)
    painel((575,141),(800,104),(879,176),(646,211),0x647c8e,27,12)
    painel((640,199),(878,169),(853,262),(660,281),0x708394,28,14,rebordo=False)
    painel((503,224),(856,172),(886,355),(594,416),0x788b99,39,22,rebordo=False)
    for j in range(17):
        t=j/17
        x,y=interp((506,225),(595,413),t)
        quad((x-8,y,.74),(x+14,y-3,.74),(x+19,y+8,.74),(x-3,y+11,.74),grafite)
        box(x+2,y+1,1.19,11.6,4.2,.87,aco,-.25)
    for j in (1,7,12,15):
        x,y=interp((506,225),(595,413),j/17)
        parafuso(x+3,y+3,3.44,1.02)
    for a,b in [((608,404),(851,351)),((578,145),(800,108)),((640,198),(844,164))]:
        friso(a,b,1.14,.89,ferro)
    for x,y in [(616,390),(813,349),(830,285),(735,132),(565,69),(676,24),(819,152)]:
        parafuso(x,y,3.66)
    exaustao(623,32,72,-7,13,22,6)


def colunas():
    for x,y,w in [(30,345,65),(864,116,88),(961,340,120)]:
        box(x,y-33,178,w,53,371,ferro)
        for i in range(5):
            box(x-w*.4+i*w*.2,y-5,172,w*.17,5,338,aco)
        for z,r,c in [(4,8,grafite),(12,7,lima),(17,7,escuro),(25,8,ferro),(94,2,estanho)]:
            box(x,y-26,z,w+11 if z<17 else w+2,62,r,c)
    # Coluna de luz à direita com a quina orientada como no original.
    for x,y in [(843,97),(887,287)]:
        for i in range(8):
            z=i*30
            box(x+29,y,z+13,57,28,29,grafite,.62)
        for z,r,c in [(2,5.1,noite),(8,3.35,lima),(13,4.1,ferro)]:
            box(x+32,y,z,79,35,r,c,.62)


if __name__=="__main__":
    rng.seed(16109)
    fosso()
    ponte()
    base()
    colunas()
    # O friso luminoso acompanha a travessia e as duas colunas verticais.
    for a,b in [((133,333),(156,329)),((630,391),(725,372)),((763,140),(817,131)),
                ((131,486),(199,474)),((270,456),(338,444))]:
        friso(a,b,.58,1.26,ferro)
        friso(interp(a,b,.1),interp(a,b,.91),1.78,.66,menta)
    for i in range(6):
        x=257+i*15
        y=187-i*2
        quad((x,y,.1),(x+7,y-1,.1),(x+11,y+4,.1),(x+4,y+5,.1),alerta if i%2 else noite)
    for i in range(8):
        x=666+i*12
        y=37+i*10
        quad((x,y,.11),(x+6,y+5,.11),(x+14,y+4,.11),(x+8,y-1,.11),0x63798a)
    for _ in range(86):
        x,y=u(198,483),u(287,411)
        dx=u(1,8)
        tri((x,y,.15),(x+dx,y-dx*.26,.15),(x+dx*.45,y+.41,.15),pick([0x8398a6,0x687e8c]))
    salvar("fabrica9",896,512)

