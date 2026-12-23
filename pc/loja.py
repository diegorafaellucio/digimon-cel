"""ROOM06, área 216. Gerar as quatro combinações com python -B pc/loja.py.
O objeto 21 do MAP cobre a escada. O 18 troca a máquina por bandejas.
A posição dos vendedores e do visitante é definida no jogo, fora da malha.
"""
from pathlib import Path
from math import sin, cos, pi, tau, hypot
import struct
import sys
from random import Random

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
import scene
from scene import tri,quad,beam,cylinder,ball,box,ring,tint,shadow

W,H=640,256
rng=Random(21606)
u,pick=rng.uniform,rng.choice
breu=0x101827
tinta=0x202133
aco=0x3e5061
metal=0x8597a3
cromo=0xd6d9c6
latao=0xbb7440
ouro=0xffba46
mel=0xfbdd8c
marfim=0xffedca
mogno=0x72402e
nogueira=0xa66034
cedro=0xc58040
turquesa=0x27857e
verde=0x56ebb2
vermelho=0xde412e


def mix(a,b,t):
    t=min(1,max(0,t))
    return sum(round((a>>k&255)*(1-t)+(b>>k&255)*t)<<k for k in (0,8,16))


def parafuso(x,y,z,r=.86,c=metal):
    ball(x,y,z,r,r*.55,r,c,7,4)


def cabo(pts,r,c):
    for a,b in zip(pts,pts[1:]):
        beam(a,b,r,c,9)
    for b in pts[1:-1]:
        parafuso(*b,r,c)


def painel(x,y,z,w,h,c):
    quad((x-w*.5,y,z-h*.5),(x+w*.5,y,z-h*.5),(x+w*.5,y,z+h*.5),
         (x-w*.5,y,z+h*.5),c)


def disco(x,y,z,r,c):
    beam((x,y,z),(x,y+.66,z),r,c,21)


def risco(x,y,z,w,c):
    quad((x-w,y,z),(x,y-.15*w,z),(x+w,y,z),(x+.14*w,y+.12*w,z),c)


def piso():
    # A luz retangular que entra do alto à esquerda é pintada nas próprias
    # faces do piso. O recorte corresponde à mancha clara do TFS.
    def corte(v,dist):
        dentro=[]; fora=[]
        for a,b in zip(v,v[1:]+v[:1]):
            i,j=dist(*a[:2]),dist(*b[:2])
            (dentro if i>0 else fora).append(a)
            if (i>0)!=(j>0):
                p=tuple(s+(t-s)*i/(i-j) for s,t in zip(a,b))
                fora.append(p)
                dentro.append(p)
        return dentro,fora
    def face_piso(face,c):
        for i in range(2,len(face)):tri(face[0],face[i-1],face[i],c)
    def sol(x,y):
        return (233+.53*(y-144),345+.53*(y-144))
    def cor(x,y,luz=False):
        l=(.11*sin(.08*x+.13*y)+.06*cos(.09*y-.19*x)+.47+
           .09*sin(.4*y+.13*x)+.04*cos(.53*y-.36*x))
        c=mix(0x626776,0x99958a,l)
        if luz:
            c=mix(c,mix(0xada485,0xe1d19f,l),min(1,(253-y)/83)*.72)
        c=mix(c,0x4b5764,min(.57,hypot(x-319,(y-174)*2)/467))
        return mix(c,0x66c994,(1-hypot(x-162,(y-157)*2)/34)*.44)
    ant=[]
    for y in range(55,H+9,4):
        v=[(x+u(-1.3,1.3),y+u(-1.51,1.51),-.22) for x in range(-6,W+11,5)]
        for a,b,c,d in zip(ant,ant[1:],v[1:],v):
            if rng.random()<.5:a,b,c,d=b,c,d,a
            for face in ((a,b,c),(c,d,a)):
                x,y0,_=[sum(g)/3 for g in zip(*face)]
                k=u(.974,1.033)
                c=tint(cor(x,y0),k)
                if y0<125 or x<190 or x>443:
                    tri(*face,c)
                    continue
                pol=list(face)
                for dist in (lambda x,y:x-sol(x,y)[0],lambda x,y:sol(x,y)[1]-x,
                             lambda x,y:y-146+.08*(x-240)):
                    pol,o=corte(pol,dist)
                    face_piso(o,c)
                    if not pol:break
                face_piso(pol,tint(cor(x,y0,True),k))
        ant=v
    for i in range(1506):
        x,y=u(24,561),u(128,257)
        risco(x,y,-.08,u(.47,3.45),tint(cor(x,y,sol(x,y)[0]<x<sol(x,y)[1] and y>146),u(.77,1.21)))
    for x in range(22,570,86):
        a=(x,129,0)
        b=(x+61,263,0)
        beam(a,b,.21,0x666469,5)
    for y in (148,190,229,260):
        beam((13,y+17,0),(537,y-29,0),.23,0x575968,5)
    # Recorte da soleira. Evita a área útil do gatilho 51.
    for a,b in [((-10,267),(279,234)),((441,220),(654,197))]:
        quad((*a,.36),(*b,.36),(b[0],291,.36),(a[0],291,.36),0x101222)
        beam((*a,.79),(*b,.79),1.27,aco,8)
        for i in range(6):
            x=a[0]+(b[0]-a[0])*(i+.5)/6
            y=a[1]+(b[1]-a[1])*(i+.5)/6
            parafuso(x,y,1.81,.66,latao)
    # Tapete comprido sobre as chapas da entrada.
    def tap(a,b,z):
        return (295+a*115+b*16,237-a*11+b*34,z)
    for f,z,c in [(0,.11,breu),(.011,.19,0x855337),(.038,.22,0x613a33)]:
        quad(tap(f,f,z),tap(1-f,f,z),tap(1-f,1,z),tap(f,1,z),c)
    for i in range(3,24):
        a=i*.04
        quad(tap(.057,a,.25),tap(.941,a,.25),tap(.941,a+.02,.25),tap(.057,a+.02,.25),0x764136)


