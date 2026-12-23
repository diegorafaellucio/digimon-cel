"""TUNN07_2, passarela superior depois de Meramon. Gerar com python -B pc/tunel7b.py.

Os arquivos TFS de TUNN07_2 e TUNN07_3 são visualmente idênticos. As câmeras,
entradas e grades são distintas. A mesma escarpa e a mesma crosta de basalto
são reconstruídas a partir dos dois níveis. O pé do ator usa a cota zero.
"""
import struct
from tunel8 import (
    W, H, rng, pick, u, sin, cos, tau, pi, tri, quad, tint, mix, lerp,
    altura, caminho, placas, cinza, brilho, faixa, shadow, salvar, scene,
)

# A diferença de cota é da malha de apresentação. As duas margens foram
# medidas separadamente sobre o fundo e as áreas transitáveis dos MAPs.
QUEDA=58
FUNDO=[(-60,317),(89,270),(154,218),(210,198),(242,184),(306,197),
       (378,185),(453,159),(490,155),(524,137),(554,100),(569,77),
       (588,30),(665,26),(722,-2),(744,-69),(947,-94)]
BORDA=[(-49,349),(217,335),(244,331),(265,322),(301,293),(339,278),
       (394,267),(435,264),(467,254),(503,239),(540,228),(572,221),
       (610,210),(637,202),(665,182),(688,158),(705,128),(722,102),
       (740,75),(774,57),(821,47),(955,38)]
BASE=[(-42,399),(126,400),(213,398),(246,400),(269,405),(290,394),
      (310,383),(351,361),(395,340),(439,332),(482,328),(505,295),
      (531,282),(556,270),(612,251),(643,248),(683,232),(716,225),
      (740,215),(770,199),(792,166),(818,130),(847,93),(941,81)]
FRENTE=[(81,531),(537,541),(650,531),(681,494),(697,415),
        (730,391),(782,367),(812,334),(851,302),(891,253),(948,229)]


def nivel(x,y,z):
    # Conversão local da posição da tela, inclusive para as faces inclinadas.
    return x,y+.8*z,z


def rocha(x,y,z,r,h,c,lean=0):
    # Prismas de basalto quebrados em lâminas irregulares. A rocha arrefecida
    # ganha faixas de óxido castanho e reflexos azulados na base.
    n=rng.randint(6,9)
    fase=u(0,tau)
    def pontos():
        for j in range(n):
            a=fase+tau*j/n
            yield cos(a)*u(.86,1.14),sin(a)*u(.88,1.16),u(.72,1.13),u(-.07,.065)
    v=list(pontos())
    ant=[]
    for t,k,tom in [(-.17,1.08,.72),(.08,1,.78),(.34,.88,.92),
                    (.51,.92,.74),(.59,.83,.87),(.84,.82,.91),(.95,.62,1.04)]:
        linha=[]
        for dx,dy,_,dv in v:
            a=t+dv+.06*dx
            s=k*u(.92,1.07)
            linha.append((x+dx*r*s+a*lean,y+dy*r*s*.60,z+h*a))
        if ant:
            for j in range(n):
                a,b,p,q=ant[j-1],ant[j],linha[j],linha[j-1]
                luz=max(0,(v[j-1][1]+v[j][1])*.5)
                cor=tint(c,tom*v[j][2])
                cor=mix(cor,0xb66946,luz*max(.02,.42-.72*t))
                tri(a,b,p,cor)
                tri(p,q,a,tint(cor,u(.84,1.09)))
                def risco(t,f):
                    x,y,z=lerp(lerp(a,b,t),p,f)
                    return x,y+.32,z+.4
                if h>29:
                    f=u(.09,.5)
                    tri(risco(f,.21),risco(f+.27,.31),risco(f+.11,.37),tint(cor,u(.67,1.52)))
                    if rng.random()<.34:
                        tri(risco(.05,.04),risco(.16,.67),risco(.12,.23),tint(cor,.41))
        ant=linha
    for i in range(n):
        tri(ant[i-1],ant[i],(x+lean-r*.13,y,z+h),tint(c,u(.87,1.33)))
    if z>-.5:shadow(x,y,z+.31,r*1.34,.84*r,.57)


