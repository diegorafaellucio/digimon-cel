"""Terra congelada, FRZL01 da ilha. Gere com python -B pc/neve.py.

O eixo Y acompanha o chão da imagem de referência. A elevação é geométrica,
inclusive no paredão sob as pontes. As entradas vêm de FRZL01 no arquivo
da ilha e nenhuma regra de deslocamento é necessária para exibir a malha.
"""
from math import cos, sin, hypot, pi, tau, atan2
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(PC.parent/'src/maps'))
import scene
from scene import tri, quad, shadow, beam, cylinder, ring, ball, box, tint

rng = Random(41188)
u, pick, num = rng.uniform, rng.choice, rng.randint
branco, neve, gelo, azul, sombra = 0xf5faff,0xd9ecff,0x9bc6e7,0x527fa6,0x223959
preto, marinho, ferro, patina = 0x1c2034,0x25374a,0x475868,0x377888
laranja, ouro, latao, cobre = 0xff752e,0xffdc76,0xe69d42,0xab5d32


def mix(a,b,t):
    t=max(0,min(1,t))
    return sum(round(((a>>i)&255)*(1-t)+((b>>i)&255)*t)<<i for i in (0,8,16))


def ponto(v,w,t):
    return tuple(a+(b-a)*t for a,b in zip(v,w))


def faixa(p, q, cor, variacao=.05):
    for i in range(len(p)):
        c=tint(cor,u(1-variacao,1+variacao))
        quad(p[i-1],p[i],q[i],q[i-1],c)


def tufo(x,y,z,r,d,h,cor=neve,n=12):
    """Floco arredondado, em camadas de sombra azul, miolo e crosta."""
    t=u(0,tau)
    base=[]
    for i in range(n):
        a=t+tau*(i+u(-.14,.14))/n
        base.append((cos(a)*u(.88,1.1),sin(a)*u(.9,1.11),u(.86,1.12)))
    anterior=[]
    for w,l,c in [(1,-.11,azul),(.93,.36,mix(cor,gelo,.52)),
                  (.69,.78,cor),(.32,.97,mix(cor,branco,.63))]:
        anel=[(x+r*a*w,y+d*b*w,z+h*k*l) for a,b,k in base]
        if anterior:
            faixa(anterior,anel,c,.021)
        anterior=anel
    for i in range(n):
        tri(anel[i-1],anel[i],(x-r*.04,y,z+h*1.06),mix(cor,branco,.75))


def cristal(x,y,z,h,r):
    # Estalactites azuladas com arestas luminosas e ponta deslocada.
    ponta=(x+u(-.25,.25)*r,y+u(-.15,.15)*r,z-h)
    n=6
    a=[(x+r*cos(i*tau/n),y+.6*r*sin(i*tau/n),z) for i in range(n)]
    b=[ponto(v,ponta,u(.22,.46)) for v in a]
    for i in range(n):
        c=[0x6ab5d3,0x9de7f0,0xe9ffff,0x70bbd8,0x417494,0x4776ad][i]
        quad(a[i-1],a[i],b[i],b[i-1],tint(c,.95))
        tri(b[i-1],b[i],ponta,c)
    tri(a[1],a[2],ponto(b[1],ponta,.62),branco)


def borda(x):
    return (370+26*sin(x*.005-1.1)+8*sin(.018*x-1.8)
            +4*cos(.067*x)+3*sin(.124*x)+1.5*cos(.217*x))