def embalagem(x,y,z,w,d,h,c=0xc28c51):
    # Caixa de papelão fechada, com fita, vinco, etiqueta e carimbo.
    box(x,y,z+h*.5,w,d,h,c)
    y1=y+d*.5
    box(x,y,z+h-.44,w+.46,d+.51,1.18,tint(c,1.1))
    box(x,y,z+h+.21,w*.14,d+.89,.43,0xe2b679)
    painel(x,y1+.28,z+h*.88,w*.14,h*.24,0xd9ad70)
    painel(x,y1+.41,z+h*.6,.28,h*.78,mogno)
    painel(x-w*.23,y1+.54,z+h*.64,w*.27,h*.23,marfim)
    for j in range(6):
        painel(x-w*(.34-j*.028),y1+.63,z+h*.64,w*.015,h*.16,tinta)
    for j in range(2):
        painel(x+w*.3,y1+.51,z+h*(.21+.1*j),w*.18,h*.041,mogno)
    shadow(x,y,z,w*.71,d*.86,.37)


def tambor(x,y,z,r,h,c):
    cylinder(x,y,z,r,h,c,16)
    for k in (.03,.29,.78,.985):
        ring(x,y,z+h*k,r,.59,aco,15)
    cylinder(x,y,z+h,r*.88,.59,metal,16)
    cylinder(x+r*.45,y,z+h+.5,r*.18,1.3,breu,8)
    shadow(x,y,z,r*1.37,r*.84,.53)


def malha(x,y,z,w,h):
    for a in (0,w):
        box(x+a,y,z+h*.5,1.73,1.64,h+2,aco)
    for b in (0,h):
        box(x+w*.5,y,z+b,w,1.51,2.23,aco)
    for i in range(-int(h),int(w),5):
        j,k=max(0,i),min(w,i+h)
        for s in (True,False):
            a,b=(j-i,k-i) if s else (h-j+i,h-k+i)
            beam((x+j,y,z+a),(x+k,y,z+b),.29,aco,5)