def parede(perfil):
    # Fundo fechado contínuo, mesmo por trás das grandes rochas.
    ant=[]
    for x in range(-47,972,19):
        y=altura(x,perfil)
        linha=[(x,y,-6),(x+u(-9,9),y-21,95),(x+u(-19,19),y-31,232),
               (x+u(-19,19),y-38,400)]
        if ant:
            for i,c in enumerate([0x61404b,0x412437,0x20182e]):
                quad(ant[i],linha[i],linha[i+1],ant[i+1],tint(c,u(.78,1.1)))
        ant=linha
    for x in range(-29,957,26):
        y=altura(x,perfil)
        c=pick([0x68414b,0x533947,0x71463c,0x593840,0x774746])
        rocha(x,y-40,0,u(42,64),u(210,382),tint(c,.74),u(-34,15))
        rocha(x,y-15,0,u(23,43),u(32,152),c,u(-12,12))
        for i in range(5):
            q=x+u(-16,16)
            r=u(3,16)
            z=altura(q,perfil)+u(-3,8)
            cinza(q,z,.05,r,tint(c,u(.77,1.19)),u(.55,1.31)*r)


def calcita(x,y,z,r,h,c):
    # Cristais descendentes de diâmetro e comprimento assimétricos.
    n=rng.randint(6,9)
    f=u(-.5,.5)
    variacao=[u(.76,1.19) for _ in range(n)]
    d=u(-.26,.16)
    ant=[]
    for t,s,k in ((0,1,.59),(.41,.79,.74),(.66,.43,.92),(.93,.13,1.08),(1.,.01,1.21)):
        linha=[]
        for i in range(n):
            a=f+tau*i/n
            w=r*s*variacao[i]
            linha.append((x+w*cos(a)+t*d*h,y+.64*w*sin(a),z-t*h))
        if ant:
            for i in range(n):
                q=mix(tint(c,k*variacao[i]),0xdca064,max(0,t-.81)*1.41)
                quad(ant[i-1],ant[i],linha[i],linha[i-1],q)
        ant=linha



def crosta(inferior):
    z=-QUEDA
    quad((-32,-127,z-2),(956,-127,z-2),(956,559,z-2),(-32,559,z-2),0x392939)
    # Frentes de solidificação com juntas chanfradas, cinza acumulada nos
    # remansos e bolsões de gás de tamanhos diferentes. Não há lava ativa.
    for x,y,placa in placas(26,14,27,549):
        yp=y-.8*z
        if yp<altura(x,BASE)-45:
            continue
        d=min(yp-altura(x,BASE),altura(x,FRENTE)-yp)
        k=.51+.094*sin(x*.051+y*.042)+.14*cos(y*.082-x*.011)+.07*cos(.11*x-.09*y)
        k+=.09*cos(y*.11+x*.04)+u(-.13,.11)
        k+=min(0,(d-37)/97)+.17*max(0,(x-551)/274)
        k+=.096 if inferior else -.013
        cor=mix(0x514052,0xa47862,k)
        tom=mix(0x382839,cor,.46+.36*sin(y*.042+x*.018))
        def cont(f,zz):
            return [(x+a*f,y+b*f,z+zz) for a,b in placa]
        a=cont(1,0);b=cont(u(.83,.972),.35);c=cont(u(.52,.8),.62)
        faixa(a,b,tom)
        faixa(b,c,cor)
        h=u(.34,1.43)
        for j in range(len(c)):
            tri(c[j-1],c[j],(x,y,z+h),tint(cor,u(.92,1.17)))
        if rng.random()<.52:
            for j in range(rng.randint(1,4)):
                px=x+u(-6,6);py=y+u(-3,3)
                r=u(1.04,4.01)
                brilho(px,py,z+1.53,r,tint(cor,.61))
                brilho(px+.32,py+.6,z+1.54,r*.69,tint(cor,1.36))
    for i in range(5715):
        x=u(53,910);yp=u(106,523)
        if yp<altura(x,BASE)-7 or yp>altura(x,FRENTE)+10:
            continue
        y=yp+.8*z
        c=pick([0x986859,0xb0836c,0x705565,0x43323d,0xbe8e62])
        if rng.random()<.128:
            r=u(.86,3.21)
            cinza(x,y,z+1.03,r,c,r*u(.55,1.12))
        else:
            brilho(x,y,z+1.37,u(.75,4.57),c)
    # O resfriamento deixou fendas em Y sobre a rocha porosa.
    for i in range(54):
        x=u(170,790);y=u(altura(x,BASE)+15,altura(x,FRENTE)-9)+.8*z
        for k in range(rng.randint(3,8)):
            q=x+u(4,10);v=y+u(-6,3)
            quad((x,y,z+1.53),(x,y+.79,z+1.53),(q,v+1.04,z+1.53),(q,v,z+1.53),0x392837)
            if rng.random()<.35:
                tri((x,y,z+1.53),(x+.74,y,z+1.53),(x-4,y-7,z+1.53),0x3c2d3e)
            x,y=q,v