def abismo():
    # Aro irregular de basalto. As encostas debaixo do caminho ficam de
    # verdade abaixo do plano dos pés e aceitam as sombras do tabuleiro.
    xs=[-36+i*8 for i in range(108)]
    for x,X in zip(xs,xs[1:]):
        y,Y=borda(x),borda(X)
        quad((x,y,-1),(X,Y,-1),(X,Y,-430),(x,y,-430),0x233552)
    for i in range(50):
        x=-29+i*17+u(-7,7)
        w=u(10,22)
        y=borda(x)-3
        ang=u(-.7,.7)
        a=[ang+j*tau/7+u(-.14,.14) for j in range(7)]
        top=None
        for k,d in enumerate((1,13,39,73,136,193,218,287,365,398)):
            r=w*(1.1 if k==0 else u(.9,1.6))
            dx,dy=u(-3,3),u(-3,4)
            anel=[(x+dx+r*cos(v),y+dy+.58*r*sin(v),-d-u(0,2 if k==0 else 12)) for v in a]
            if top:
                c=pick([0x635970,0x566381,0x465275,0x4e506a,0x666174,0x485274])
                c=mix(c,0x27324e,min(1,d/180)*.69)
                c=mix(c,0x7198bd,(d-207)/250)
                faixa(top,anel,c,.2)
            else:
                for j in range(7):
                    tri(anel[j-1],anel[j],(x,y,-1),pick([0x877984,0x857680,0x777080]))
            top=anel
        if i%6 in (1,3):
            z=-u(35,245)
            tufo(x,y+.52*w,z,w,.61*w,5,0xa0c0e1,7)
            for _ in range(num(3,7)):
                cristal(x+u(-w*.78,w*.78),y+.95*w,z+1,u(7,38),u(1.4,4))
        if i%3==2:
            tufo(x,y+3,.2,w*.79,w*.32,u(1,4),0xadc5e3,7)
            for _ in range(num(2,5)):
                cristal(x+u(-5,5),y+w*.63,0,u(8,36),u(1.7,4))


def nivel(x,y):
    # Margens de neve marcadas à mão pela silhueta do caminho do mapa.
    esq=[(-10,441),(97,449),(153,402),(188,337),(226,239),(261,150),
         (310,80),(344,-30),(460,-80)]
    dir=[(-10,588),(80,535),(150,542),(182,515),(212,591),(244,671),
         (291,654),(323,598),(346,749),(393,819),(460,819)]
    def margem(v):
        for (a,b),(c,d) in zip(v,v[1:]):
            if y<c:
                return b+(d-b)*(y-a)/(c-a)
        return v[-1][1]
    dist=min(x-margem(esq),margem(dir)-x,hypot(x-330,(y-245)*2.6)-72)
    return dist+4*sin(.14*x+.16*y)+3*cos(.07*x-.21*y)


def cor_solo(x,y):
    d=nivel(x,y)
    v=.52+.15*sin(x*.044+y*.055)+.1*sin(.124*x+.31*y)+.1*sin(.082*x-.057*y)
    v+=.095*cos(y*.061+.084*x)+u(-.13,.13)
    terr=mix(0x634952,0xd5a581,v)
    terr=mix(terr,0x776c7a,.31+.13*sin(.106*x+.08*y))
    terr=mix(terr,0xea9940,(1-hypot((x-450)/81,(y-304)/46))*.91)
    snow=mix(0x8db4da,0xe8f4ff,.42+v*.55)
    return mix(mix(terr,snow,.45-d/27),0x93bddd,(176-y)/124)


def caminho():
    # A neve distante funde-se com o céu sem recortar a passagem norte.
    p=[]
    for j in range(80):
        t=j/79
        q=[]
        for i in range(104):
            x=-24+i*8+u(-1.8,1.8)
            y=-12+(borda(x)+19)*t
            if j<79:
                y+=u(-1.45,1.45)
            q.append((x,y,0.))
        if p:
            for k in range(1,len(q)):
                a,b,c,d=p[k-1],p[k],q[k],q[k-1]
                if rng.random()<.5:
                    a,b,c,d=b,c,d,a
                for f in [(a,b,c),(c,d,a)]:
                    x,y,_=map(lambda v:sum(v)/3,zip(*f))
                    tri(*f,cor_solo(x,y))
        p=q
    for i in range(3450):
        x,y=u(0,768),u(25,407)
        if y>borda(x)-3:
            continue
        d=nivel(x,y)
        w=u(.4,5)
        c=pick([0x91bcdb,0xa4c6eb,0xcce4f4,0xe8eadc,0xe0eaff])
        if d>10 and y>133 and rng.random()>.09:
            c=pick([0xb8977f,0xc5a07f,0x6d585e,0x85696a,0x755962])
        if i%19==0:
            ball(x,y,.28,.77*w,.43*w,.4*w,c,5,2)
        else:
            tri((x-w,y,.06),(x+w,y+.07*w,.06),(x-.54*w,y+.36*w,.06),c)
    # Pegadas que se bifurcam antes da fornalha.
    for inicio,fim,n in [((181,354),(380,334),19),((414,335),(609,379),16),
                          ((382,294),(429,176),15),((421,177),(463,119),9)]:
        a=atan2(fim[1]-inicio[1],fim[0]-inicio[0])
        for i in range(n):
            x,y=ponto(inicio,fim,i/n)
            s=4 if i%2 else -4
            x+=s*sin(a)+u(-1,1)
            y-=s*cos(a)+u(-1,1)
            box(x,y,.08,u(4,7),2,.12,pick([0x655461,0x78656c,0x655665]),a)
            box(x+4.7*cos(a),y+2.8*sin(a),.09,2,2,.14,0x87706c,a)

