"""Entrada da loja de tesouros de Drimogemon. Gerar com python -B pc/tesouros-externa.py.

TWNA02 posiciona os objetos 0, 1 e 2 do MAP contra a rocha no limite norte.
TWNA01 usa a mesma câmera. A passagem da célula 54 de TWNA02 ocupa as
colunas 53 a 55 e linhas 12 a 14. Essa área já é livre na grade de TWNA01.
"""

from math import sin, cos, tau, hypot, pi
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src' / 'maps'))
import scene
from scene import beam, ball, box, cylinder, shadow, tri, quad, tint, ring

MAPAS=PC/'recursos'/'mapas'
rng=Random(238209)
u,pick=rng.uniform,rng.choice

def pedra(x,y,z,r,cor,alto=.6):
    n=rng.randint(5,8)
    t=u(0,tau)
    base=[]; meio=[]; topo=[]
    for i in range(n):
        a=t+tau*i/n
        dx=r*cos(a)*u(.84,1.16); dy=.63*r*sin(a)*u(.85,1.14)
        base.append((x+dx,y+dy,z-.19*r))
        meio.append((x+.91*dx,y+.9*dy,z+r*alto*u(.28,.6)))
        topo.append((x+.56*dx-r*.06,y+.6*dy,z+r*alto*u(.75,.95)))
    for i in range(n):
        quad(base[i-1],base[i],meio[i],meio[i-1],tint(cor,u(.66,.89)))
        quad(meio[i-1],meio[i],topo[i],topo[i-1],tint(cor,u(.91,1.12)))
        tri(topo[i-1],topo[i],(x-r*.12,y,z+alto*r),tint(cor,1.12))
    shadow(x,y,z+.09,r*1.45,r*.72,.41)


ferro=0x32404f
ouro=0xffbd42
bronze=0xb86c32
cedro=0x89442b
sombra=0x4d2a26
azul=0x145067


def entrada():
    x=426
    # Poço escuro no fundo, tábuas e aros em perspectiva. O tampo da
    # moldura nunca se projeta sobre o centro da passagem.
    box(x,20,35,57,10,74,0x17152a)
    for lado in [-1,1]:
        box(x+lado*34,41,22,14,9,44,sombra)
        quad((x+lado*26,53,0),(x+lado*26,53,53),
             (x+lado*19,24,55),(x+lado*19,24,0),0x382631)
    for j in range(14):
        y=23+j*2.65
        w=38+j*1.16
        c=pick([0xb7783d,0x955a34,0xb26a35,0x8d5836])
        box(x,y,.13,w,2.55,.61,tint(c,.19+.056*j))
        for lado in [-1,1]:
            cylinder(x+lado*(w/2-3.2),y,.44,.52,.42,ferro,6)
    for lado in [-1,1]:
        # Barras do trilho entre a soleira e o fundo escuro.
        beam((x+lado*12,24,.82),(x+lado*17,58,.82),.94,ferro,7)
        for j in (26,34,44,54):
            cylinder(x+lado*(12+(j-24)*.15),j,1.57,.54,.38,tint(ouro,j/58),6)
        for i in range(3):
            k=lado*(21+3*i)
            y=29+10*i
            c=[0x55302a,0x743d28,0xab5835][i]
            box(x+k,y,19,4.4,4,39,c)
            for z in (7,29):
                box(x+k,y,z,4.9,4.4,3,ferro)
        # Travessas externas fixadas com cintas e cavilhas de cobre.
        dx=x+lado*31
        box(dx,48,21,6.4,7,43,cedro)
        for z in [4,31]:
            box(dx,48,z,7.6,8,5.67,ferro)
            beam((dx,52,z),(dx,53,z),1.31,ouro,6)
        beam((dx,48,27),(dx-lado*12,48,48),2.2,0x9e4d2a,6)
    def arco(a,r,y):
        return (x+r*cos(a),y,29+1.13*r*sin(a))
    for i in range(16):
        a=pi*i/16;b=pi*(i+1)/16
        quad(arco(a,26,52),arco(b,26,52),arco(b,19,24),arco(a,19,24),
             tint(0x3b2730,u(.81,1.1)))
        beam(arco(a,27,50),arco(b,27,50),2.3,cedro,8)
        beam(arco(a,26,50),arco(b,26,50),.63,0xd18640,6)
        for y in [30,39]:
            beam(arco(a,22,y),arco(b,22,y),1.68,sombra,6)
    # Cantaria de topo extraída da própria escarpa.
    for i in range(11):
        a=pi*i/11;b=pi*(i+1)/11
        r=u(40,47);y=u(51,54)
        c=pick([0xb1794a,0xb9885b,0xad7548,0xb98153,0xad6c41])
        p=arco(a,29,y);q=arco(b,29,y)
        m=arco(a+.016,r,y-2);n=arco(b-.02,r,y-1)
        topo=arco((a+b)*.5,r-2,y+1.32)
        tri(p,q,topo,c)
        tri(q,n,topo,tint(c,.88))
        tri(m,p,topo,tint(c,1.09))
        tri(m,n,topo,tint(c,1.06))
        quad(p,q,arco(b,29,39),arco(a,29,39),tint(c,.65))
        quad(m,n,arco(b,r,31),arco(a,r,31),tint(c,.91))
    for lado in [-1,1]:
        for j in range(3):
            pedra(x+lado*(36+u(0,3)),44,13*j,11.5,
                  pick([0x926345,0xa46e40,0xbe8853]),1.79)
    for i in range(30):
        x1=pick([u(372,397),u(454,480)])
        z=u(-2,4)
        pedra(x1,u(42,47),z,u(6,15),
              pick([0x8f623e,0xb57d56,0xbc824a,0xb97b49]),u(.7,1.41))