def lum(x,y,z,r):
    # Abajur de alumínio estampado e lente âmbar.
    beam((x,y,z+9),(x,y,z+105),.7,breu)
    cylinder(x,y,z,r,8,metal,15,r*.69)
    cylinder(x,y,z+8,r*.49,3,aco,14)
    ring(x,y,z,r,.83,aco)
    cylinder(x,y,z-1.87,r*.84,1.79,mel,16)
    ring(x,y,z+.3,r+.02,.52,0xffd470)
    ring(x,y,z+6,r*.77,.44,aco)
    for dx in (-1,0,1):
        painel(x+dx*r*.26,y+.57*r,z+4,.84,2.4,breu)
    ball(x,y,z-1.23,r*.61,r*.42,2.91,0xffffbf,14,6)
    beam((x-r*.56,y+.43*r,z+1),(x-r*.32,y+.37*r,z+6.86),.49,cromo)


def armazem():
    # Chapa de fundo, prateleiras, telas de proteção e estoque.
    box(271,63,56,409,11,124,0x273743)
    for x in range(73,483,21):
        box(x,71,55,20.34,3,113,pick([0x494240,0x434241,0x48453e]))
        for z in (5,38,74):
            parafuso(x-8,72.8,z,.65)
    for x in (76,142,211,277,336,408,465):
        box(x,82,55,5,16,115,aco)
        box(x,92,55,7,4,114,metal)
        for z in (8,24,40,58,76,94):
            parafuso(x+.18,94,z,.92,breu)
    for z in (5,34,65):
        box(272,88,z,392,25,3.71,aco)
        box(272,100.85,z+1.34,389,1.08,1.16,metal)
    for x in [155,176,198,290,311,326,417]:
        for z in (7,36):
            tambor(x,89,z,8.62,24.41,pick([0x396675,0x1f626e,0x287875,0x5b6a62]))
    for x,z in [(89,7),(114,7),(103,36),(126,36),(228,7),(228,36),(257,7),(257,36),
                (354,7),(379,7),(433,7),(451,36)]:
        embalagem(x,88,z,23,19,u(21,26),pick([0x9c6c4c,0xaa7443,0xc69154]))
    for j,k in enumerate((5,4,3)):
        for i in range(k):
            x=344+12*i+6*j
            z=42+10.3*j
            beam((x,74,z),(x,96,z),6.15,metal,14)
            disco(x,96,z,4.68,breu)
    for x,w in ((145,62),(280,52)):
        malha(x,102,4,w,63)
    # Passarela elevada e treliça, cabos e ganchos industriais.
    box(268,99,79,385,24,5,tinta)
    box(268,111,78,386,3,4.7,aco)
    box(268,112.6,79.9,384,1,1.11,metal)
    for x in range(84,451,31):
        beam((x,110,81),(x,110,109),1.22,aco)
        beam((x,110,81),(x+31,110,109),.76,aco)
        beam((x,110,109),(x+31,110,81),.78,aco)
        parafuso(x,113.8,78.7,1.27,cromo)
    for z in [94,109]:
        beam((79,110,z),(454,110,z),1.14,metal)
    for x,s in [(159,1.02),(222,.86),(325,1.23),(413,.78)]:
        for j in range(3):
            r=u(.79,1.14)*s
            pts=[(x+9*r*cos(i*tau/20)+j*3,113.7+j*.31,105+16*r*sin(i*tau/20)) for i in range(21)]
            cabo(pts,1.07,tinta)
        beam((x+3,114,93),(x+8,114,81),1.17,breu)
        beam((x+8,114,81),(x+8,114,77),1.67,latao)
    for x,y,z in [(106,129,95),(235,123,100),(318,116,92),(401,106,95)]:
        lum(x,y,z,8.11)
    # Coluna junto à máquina e caixa de disjuntores.
    box(86,126,100,19,80,204,mogno)
    box(86,165,100,16,2.43,201,0x79432d)
    for x in (79,93):
        box(x,166,102,1.92,2.05,204,latao)
        for z in range(4,207,16):
            parafuso(x,167,z,1.2,metal)
    for x in (101,109,121):
        cabo([(x,105,133),(x,105,60),(x+5,105,53),(x+5,105,4)],2.14,metal)
    box(139,111,67,20,7,30,aco)
    for z in range(61,75,4):
        box(139,115,z,12,.76,1.27,metal)