def ponte(esq):
    if esq:
        p,q=(144,342),(256,380)
        a,b=(-104,428),(-68,486)
        n=24
    else:
        p,q=(706,375),(543,399)
        a,b=(914,490),(834,595)
        n=25
    def local(t,v,z):
        x,y=ponto(ponto(p,a,t),ponto(q,b,t),v)
        return x,y+sin(pi*t)*6.4,z
    # Longarinas e suportes, com bordas de aço pintado.
    quad(*(local(t,v,-6) for t,v in [(0,0),(1,0),(1,1),(0,1)]),preto)
    for s in [.07,.91]:
        for i in range(n):
            beam(local(i/n,s,-6),local((i+1)/n,s,-6),5,marinho,6)
    for j in range(n):
        t,T=(j+.015)/n,(j+.947)/n
        e,E=u(-.017,.003),u(.985,1.018)
        z=u(.18,.87)
        c=tint(pick([0x776054,0xa47856,0x97715b,0x896555,0x86593e]),u(.91,1.04))
        if (not esq and j<12) or j<5:
            c=mix(c,0x82a8bd,u(.39,.86))
        pontos=[(t,e),(T,e),(T,E),(t,E)]
        topo=[local(*v,z) for v in pontos]
        faixa(topo,[local(*v,-4) for v in pontos],0x422f39)
        quad(*topo,c)
        for k in range(7):
            x=u(t,T)
            i=u(e,.84)
            v=u(.06,.31)
            tri(local(x,i,z+.06),local(x+.0037,i,z+.06),
                local(x+.001,min(E,i+v),z+.06),tint(c,u(.72,1.34)))
        for k in (.095,.91):
            cylinder(*local((t+T)/2,k,z+.16),1.46,.36,marinho,7)
            cylinder(*local((t+T)/2,k,z+.54),.87,.19,0xa5abab,6)
        if j in [1,8,17]:
            for i in [.071,.874]:
                quad(local(t,i,z+.25),local(T,i,z+.25),local(T,i+.062,z+.25),
                     local(t,i+.062,z+.25),latao)
        if j<11:
            for k in range(num(2,5)):
                x,y,_=local(t,u(.01,.92),z)
                tufo(x,y,z,u(2,10),u(1.3,3),u(.53,1.87),0xbed8ec,7)
            if j<8:
                x,y,_=local(t,1,0)
                tufo(x,y,.24,u(9,17),u(3,8),u(3,6))
                cristal(x,y+3,1.8,u(22,76),u(3,6.5))
                cristal(x-3.2,y+1,-1,u(9,24),u(1.5,2.9))
    for v in (.06,.94):
        x,y,_=local(0,v,0)
        tufo(x,y,.11,26,9,4.3)
        cylinder(x,y,0,5.7,9,marinho,9)
        cylinder(x,y,6,6.1,2.2,latao,9)
        tufo(x,y,9,6,4.3,2)
        shadow(x,y,.02,13,6,.45)


def raiz(x,y,z,s,c):
    for j in range(5):
        a=tau*j/5
        beam((x,y,z+27*s),(x+20*s*cos(a),y+11*s*sin(a),z-2),
             s*5.6,c,6,s*2.1)