def placa():
    # Placa arredondada de metal azul. O desenho em baixo-relevo segue a
    # silhueta vermelha da toupeira com a broca apontando para a direita.
    x,y,z=473,65,34
    for dx in (-11,11):
        cylinder(x+dx,51,0,1.41,z+17,ferro,8)
        cylinder(x+dx,51,2,2.1,3,bronze,8)
        beam((x+dx,51,z+16),(x+dx,y,z+16),1.13,ferro,8)
        beam((x+dx,51,z+24),(x+dx,y,z+16),.66,bronze,7)
        cylinder(x+dx,y,z+5,.62,11,ouro,7)
        ball(x+dx,y,z+16,1.63,1.03,1.63,ouro,7,4)
    def contorno(r,t,c):
        pontos=[]
        for i in range(13):
            a=pi*i/12
            pontos.append((x+r*cos(a),y+t,z+5+r*.43*sin(a)))
        pontos.extend(((x-r,y+t,z-10),(x+r,y+t,z-10)))
        for i,p in enumerate(pontos):
            tri((x,y+t,z+1),p,pontos[i-1],c)
            quad(p,pontos[i-1],(pontos[i-1][0],y-2,pontos[i-1][2]),(p[0],y-2,p[2]),ferro)
    contorno(17,.1,bronze)
    contorno(16,.32,ouro)
    contorno(15.41,.62,azul)
    box(x,y+1,z-9.51,31,.23,1.28,bronze)
    for dx in (-13.8,13.8):
        for dz in (-7.8,4.6):
            beam((x+dx,y+.7,z+dz),(x+dx,y+1.3,z+dz),.67,ouro,7)
    def icone(a,b,d,t,c):
        tri(*[(x+dx,y+t,z+dz) for dx,dz in [a,b,d]],c)
    carmim=0xc12d1d
    coral=0xf04c2b
    # Dorso e rabo enrolado, orelhas, patas e broca dourada.
    for p,q in zip([(-4,-3),(-9,0),(-10,3),(-8,5),(-6,4)],
                   [(-9,0),(-10,3),(-8,5),(-6,4),(-6,2)]):
        beam((x+p[0],y+1.2,z+p[1]),(x+q[0],y+1.2,z+q[1]),1.37,coral,7)
    ball(x-2,y+1.4,z-1,5.9,.79,4.67,carmim,11,6)
    ball(x+2,y+1.6,z+2.3,5.8,.89,5.2,coral,11,6)
    for dx in [-2,4]:
        ball(x+dx,y+1.48,z+6.8,1.7,.75,1.85,carmim,9,5)
        ball(x+dx,y+1.5,z-5.3,2.3,.88,1.56,coral,8,4)
    ball(x+4.32,y+2.51,z+3.1,.78,.34,.93,0xffedb5,6,4)
    beam((x+6,y+2.4,z+1),(x+12.8,y+2.4,z+3.7),2.53,ouro,7,.18)
    for dx in [7,9]:
        icone((dx-1,-.18+.39*(dx-7)),(dx+.89,4),(dx+1.5,4),4,0xe7772c)
    for lado in [-1,1]:
        beam((x+lado*3,y+2.51,z-.69),(x+lado*5,y+2.7,z-1.9),1.37,coral,7)
        for j in range(3):
            icone((lado*(4+j),-1.81),(lado*(5+j),-1.81),(lado*(4.3+j),-3.87),3.7,ouro)