def corte():
    # Lâminas verticais da escarpa. No canto esquerdo o veio de basalto
    # inclina suavemente até o antigo leito. Essa descida une 112 e 110.
    def ponto(x,t,r=0):
        a=altura(x,BORDA)
        b=altura(x,BASE)
        k=t+.07*sin(t*pi)*sin(.093*x)
        z=-QUEDA*(t+.038*sin(t*pi)*cos(.073*x))
        return nivel(x,a+(b-a)*k+r,z)
    ant=[]
    for x in range(-12,943,8):
        fila=[ponto(x,t,u(-2,2)) for t in (0,.08,.15,.4,.49,.75,.91,1,1.08)]
        if ant:
            cores=[0x904c3e,0x67373c,0x56313a,0x623344,0x38283c,0x322639,0x43303e,0x553748]
            for i,c in enumerate(cores):
                if x<246:
                    c=mix(c,0x925c47,.83)
                quad(ant[i],fila[i],fila[i+1],ant[i+1],tint(c,u(.81,1.19)))
        ant=fila
    for x in range(253,892,9):
        topo=altura(x,BORDA);base=altura(x,BASE)
        h=base-topo
        c=pick([0x412738,0x603541,0x503145,0x422839,0x573642])
        r=u(5,12)
        # Somente o pé da escarpa possui projeção coincidente com o leito.
        rocha(*nivel(x,base-8,-QUEDA),r,min(QUEDA,h*u(.63,1.24)),c,u(-7,7))
        for j in range(3):
            x1=x+u(-7,7);t=u(.02,.13);w=u(3,8)
            cinza(*ponto(x1,t),w,tint(c,u(.99,1.36)),w*u(.5,1.24))
            q=u(2,6)
            cinza(*nivel(x1,base+u(-4,5),-QUEDA+.41),q,tint(c,1.05),q*u(.51,1.3))

    estado=rng.getstate()
    # Lajes desgastadas no lado de acesso ao leito. A altura de cada
    # patamar diminui continuamente até tocar a passagem 110 do piso baixo.
    for j in range(9):
        y=330+j*8
        x=205+j*1.45+sin(j*1.67)
        z=-j*6.15+3
        esquerda=x-27+2*cos(j*.84)
        direita=x+26+sin(j*2.29)
        a=nivel(esquerda,y,z);b=nivel(direita,y,z)
        c=nivel(direita+2,y+5,z);d=nivel(esquerda+1,y+5,z)
        e=nivel(esquerda+1,y+8,z-6.15);f=nivel(direita+2,y+8,z-6.15)
        quad(a,b,c,d,tint(0xca8655,.92+.08*sin(1.61*j)))
        quad(d,c,f,e,0x744034)
        quad(d,c,lerp(c,f,.33),lerp(d,e,.33),0xe0a66d)
        for lado in [-1,1]:
            xc=x+lado*(27.64+1.3*cos(j*.96))
            cinza(*nivel(xc,y+4,z),5.4,0x663742,4.8)
        for k in range(6):
            brilho(*nivel(x+u(-21,21),y+u(1.1,4.9),z+.15),u(.81,3.1),
                   pick([0x6e4044,0xa46145,0xe5b16d]))
    rng.setstate(estado)