def arvore(x,y,s,dist=0,z=0):
    """Galhos recursivos cobertos só de um lado, deixando ler a casca."""
    c=mix(pick([0x523d3f,0x755043,0x563939,0x453742,0x624241]),0x7896b9,dist)
    shadow(x+4*s,y,z+.03,s*28,s*12,.53)
    if s>.37:
        raiz(x,y,z,s,c)
    def galho(a,comp,r,ang,prof,vert=0):
        l=comp*u(.87,1.15)
        b=(a[0]+sin(ang)*l,a[1]+u(-.112,.10)*l,a[2]+cos(ang)*l)
        j=8 if r>5 else 5
        topo=r*(.70 if prof else .04)
        meio=ponto(a,b,.48)
        m=(meio[0]+l*u(-.052,.052),meio[1]+l*u(-.025,.025),meio[2])
        for g,h,ra,rb in [(a,m,r,r*.9),(m,b,r*.9,topo)]:
            beam(g,h,ra,c,j,rb)
            if ra>4:
                for _ in range(3):
                    p=u(.14,.89)
                    q=(ra-u(.38,.56))*pick([-.46,-.15,.28,.58])
                    X,Y,Z=ponto(g,h,p)
                    start=(X+q,Y+.56*ra,Z)
                    beam(start,(X+q+(h[0]-g[0])*.28,Y+.54*ra,Z+(h[2]-g[2])*.28),
                         ra*.068,tint(c,pick([.62,1.72])),4,.1)
            if (abs(ang)>.49 and r>1.2) or (r>3 and rng.random()<.31):
                v=-cos(ang)*(1 if ang>0 else -1)
                def cume(p,d):
                    return p[0]+v*d*.93,p[1]+d*.07,p[2]+abs(sin(ang))*d
                topo1,topo2=cume(g,ra),cume(h,rb)
                beam(topo1,topo2,max(.46,ra*.414),neve,5,max(.29,rb*.39))
                if ra>4 and rng.random()<.25:
                    cristal(*ponto(topo1,topo2,.43),u(6,14),1.34)
        if prof==0:
            return
        galho(b,comp*u(.64,.84),r*.71,ang*.85+u(-.34,.34),prof-1,vert)
        lado=pick([-1,1])
        galho(b,comp*u(.56,.9),r*u(.42,.66),ang*.80+lado*u(.41,.86),prof-1)
        if prof>2 and vert:
            galho(ponto(m,b,.55),comp*.79,r*.51,ang-lado*u(.68,1.05),prof-2)
    galho((x,y,z),s*84,s*(9.4 if s>1.3 else 7.4),u(-.19,.19),
          4 if s>.8 else (3 if s>.39 else 2),1)


def arbustos():
    # Renques de arvorezinhas, já no limite da névoa nos fundos.
    for i in range(43):
        x,y=u(335,598),u(90,105)
        h=u(22,69)
        cor=pick([0x87a4c6,0x89a9be,0x9ab8c3])
        a,b=(x,y,1),(x+u(-5,5),y,h)
        beam(a,b,u(.86,1.51),cor,4,.19)
        for j in range(6):
            p=ponto(a,b,u(.27,.86))
            lado=1 if j%2 else -1
            q=(p[0]+lado*u(4,19),y,h+u(-5,11))
            beam(p,q,.73,cor,4,.09)
    # Fios curvos de capim seco emergindo das bordas mais baixas.
    for X,Y in [(285,213),(194,250),(227,229),(309,271),(332,275),
                (480,115),(610,211),(647,307),(115,284),(549,191),(72,312)]:
        for j in range(5):
            x,y=X+u(-12,12),Y+u(-4,4)
            for _ in range(num(4,7)):
                p=x+u(-1,1),y,.34
                h=u(4,14)
                q=p[0]+u(-7,7),y+u(-1,1),h
                c=pick([0xb89161,0x995147,0x6d5254,0xefca8b])
                tri(p,(p[0]+1.4,y,.34),q,c)
                if rng.random()<.34:
                    beam(q,(q[0]+.9,y,h+2.3),.68,neve,5,.33)
            tufo(x,y,.1,u(2,7),1.93,u(1,2.3),0xc1d3ef,7)