def luz(x,y,z):
    beam((x,y-7,z+8),(x,y,z+8),.69,ferro,6)
    for h,r,c in [(0,3.12,ferro),(1.32,2.68,ouro),(7.62,3.24,bronze)]:
        cylinder(x,y,z+h,r,1.33,c,8)
    cylinder(x,y,z+1.23,2.56,6.6,0xffda66,8)
    ball(x,y+.98,z+4.1,1.63,.8,2.53,0xfff4a4,8,4)
    for k in range(4):
        a=tau*k/4+.67
        cylinder(x+2.64*cos(a),y+1.59*sin(a),z+1.45,.29,6.74,ferro,6)


def minerais():
    for x,y,r in [(378,52,12),(387,53,9),(457,51,5.3),(491,52,7)]:
        shadow(x,y,.39,r*1.22,r*.73,.55)
        for j in range(6):
            a=j*2.4
            dx=cos(a)*r*.61;dy=sin(a)*r*.29
            b=(x+dx,y+dy,r*u(.59,1.33))
            c=pick([0x26777e,0x259898,0x30bfbe,0x5bdcd4])
            beam((x+.35*dx,y+.49*dy,.1),b,r*.3,c,5,r*.27)
            beam(b,(x+1.41*dx,y+dy,b[2]+r*.53),r*.27,tint(c,1.35),5,.02)
    for x,y in [(381,51),(398,52),(453,53),(466,57),(488,56)]:
        for j in range(9):
            pedra(x+u(-5,5),y+u(-3,3),.31,u(.74,3.54),
                  pick([0xa96b44,0x805438,0xe5b560]),u(.45,.94))


entrada()
minerais()
luz(395,54,33)
luz(457,54,34)
placa()


def escavar(faces,sombras):
    # Recuar apenas as três colunas onde fica a galeria. Reconhecimento
    # pelos cilindros de sete lados em pond() sem depender do número de
    # triângulos que os outros edifícios da vila usarem.
    colunas={}
    for i,(*v,cor) in enumerate(struct.iter_unpack('<9fI',faces)):
        if cor not in (0xb67e56,0x9a674d,0xa67358):
            continue
        if not (380<v[0]<530 and 0<v[1]<80 and abs(v[2]-.1)<.001):
            continue
        if abs(v[5]-.1)>.001 or v[8]<69 or abs(v[4]-v[7])>.001:
            continue
        # O segundo vértice no primeiro setor aponta para leste. O raio
        # do topo mede três quartos do raio da base.
        centro=round(v[3]-4*(v[3]-v[6]))
        if centro in (401,424,447,470):
            colunas[centro]=i
    inicio=colunas[401]
    fim=colunas[470]
    # Cilindro de 24 faces, bloco oval de 56 e arbusto de 208.
    assert [colunas[k]-inicio for k in (424,447,470)]==[80,160,448]
    for i in range(inicio,fim):
        for j in (4,16,28):
            pos=40*i+j
            y=struct.unpack_from('<f',faces,pos)[0]
            struct.pack_into('<f',faces,pos,y-59)
    for i,(x,y,z,rx,ry,a) in enumerate(struct.iter_unpack('<6f',sombras)):
        if abs(x-447)<.01 and abs(y-73.62)<.1:
            struct.pack_into('<f',sombras,i*24+4,y-59)


reforma='--reforma' in sys.argv
original=(MAPAS/('despedida.mesh' if reforma else 'city.mesh')).read_bytes()
tag,w,h,n,s=struct.unpack_from('<4s4I',original)
assert (tag,w,h)==(b'DWC2',768,640) and len(original)==20+40*n+24*s
corte=20+40*n
faces=bytearray(original[20:corte])
sombras=bytearray(original[corte:])
escavar(faces,sombras)
faces.extend(scene._faces)
sombras.extend(scene._shadows)
nf,ns=len(faces)//40,len(sombras)//24
assert nf<=500000 and ns<=30000
saida=struct.pack('<4s4I',tag,w,h,nf,ns)+faces+sombras
(MAPAS/('reforma-tesouros.mesh' if reforma else 'vila-tesouros.mesh')).write_bytes(saida)
print(f'Vila com a loja de tesouros {w}x{h}, {nf} faces e {ns} sombras')