def margens():
    # O recorte leste deixa livre a ligação para o mapa 33. O recorte oeste
    # abre em duas alturas, contornando a curva da antiga passarela.
    for x in range(655,944,23):
        y=altura(x,FRENTE)
        for j in range(3):
            r=u(19,37)
            rocha(*nivel(x,y+55+j*48,-QUEDA),r,u(24,54)+32*j,
                  pick([0x51313e,0x3e2638,0x482939]),u(-6,17))
        for j in range(6):
            q=u(3,13)
            cinza(*nivel(x+u(-11,13),y+u(-2,11),-QUEDA+1),
                  q,pick([0x774740,0x955641,0x513541]),q*u(.62,1.63))
    for x in range(-40,112,24):
        y=altura(x,[(-50,537),(68,513),(106,452)])
        for j in range(3):
            rocha(*nivel(x-36,y-52*j,-QUEDA),u(34,55),u(303,491),
                  pick([0x4c2935,0x43233a,0x582939]),u(-33,-17))
    for j in range(39):
        x=u(884,982)
        y=u(85,358)
        rocha(*nivel(x,y,-QUEDA),u(27,44),u(254,505),0x442336,u(-3,8))
    for y in range(287,512,12):
        x=altura(y,[(280,122),(361,107),(412,83),(453,81),(519,68)])
        r=u(11,28)
        rocha(*nivel(x,y,-QUEDA),r,u(68,113),0x492b3a,u(-14,-4))
        for j in range(4):
            q=u(2.71,8.87)
            cinza(*nivel(x+r,y,-QUEDA+.61),q,0x704249,q*u(.82,1.72))
    # Recortes pendentes na abóbada. O arco mais alto está sobre a saída
    # nordeste e não encobre os pontos em que o jogador muda de andar.
    teto=[(-12,236),(137,137),(184,95),(217,119),(283,64),(344,49),
          (499,54),(587,15),(675,14),(745,38),(780,82),(818,99),(901,212)]
    for x in range(-42,W+88,22):
        y=275+u(-18,18)
        base=altura(x,teto)+u(-14,6)
        z=(y-base)/.8+19
        c=pick([0x48263b,0x562d39,0x683540,0x492c3b])
        rocha(x,y,z,u(32,56),u(91,171),c,u(-11,16))
        for i in range(rng.randint(1,4)):
            h=u(23,71)
            calcita(x+u(-14,14),y+u(7,23),z+h-45,u(7,23),h,c)


def cristais():
    for x,y,z in [(324,223,0),(452,187,0),(546,155,0),(149,410,-QUEDA),
                  (357,346,-QUEDA),(523,286,-QUEDA),(723,205,-QUEDA),
                  (691,437,-QUEDA),(808,341,-QUEDA),(853,224,-QUEDA)]:
        for k in range(8):
            a=2.4*k
            dx=8*cos(a);dy=4.8*sin(a)
            px,py,pz=nivel(x+dx,y+dy,z)
            r=u(1.91,4.71);h=u(5,16)
            cor=pick([0x538798,0x61c1b0,0x378696,0x8db9b5])
            def p(i,t):
                b=tau*i/5
                return (px+dx*t*.54+r*cos(b),
                        py+dy*t*.54+.6*r*sin(b),pz+t*h)
            for i in range(5):
                quad(p(i,0),p(i+1,0),p(i+1,.72),p(i,.72),tint(cor,u(.62,1.13)))
                tri(p(i,.72),p(i+1,.72),(px+dx*.74,py+dy*.74,pz+h),
                    tint(cor,u(1.05,1.53)))


def gerar(inferior=False):
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(300703)
    # Topografia comum aos dois MAPs, na ordem do fundo para a frente.
    crosta(inferior)
    caminho(BORDA,FUNDO)
    corte()
    parede(FUNDO)
    margens()
    cristais()
    if inferior:
        # Na área 123 o plano de apoio é a rocha solidificada. A origem muda
        # em altura sem deslocar a silhueta de um único objeto na transição.
        for dados,passo,vertices in ((scene._faces,40,3),(scene._shadows,24,1)):
            for base in range(0,len(dados),passo):
                for vertice in range(vertices):
                    pos=base+12*vertice+4
                    y,z=struct.unpack_from('<2f',dados,pos)
                    struct.pack_into('<2f',dados,pos,y+.8*QUEDA,z+QUEDA)
    salvar('tunel7c' if inferior else 'tunel7b')


if __name__=='__main__':
    gerar()