def bosque():
    # Ao longe, clarear os troncos na névoa azul do caminho para o norte.
    for i in range(16):
        x=i*56+u(-21,14)
        y=u(40,81)
        tufo(x,y,0,u(68,124),u(25,51),u(48,144),0xa7c9e0)
    for _ in range(52):
        x,y=u(-5,784),u(62,102)
        arvore(x,y,u(.15,.3),.91)
    for k in range(55):
        x,y=u(-29,803),u(85,176)
        if nivel(x,y)>-16:
            continue
        tufo(x,y,.08,u(37,85),u(24,45),u(7,19))
        if k%2==0:
            arvore(x,y+8,u(.36,.69),u(.5,.86),6)
    for x,y,w,d,h in [
        (-15,195,129,58,38),(35,252,135,43,32),(12,287,103,47,30),
        (97,233,125,36,23),(182,209,80,32,25),(240,180,84,43,32),
        (288,152,76,38,35),(342,140,68,34,22),(406,119,51,25,21),
        (715,159,170,54,38),(617,132,89,35,28),(586,114,50,25,29),
        (555,188,37,10,5),(606,198,51,11,7),(646,212,57,12,6),
        (742,261,100,40,39),(694,246,46,20,15),(729,314,92,30,19),
        (638,321,42,9,6),(318,254,78,18,12),(365,243,53,14,8)]:
        tufo(x,y,.08,w,d,h)
        for _ in range(5):
            a=u(.1,pi)
            X,Y=x+cos(a)*w*.84,y+sin(a)*d*.90
            tufo(X,Y,.12,w*u(.12,.35),d*u(.17,.41),h*u(.22,.54))
    for x,y,s in [(13,191,.94),(47,198,.84),(75,177,.46),(122,163,.78),
                  (150,154,1.04),(172,130,.96),(221,157,.83),(274,113,.78),
                  (558,107,.72),(585,127,.85),(612,152,.94),(656,133,.78),
                  (697,258,1.21),(735,261,1.08),(754,163,1.01),(702,126,.77)]:
        arvore(x,y,s,u(.02,.36),4)
    for x,y,s in [(518,191,12),(112,284,26),(267,211,23),(628,319,25),
                  (300,274,21),(622,363,9),(552,398,25),(252,376,19)]:
        tufo(x,y,.11,s,.38*s,4)
    arvore(350,239,1.38,0,3)
    # Galhos baixos da árvore central, onde a neve parou de derreter.
    for pontos in [[(349,241,76),(331,241,95),(303,241,116),(290,241,139)],
                   [(334,245,129),(372,232,143),(407,238,157),(425,239,170)]]:
        for k,(p,q) in enumerate(zip(pontos,pontos[1:])):
            r=5.9-1.77*k
            beam(p,q,r,0x593c39,8,max(.62,r-1.8))
            beam((p[0],p[1],p[2]+r*.83),(q[0],q[1],q[2]+r*.68),
                 r*.5,neve,6,.25*r)
        X,Y,Z=pontos[1]
        d=1 if X>350 else -1
        beam((X,Y,Z),(X+d*8,Y,Z+28),2.45,0x51363a,6,.56)
        beam((X+d*7,Y,Z+24),(X+d*15,Y,Z+29),1.1,0x51363a,5,.14)
    for x,y in [(355,242),(125,166),(58,191),(700,255),(730,255),(206,177)]:
        for _ in range(6):
            tufo(x+u(-20,20),y+u(0,8),8,u(4,16),u(3,6),u(2,8))



def rebite(x,y,z,r=.95):
    beam((x,y,z),(x,y+1,z),r,preto,8)
    beam((x,y+1,z),(x,y+1.45,z),.75*r,ouro,6,.57*r)


def detalhes_cano(p,r,tipo):
    x,y,z=p
    if tipo=='horizontal':
        beam((x-1.3,y,z),(x+1.3,y,z),r+1.4,preto,12)
        beam((x-.74,y,z),(x+.74,y,z),r+1.76,latao,12)
    else:
        cylinder(x,y,z-2.5,r+1.5,5,preto,16)
        cylinder(x,y,z-1.45,r+1.9,2.9,tint(latao,.81),16)
        cylinder(x,y,z+1.32,r+1.96,.63,ouro,16)
        for i in range(3):
            a=.58+i*.98
            rebite(x+(r+1.76)*cos(a),y+.6*(r+1.76)*sin(a),z,.82)