def balcão():
    # Chanfros de madeira e frente de grafite no alinhamento das zonas 81 e 82.
    def p(x,y,z):
        return (x,156.15-.091*(x-189)+y,z)
    # Rebaixo no verso do balcão. Os caixas menores aparecem no MAP a
    # 150 unidades acima do piso e devem enxergar por cima do tampo.
    inicio=len(scene._faces)
    def bloco(a,b,c,d,z,h,t):
        xs=[a]+[v for v in (214,226,294,308) if a<v<b]+[b]
        if len(xs)>2:
            for i,j in zip(xs,xs[1:]):bloco(i,j,c,d,z,h,t)
            return
        def v(k):
            return [p(x,y,k) for x,y in ((a,c),(b,c),(b,d),(a,d))]
        bot=v(z); topo=v(z+h)
        quad(*topo,t)
        for i in range(4):
            quad(bot[i-1],bot[i],topo[i],topo[i-1],t)
    bloco(192,434,-14,-.63,0,18,aco)
    bloco(191,434,-2,0,.7,2.14,tinta)
    for x0 in range(195,432,30):
        x1=x0+26
        bloco(x0,x1,-.94,-.21,4,10.74,0x3a4450)
        for x in (x0+1.6,x1-1.6):
            for z in (5.5,13.1):
                parafuso(*p(x,0,z),.66,metal)
        x,y,_=p(x0+13,-3,0)
        shadow(x,y,0,27,8.5,.61)
    bloco(188,437,-16,1.63,16.44,3.25,mogno)
    bloco(188,437,-16,1.93,19.25,1.5,cedro)
    bloco(188,437,.46,2.04,20.37,.86,0xefaf5a)
    for j in range(4):
        y=-16+j*4.39
        bloco(188,437,y,y+4.29,20.79,.5,tint(cedro,u(.92,1.17)))
        for i in range(41):
            x=u(195,431)
            dy=y+u(.45,3.89)
            tri(p(x-6,dy,21.41),p(x+6,dy,21.41),
                p(x+.83,dy+.28,21.41),pick([0xa76638,0xce8341,0xf9b862]))
    for i in range(inicio,len(scene._faces),40):
        for j in (i,i+12,i+24):
            x,y,z=struct.unpack_from('<3f',scene._faces,j)
            f=max(0,min(1,(x-214)/12,(308-x)/14))
            y+=f*max(0,156.15-.091*(x-189)-y)*.47
            z*=1-.13*f
            struct.pack_into('<3f',scene._faces,j,x,y,z)
    # Caixote com ferramentas sobre o extremo direito.
    x,y,z=p(397,-7.61,21.42)
    box(x,y,z+1,38,13.5,2,mogno)
    for d in (-1,1):
        box(x+d*18.35,y,z+7.2,1.45,13.8,14.41,cedro)
        box(x,y+d*6.43,z+7.4,37.6,1.27,14.8,0xc19251)
        for dz in (2.3,11.31):
            parafuso(x+d*15.66,y+7.17,z+dz,.86,aco)
    for i in range(5):
        dx=i*6-13
        b=(x+dx+u(-4,4),y+u(-1,1),z+u(18,31))
        beam((x+dx,y,z+3),b,1.66,aco)
        if i in (0,1):
            ball(*b,4.7,3.1,6.6,vermelho,12,6)
            ring(*b,4.86,.53,0xfc7745,16)
        else:
            a,c,d=b
            disco(a,c,d,4.97,cromo)
            disco(a,c+.83,d+.76,2.78,aco)
    # Balança de balcão, bloco de pedidos e duas moedas.
    x,y,z=p(203,-7.64,21.42)
    box(x,y,z+1.78,14,9,3.56,turquesa)
    cylinder(x,y,z+3.6,3.62,2.4,metal,10,6.85)
    ring(x,y,z+6,6.81,.46,cromo)
    x,y,z=p(362,-8.89,21.42)
    box(x,y,z+.44,13.42,9.45,.88,0x417572,.14)
    box(x,y,z+1,11.43,8.48,.4,marfim,.14)
    for j in range(4):beam((x-4,y-2+j,22.73),(x+3,y-1.4+j,22.73),.14,aco,5)
    for dx in (-10,-14):
        cylinder(x+dx,y,21.42,1.64,.84,ouro,12)


def lateral():
    # Armação de madeira, mezanino de estoque e escada de serviço.
    def p(x,z,off=0):
        return x,82+.63*(x-432)+off,z
    for i in range(11):
        a=430+i*16
        b=a+16
        quad(p(a,0),p(b,0),p(b,230),p(a,230),pick([0x70452e,0x875135,0x573933]))
        beam(p(a,0,1.8),p(a,227,1.8),.98,0x493033)
        if i%3==0:
            beam(p(a,0,3.4),p(a,229,3.4),3.26,latao)
    for z in [4,68,74,95,113,155]:
        beam(p(433,z,6),p(617,z,6),1.4,aco,8)
    for z in [69,106]:
        quad(p(429,z,3),p(580,z,3),p(580,z,26),p(429,z,26),mogno)
        beam(p(429,z,26),p(580,z,26),3.26,aco)
        for x in range(440,574,22):
            y=p(x,z,14)[1]
            embalagem(x,y,z+.31,20,13,u(15,25),pick([0x975b37,0xa16545,0xbe8143]))
            beam(p(x,z,27),p(x,z+34,27),1.05,aco)
        for h in (14,31):
            beam(p(431,z+h,27),p(580,z+h,27),.97,aco)
    for j in (0,1):
        x=434+j*22
        y=130+13*j
        shadow(x,y,0,6,3.51)
        beam((x,y,.5),(x+14,y-32,165),1.68,cedro)
        cylinder(x,y,0,2.28,4.9,aco,8)
    for i in range(1,11):
        a=i/11
        x,y=434+a*14,130-32*a
        beam((x,y,a*165),(x+22,y+13,a*165),1.49,latao,8)
        parafuso(x,y+1,a*165,.83,cromo)
        parafuso(x+22,y+14,a*165,.81,cromo)
    # A circulação sob a escada segue até o ponto de Punimon. Carrinho
    # atrás da diagonal x=472..510, com rodízios, cilindros e caixas.
    for x in [479,527]:
        for y in (142,166):
            dy=y+(x-479)*.46
            disco(x,dy,3.75,3.67,breu)
            disco(x,dy+.7,3.75,1.82,metal)
            shadow(x,dy,0,9,4.58,.61)
    def tampo(z):
        return [(470,133,z),(548,169,z),(548,197,z),(470,161,z)]
    a=tampo(5.64); b=tampo(8.74)
    quad(*b,aco)
    for i in range(4):quad(a[i-1],a[i],b[i],b[i-1],metal)
    for x,y,h,r,c in [(479,150,43,7.13,tinta),(493,157,48,6.42,cromo),
                      (483,139,57,6.51,0x365793),(500,147,61,6.89,0x255b8e)]:
        cylinder(x,y,8.71,r,h-6,c,13)
        cylinder(x,y,h+2.71,r,6,c,13,r*.35)
        cylinder(x,y,h+8.71,r*.36,3.46,metal,11)
        beam((x-4,y,h+12),(x+4,y,h+12),1.1,vermelho)
        for dz in (12,18,h+2):
            ring(x,y,dz,r,.47,metal,13)
        box(x,y+.59*r,29,5.17,.82,6.35,marfim)
        disco(x,y+.6*r+.51,29,1.82,vermelho)
    for z in (8.83,33.72):
        embalagem(522,171,z,35,22,24.13,0xb37946)
    box(592,147,122,25,99,246,mogno)
    box(627,155,126,48,130,252,0x181424)