def fornalha():
    x,y=451,291
    shadow(x,y,.17,55,25,.52)
    shadow(x,y,.11,36,23,.61)
    # Chaminé com cotovelo curvo de cobre, soldas e tiragem superior.
    a=(467,283,23)
    b=(492,283,23)
    beam(a,b,9,0x5b4540,14)
    detalhes_cano((486,283,23),9,'horizontal')
    for i in range(1,10):
        t=i*pi/18
        p=(492+15*sin(t),283,23+15*(1-cos(t)))
        beam(b,p,9.05,0x724733,14)
        b=p
    cylinder(507,283,38,9.1,100,0x6c4737,18)
    for dx in [-5,-3]:
        beam((507+dx,287.6,46),(507+dx,287.6,136),.77,0xac6b45,5)
    for z in [47,90,133]:
        detalhes_cano((507,283,z),9,'vertical')
    cylinder(507,283,136,11,5,ferro,20)
    cylinder(507,283,141,12,6,preto,20)
    for k in range(7):
        a=tau*k/7
        cylinder(507+10*cos(a),283+6*sin(a),141,1.34,11,cobre,7)
    cylinder(507,283,150,17.8,3,marinho,24)
    cylinder(507,283,153,18,4.7,0x8f5131,24,8)
    cylinder(507,283,154.2,16,1.08,latao,24)
    cylinder(507,283,157.5,8.1,1.3,preto,24)
    # Saia, corpo em ferro fundido e anéis de reforço.
    for a,b,h,r,cor in [
        (34,34,0,4,preto),(33,29,4,4,ferro),(29,29,8,33,0x5c4140),
        (30,35,41,4,0x4a3840),(37,39,44,7,preto),(39,36,51,5,0x985034),
        (35,23,56,70,0x724731),(26,26,126,4,0x3c3340),(23,20,130,2,0x804837),
        (17,17,132,4,preto)]:
        cylinder(x,y,h,a,r,cor,32,b)
    for r,z,cor in [(33.6,3,0x90503a),(29,9,latao),(29.6,40,latao),
                    (38,49,cobre),(36.25,55,latao),(26,126,latao),(17,136,cobre)]:
        ring(x,y,z,r,1.28,cor,32)
    for j in range(19):
        a=tau*j/19
        if j%2==0:
            cylinder(x+17*cos(a),y+10.2*sin(a),133,2.62,6.25,ferro,6)
        for z,r in [(48,38),(60,34.6),(121,24.72)]:
            rebite(x+r*cos(a),y+.6*r*sin(a),z,1.36)
        if j%3==0:
            beam((x+35*cos(a),y+21*sin(a),56),(x+23*cos(a),y+14*sin(a),125),
                 1.27,0x462e32,6,1.03)
    # Círculo do termômetro, vidro e agulha.
    for i,(r,cor) in enumerate([(11,preto),(9.7,latao),(8,0x452e36),(7.3,0xffe4a9)]):
        beam((x,307+i,91),(x,308+i,91),r,cor,28)
    for j in range(7):
        a=(j-3)*.6
        beam((x+5*sin(a),311.26,91+5*cos(a)),(x+6.3*sin(a),311.26,91+6.3*cos(a)),
             .41,0x922326 if j>4 else preto,5)
    beam((x,311.5,91),(x+3.47,311.5,94.5),.87,0xec4026,5,.42)
    rebite(x,311.5,91,1.28)
    # Porta com grelha, brasas e chamas em várias camadas.
    box(x,307.7,25.5,37,6,31,preto)
    box(x,311,25.4,33.5,.55,27,0xf33112)
    for i in range(7):
        X=x-14+i*4.6
        h=pick([29,36,38])
        tri((X-4,311.45,14),(X+5,311.45,14),(X+1,311.45,h),0xff6415)
        tri((X-3,311.69,15),(X+4,311.69,15),(X-1,311.69,h-5),0xffae18)
        tri((X-1.9,311.83,15.5),(X+2.4,311.83,15.5),(X-1,311.83,h-10),0xffee63)
    for s in [-1,1]:
        box(x+17*s,312.5,25,4.64,3,34,0x482d31)
        box(x+17*s,314.1,25,2.6,.86,33,latao)
        box(x,312.5,25+14*s,35,4,5.4,preto)
        box(x,314.7,25+14*s,35,1.3,1.7,cobre)
        for j in [-1,1]:
            rebite(x+17*s,315,25+13*j,1.38)
    for i in range(-1,2):
        box(x+i*8,312,25,3.01,2,25,marinho)
        box(x+i*8-.99,313.1,25,.7,.6,24,0xb9663b)
    for j in range(2):
        box(x+20,310,18+j*14,5,4,5,ferro)
        cylinder(x+20,310,14.3+j*14,1.78,7.6,latao,9)
    # Cinzas e pequenas pedras espalhadas ao redor da base.
    for j in range(40):
        a=u(-.03,pi+.1)
        r=u(31,47)
        w=u(.58,3.1)
        ball(x+r*cos(a),y+r*.64*sin(a),.19,w,.52*w,.6*w,
             pick([0x432f36,0x5a4550,0x87705b,0x733d2e]),6,3)