def esquerda(escada):
    if not escada:
        # A parede do objeto 21 prolonga a coluna até o primeiro plano.
        box(4,137,180,125,119,360,0x171e31)
        quad((9,297,0),(80,169,0),(80,169,390),(9,297,390),mogno)
        for i in range(6):
            x=73-12*i
            y=168+(80-x)*1.8
            beam((x,y,0),(x,y,400),4.25,tinta)
            beam((x+1,y+3,0),(x+1,y+3,400),1.32,latao)
        return
    # Escada da célula 52. Os degraus ativos ficam baixos para não
    # encobrir o jogador quando cruza o limite da transição.
    box(28,154,104,121,21,210,0x303a4b)
    for x in (7,17,28,48):
        cabo([(x,166,220),(x,166,76),(x+2,168,68),(x+2,168,45)],2.35,metal)
        for z in (52,73,88,150):
            cylinder(x+1,167,z,2.94,3.22,aco,9)
    for i in range(9):
        x=65-9*i
        y=197+i*2.94
        h=1.+.87*i if i<=4 else 5+(i-4)*7
        box(x,y,h*.5,9.36,50,h,0x4a5060)
        box(x+4.21,y,h+.23,.8,50,.37,0xc19452)
        for dy in (-19.2,19.2):
            parafuso(x+2,y+dy,h+.38,.52,metal)
    for i in range(4):
        x=64-18*i
        cylinder(x,169,0,1.27,22+i*5,latao,9)
    beam((64,169,22),(2,169,39),1.59,cedro)
    lum(50,167,99,7.41)
    for i in range(9):
        quad((72,176+5*i,.36),(76,174+5*i,.36),(76,176+5*i,.36),
             (72,178+5*i,.36),0xd7aa61)


def terminal():
    box(165,143,5,42,21,11,aco)
    box(165,144,25,39,17,29,0x91a19f)
    box(165,152.16,25,36,2,27,tinta)
    for i in range(7):
        box(165,138+1.33*i,39.57,21,.74,.23,aco)
    for x in (147,183):
        for z in (13,37):
            parafuso(x,152.86,z,.78,metal)
    box(165,153.22,25,31,1.16,22,0x1abc81)
    painel(165,154,25,28.9,20,0x2ceb79)
    for j in range(15):
        painel(165,154.16,16.3+1.33*j,28.5,.23,0x36bc7f)
    linha=[(153,24),(159,24),(162,28),(164,20),(167,31),(170,24),(177,24)]
    for (x,z),(a,b) in zip(linha,linha[1:]):
        beam((x,154.44,z),(a,154.44,b),.51,0xc8ff93,6)
    disco(180,153.47,13.2,.71,verde)
    painel(158,152.81,5.33,16,1.68,breu)
    for x in (172,176,180):disco(x,153.24,6.04,1.19,latao)
    shadow(165,145,0,27,15,.61)


def bandejas():
    box(119,140,6,44,30,12,tinta)
    for i in range(3):
        z=3+9*i
        box(119,140,z+2.5,43,26,5,aco)
        box(119,151,z,46,11,1.31,metal)
        box(119,154,z+3,41.6,3.52,5.33,breu)
        box(119,151,z+7.46,46,11,1.71,metal)
        for j in range(4):
            box(119+u(-1,1),153,z+1.16+j*.68,u(21,31),u(6.31,8.52),.61,
                pick([marfim,0xaccaaf,0xd2d4c3,0xecddac]),u(-.12,.12))
    quad((100,151,30),(118,155,31),(132,144,33),(116,142,33),marfim)
    tri((100,151,30),(105,135,43),(116,142,33),cromo)
    shadow(119,145,0,31,19,.54)


def carta(x,y,z,c,ang,emblema):
    def p(i,j,k):
        return (x+i*cos(ang)-j*sin(ang),y+k,z+i*sin(ang)+j*cos(ang))
    for d,f,t in [(0,1,tinta),(.16,.935,marfim),(.28,.78,c)]:
        quad(*(p(a*f,b*f,d) for a,b in [(-5,-8),(5,-8),(5,8),(-5,8)]),t)
    if emblema==0:
        for s in (1,-1):
            tri(p(0,0,.44),p(3*s,4,.44),p(1*s,-2,.44),mel)
        tri(p(-2,3,.46),p(2,3,.46),p(0,-4,.46),marfim)
    elif emblema==1:
        for a in range(5):
            i=a*tau/5
            b=i+tau*.36
            tri(p(3.14*sin(i),3.78*cos(i),.4),p(3.14*sin(b),3.78*cos(b),.4),p(0,0,.4),mel)
    else:
        for i in (-1,1):
            tri(p(0,i*4,.44),p(-3,0,.44),p(3,0,.44),verde)
    for j in (-5,-4.3):
        beam(p(-2,j,.53),p(2,j,.53),.16,cromo,4)