def grade():
    # Duto enterrado no banco esquerdo.
    x,y,a=130,231,-.34
    def p(i,j,k):
        return x+i*cos(a)-j*sin(a),y+.6*(i*sin(a)+j*cos(a)),k
    def chapa(i,j,k,w,d,h,c):
        box(*p(i,j,k),w,d*.6,h,c,a)
    chapa(-9,-17,31,123,40,62,0x7999aa)
    chapa(13,4,31,105,5,56,marinho)
    chapa(13,7,31,100,2,52,preto)
    for i in range(10):
        z=9+i*4.92
        chapa(13,10,z,96,6.3,2.4,0x43647d)
        chapa(13,12.85,z+1.1,96,1.35,.81,0x94b1b7)
    for s in (-1,1):
        chapa(13+52*s,7,30,5,11,60,0x588495)
        chapa(13+53*s,12,30,2,1.5,60,0x79acb7)
        chapa(13,8,30+28*s,110,9,4.6,0x45697d)
        for i in range(5):
            X,Y,Z=p(13+52*s,13.1,6+12*i)
            rebite(X,Y,Z,1.16)
    chapa(-4,-7,64,141,47,8,0xa4c6d4)
    chapa(-5,-6,69,143,51,6,neve)
    for i in range(18):
        X,Y,Z=p(7*i-65,u(-16,9),72)
        tufo(X,Y,Z,u(12,26),u(7,11),u(2,7))
        if i in [4,6,15,16]:
            cristal(*p(i*7-66,17.7,68),u(8,15),1.75)
    for i in [-29,20,43]:
        X,Y,Z=p(i,14,0)
        tufo(X,Y,Z,30,9,8)


def placa():
    # Marcador com seta de trilha e aviso triangular, atrás da árvore.
    for x in (366,407):
        box(x,188,24,4,3,48,0x46576a)
    for i,(w,h,cor) in enumerate([(51,41,preto),(49,39,0x748e95),(44,34,0xb2c7c8)]):
        box(387,188+i,26,w,1.99,h,cor)
    for i in range(4):
        box(393+i*3.6,192,29,1,.72,11 if i%2 else 15,marinho)
    for z in (15,36):
        box(398,192,z,15,.7,1,patina)
    for s in (-1,1):
        beam((381,192,37),(381+7*s,192,22),1.1,0xbd4933,6)
    box(381,192,21,16,1,2,0xbd4933)
    box(381,192,29,1.6,1,5,preto)
    rebite(381,192,24)
    for j in range(5):
        tufo(368+9*j,189,46,10,3,2.6)
    # Tampa de inspeção na entrada da ponte oriental.
    shadow(660,361,.09,37,13,.56)
    cylinder(660,361,0,24,2,marinho,18)
    cylinder(660,361,2,21.8,.45,ferro,18)
    ring(660,361,2,22.6,.86,latao,24)
    for x in range(5):
        box(649+x*5.5,361,2.5,3.38,14,1,preto)
        box(651+x*5.5,361,3,1.12,14,.6,0x9b8880)
    for a in (0,pi/2,pi,pi*1.5):
        cylinder(660+19*cos(a),361+11.4*sin(a),3,1.5,1.2,latao,6)


def gerar():
    abismo()
    caminho()
    ponte(True)
    ponte(False)
    bosque()
    grade()
    placa()
    fornalha()
    arbustos()
    f,s=scene._faces,scene._shadows
    cab=struct.pack('<4s4I',b'DWC2',768,640,len(f)//40,len(s)//24)
    destino=PC/'recursos/mapas/neve.mesh'
    destino.parent.mkdir(parents=True,exist_ok=True)
    destino.write_bytes(cab+f+s)
    print(f'{destino.name}: {len(f)//40:,} triângulos, {len(s)//24} sombras')


if __name__ == '__main__':
    gerar()