def maquina():
    # Gatilho 83 em x105..150, y162..174. Moldura de esmalte marfim,
    # mostrador com cartas, manopla azul, retorno e gaveta de entrega.
    x=122
    shadow(x,150,0,30,20,.56)
    box(x,145,3,38,27,6,aco)
    box(x,145,60,35,25,113,cromo)
    box(x,145,117,36,25.5,3.71,marfim)
    box(x,157,60,33,2,110,0xf9a539)
    for i in range(6):
        box(122,137+2*i,118.99,23,.82,.29,metal)
    for dx in (-14,14):
        for y in (135,155):
            cylinder(x+dx,y,118.9,.83,.58,aco,7)
    box(x,156.55,118.92,34,1.84,1.1,vermelho)
    for i in (-1,1):
        box(x+i*16.21,158,60,1.88,2.1,113,marfim)
        for z in (7,32,69,112):
            parafuso(x+i*16.21,159.3,z,.74,metal)
    painel(x,158.34,93,29,39,tinta)
    painel(x,158.49,93,27.6,37,0x176786)
    for i in range(13):
        a=tau*i/13
        tri((x,158.62,93),(x+12*cos(a),158.62,93+15*sin(a)),
            (x+12*cos(a+.24),158.62,93+15*sin(a+.24)),0x4088a1)
    for dx,dz in [(-10,5),(-2,12),(8,10),(3,-12),(-10,-14)]:
        for r,h in ((.54,2.61),(2.02,.54)):
            painel(x+dx,158.73,93+dz,r,h,mel)
    carta(116,159,91,0xd2412c,.33,0)
    carta(128,159.6,91,0x20736e,-.36,2)
    carta(122,160.3,94,0x393f93,0,1)
    for z in (75,111):
        painel(x,159,z,28,2.36,vermelho)
        for dx in (-11,-5,0,5,11):disco(x+dx,159,z,.83,mel)
    painel(128,158.7,66.18,14.1,5.28,vermelho)
    for i in range(5):painel(123+i*2.47,158.87,66.18,1.1,2.79,marfim)
    disco(114,158.72,62.88,6.48,tinta)
    disco(114,159.46,62.88,5.84,cromo)
    disco(114,160.2,62.88,4.11,metal)
    beam((113,161,59.3),(115,161,66.49),.68,breu)
    painel(128,158.69,53.7,14.1,8.2,marfim)
    for i in range(4):painel(127,158.82,51.36+1.44*i,9.28,.54,metal)
    for i,(dx,c) in enumerate(((0,vermelho),(5,verde))):
        disco(111+dx,159,46,2.02,aco)
        disco(111+dx,159.9,46,1.28,c)
    for i,(r,c) in enumerate([(10.7,tinta),(9.8,cromo),(8.7,0x20577a),(7,0x183a61)]):
        disco(126,158.51+.72*i,36,r,c)
    beam((121,161.85,33),(131,161.85,39),1.71,metal)
    beam((121,162.75,33),(131,162.75,39),.75,cromo)
    parafuso(131,162.84,39,2.91,0x5cb4c1)
    box(x,158,15,29.6,2.51,17.1,metal)
    painel(x,159.5,14.3,24.31,10.47,breu)
    box(x,159.8,10.12,24,2.6,1.94,marfim)
    box(x,160.7,8.77,26.33,2.46,1.74,latao)
    for dx in (-12,12):
        parafuso(x+dx,159.7,21,.77,cromo)


def salvar(nome):
    f,s=scene._faces,scene._shadows
    assert len(f)%40==len(s)%24==0 and len(f)//40<=500000 and len(s)//24<=30000
    cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
    (PC/'recursos'/'mapas'/(nome+'.mesh')).write_bytes(cab+f+s)
    print(f'ROOM06 {nome} {W}x{H} {len(f)//40} faces {len(s)//24} sombras')


if __name__=='__main__':
    piso()
    armazem()
    balcão()
    lateral()
    terminal()
    n,m=len(scene._faces),len(scene._shadows)
    for nome,escada,cartas in [('loja',True,True),('loja-cartas',False,True),
                               ('loja-escada',True,False),('loja-inicial',False,False)]:
        del scene._faces[n:]
        del scene._shadows[m:]
        esquerda(escada)
        if cartas:maquina()
        else:bandejas()
        salvar(nome)
