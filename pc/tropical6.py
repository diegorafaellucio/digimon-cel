"""Floresta Amida, TROP06, área 17. Gerar com python -B pc/tropical6.py.

Três corredores entre paredões de arenito e sete canteiros em relevo.
Os contornos seguem a projeção e as travessias do mapa americano.
O jogo posiciona os três sinais variáveis na extremidade norte.
"""
from math import cos, sin, pi, tau, hypot, floor
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src' / 'maps'))
import scene
from scene import tri, quad, shadow, beam, ball, tint
from gramado import grass, flowers

w, h = 640, 768
rng = Random(1706236)
u, pick = rng.uniform, rng.choice


def mix(a, b, k):
    t = min(1., max(0., k))
    return sum(round((a >> j & 255)*(1.-t) + (b >> j & 255)*t) << j for j in (16, 8, 0))


def perfil(p, y):
    for a, b in zip(p, p[1:]):
        if y <= b[0]:
            t = max(0., (y-a[0])/(b[0]-a[0]))
            return tuple(i+(j-i)*t for i, j in zip(a[1:], b[1:]))
    return p[-1][1:]


# Linhas [y, margem oeste, margem leste]. As travessias laterais
# alternam entre os dois cordões centrais, como na grade de colisão.
paredes = [
    (-45,152,487), (43,137,484), (106,124,498), (135,110,506),
    (157,116,515), (188,101,523), (218,106,505), (258,89,531),
    (288,73,547), (321,66,531), (369,58,539), (389,66,543),
    (417,61,548), (445,54,584), (500,45,598), (518,65,594),
    (548,61,578), (621,51,590), (644,46,594), (669,28,597),
    (724,22,606), (870,0,630),
]
ilhas = [
    [(-20,205,279), (54,209,278), (108,203,276), (129,201,215)],
    [(-20,352,420), (83,354,424), (141,356,430), (163,367,421)],
    [(163,252,263), (178,196,273), (216,193,272), (250,190,271)],
    [(208,359,435), (299,361,444), (322,364,446), (359,429,447)],
    [(302,184,268), (374,178,265), (427,171,264)],
    [(411,365,381), (457,367,459), (562,369,468), (627,375,465)],
    [(506,164,259), (601,155,257), (627,164,256)],
]

# Células de tiro de TROP06.MAP. Intervalos inclusivos de coluna e linha.
zones = [
    (31,38,81,83), (46,54,81,83), (61,69,81,83),
    (29,38,61,70), (46,53,62,71), (46,53,49,59), (61,69,54,64),
    (29,38,39,45), (46,53,39,46), (30,38,19,25), (46,54,25,31),
    (61,69,24,31), (46,54,15,23), (30,37,13,15), (46,53,12,13), (62,68,12,15),
]


def projetar(col, lin):
    d = 16952.739508 - 72.794003*lin
    return 320 + 150500*(col-50)/d, (75236.044668*lin + 672348.426852)/d


def faixa(x, y):
    v = (16952.739508*y - 672348.426852)/(75236.044668+72.794003*y)
    j = floor(v+.5)
    i = floor(50.5+(x-320)*(16952.739508-72.794003*v)/150500)
    for k, (a,b,c,d) in enumerate(zones, 52):
        if a <= i <= b and c <= j <= d:
            if k == 53 and i == 54 and j < 83: continue
            if k == 55 and i == 38 and j < 63: continue
            if k == 58 and ((j == 64 and i > 61) or (j < 62 and i == 69)): continue
            if k == 63 and i == 61 and j > 24: continue
            if k == 64 and i == 54 and j < 23: continue
            return k
    return 0


def distancia(x, y):
    a,b = perfil(paredes, y)
    d = min(x-a, b-x)
    for ilha in ilhas:
        if ilha[0][0]-50 <= y <= ilha[-1][0]+50:
            a,b = perfil(ilha,y)
            d = min(d,max(a-x,x-b,1.5*(ilha[0][0]-y),1.5*(y-ilha[-1][0])))
    return d


def luz(x, y):
    return (.48 + .14*sin(.043*x+.064*y) + .1*sin(.12*x-.052*y+cos(.046*y))
            + .1*cos(.11*x+.15*y) + .16*cos(.009*y+.027*x))


def solo(x, y):
    d = distancia(x, y)
    t = luz(x, y)
    cor = mix(0x41954b, 0xb8dc51, t)
    if faixa(x,y):
        cor = mix(cor, mix(0xb48638,0xf2d568,t), .45+.22*sin(x*.056+y*.07))
    cor = mix(0x14584a,cor,.23+d/26.)
    if y > 709 and abs(x-312) > 77-(y-709)*.62:
        cor = mix(cor,0x2c653f,(y-709)/19)
    return tint(cor,u(.965,1.035))


def piso():
    prev = []
    for y in range(-15,793,5):
        row = [(x+u(-1.7,1.7),y+u(-1.5,1.5),0.) for x in range(-12,662,6)]
        for a,b,c,d in zip(prev,prev[1:],row[1:],row):
            if rng.random()<.5: a,b,c,d = b,c,d,a
            for face in [(a,b,c),(a,c,d)]:
                x0,y0,_ = (sum(v)/3 for v in zip(*face))
                tri(*face,solo(x0,y0))
        prev=row
    # Pequenos grupos de folhas e flores, pedaços de arenito lavrado.
    for _ in range(3800):
        x,y = u(17,615),u(16,771)
        d = distancia(x,y)
        if d < 0: continue
        t = luz(x,y)
        if d < 18 or rng.random()<.61:
            for i in range(rng.randint(1,4)):
                grass(x+u(-6,6),y+u(-3,3),u(.48,1.45),.7+.48*t)
        if d < 24 and rng.random()<.12:
            c = pick([0xfffc93,0xfdd854,0xff8858,0xfffbc0])
            for j in range(4):
                flowers(x+u(-5,5),y+u(-3,3),u(.6,1.16),c)
        if rng.random()<.38:
            s = u(.7,3)
            c = mix(0x699d47,0xe1e67a,t)
            quad((x-s,y,.1),(x,y-s*.28,.1),(x+s,y-.35,.1),(x+.2,y+s*.35,.1),c)
    # Folhas alaranjadas nas bordas das zonas claras anunciam o perigo.
    for k,(a,b,c,d) in enumerate(zones,52):
        for i in (a+.48,b-.48):
            x,y = projetar(i,d-.35)
            if distancia(x,y)<3: continue
            for j in range(3):
                folha(x,y,.16,j*2.4+1.,1.55,1.1,4.6,pick([0xf8bd36,0xf78337,0xed6941]))


def folha(x,y,z,a,r,h,l,c,rasgos=False):
    # Nervura curva, lâminas de duas faces e rasgos de bananeira.
    co,si = cos(a),sin(a)
    def p(t,v=0,dh=0):
        return (x+co*l*t-si*v, y+.60*(si*l*t+co*v),
                z+h*(.49*t+sin(pi*t)*.74)-abs(v)*.48+dh)
    n = 12 if rasgos else 5
    phase = u(-.22,.22)
    for i in range(n):
        t,b = i/n,(i+1)/n
        for lado in (-1,1):
            def borda(t):
                return (sin(pi*t)**.76)*r*lado*(1+phase*lado)
            tip = p(t+.07*sin(t*pi),borda(t))
            fim = p(b+.07*sin(b*pi),borda(b))
            cor = tint(c,(1.08 if lado==1 else .85)*(.94+.15*b))
            if rasgos and 2<i<n-2 and rng.random()<.36:
                tri(p(t),p(b),p(t+.065,borda(t)*.35),cor)
                tri(p(t),p(t+.065,borda(t)*.35),tip,cor)
                tri(p(b),p(t+.065,borda(t)*.35),fim,cor)
            else:
                quad(p(t),p(b),fim,tip,cor)
        if rasgos:
            quad(p(t,-.65,.6),p(t,.65,.6),p(b,.55,.54),p(b,-.55,.54),tint(c,1.45))


def samambaia(x,y,z,s):
    fase=u(0,2)
    for i in range(7):
        a = fase+i*2.4
        co,si = cos(a),sin(a)
        r = u(13,27)*s
        h = u(9,21)*s
        cor=pick([0x339c4f,0x7fc63a,0x227951,0x519f38,0x9ac93f])
        def p(t,l=0,d=0):
            return (x+co*r*t-si*l,y+.6*(si*r*t+co*l),z+h*sin(t*2.48)+d)
        for j in range(8):
            t=j/8; q=(j+1)/8
            quad(p(t,-.51),p(q,-.31),p(q,.31),p(t,.51),tint(cor,1.21))
            for lado in (-1,1):
                r0 = lado*s*(4.8*sin((t+.18)*pi)**2 + .73)
                tri(p(t),p(q),p(t+.17,r0,-s),tint(cor,1.02+lado*.13))


def heliconia(x,y,z,s):
    beam((x,y,z),(x+2*s,y,z+28*s),.85*s,0x507936,5)
    for i in range(6):
        p=x+s*2,y,z+s*(11+i*3)
        q=x+s*(2+(-1)**i*(8-i*.66)),y+u(-2,1),p[2]+s*7
        beam(p,q,2.67*s,pick([0xfc383b,0xf22546,0xff5734]),5,.3*s)
        beam(q,(q[0],q[1],q[2]+s*2),.9*s,0xffd553,5,.3*s)


def roseta(x,y,z,s):
    t=u(-2,2)
    for i in range(9):
        c=pick([0x278c50,0x2d9a48,0x6ebb41,0x78ad35,0x458738])
        folha(x,y,z,t+i*2.4,u(3,7)*s,(i*1.7+9)*s,u(12,23)*s,c)


def bloco(x,y,z,w,d,h,cor,grama=False):
    # Arestas esculpidas à mão. O estrato central divide cada bloco e
    # um bisel menor recebe os planos de luz voltados ao céu.
    base=[]
    for i,j in [(-1,.6),(-1,-.63),(-.63,-1),(.68,-1),(1,-.66),
                (1,.58),(.61,1),(.04,1),(-.72,1)]:
        base.append((w*.5*(i+u(-.08,.08)),d*.5*(j+u(-.08,.08))))
    ant=[]
    tx,ty=u(-.08,.08)*w,u(-.08,.08)*d
    for t,b,k in [(0,.94,.66),(.17,1.,.74),(.47,.97,.84),(.50,.99,.93),
                  (.74,.98,.96),(.91,.94,1.02),(1.,.74,1.15)]:
        pts = [(x+dx*b+t*tx,y+dy*b+t*ty,z+h*(t+u(-.026,.026))) for dx,dy in base]
        if ant:
            for j in range(len(pts)):
                c = tint(cor,k*u(.91,1.10))
                if grama and t>=.91:
                    c = pick([0x658e36,0x487a3d,0x8fa33b,0x367449])
                quad(ant[j-1],ant[j],pts[j],pts[j-1],c)
        ant=pts
    for j in range(len(pts)):
        tri(pts[j-1],pts[j],(x,y,z+h*1.02),tint(cor,1.17) if not grama else 0x5b9839)


def rochedo():
    # A parede oeste fica em contraluz. A face leste tem cascalho
    # dourado, faixas de argila e pequenas plantas nas fendas.
    for lado in (0,1):
        sinal=-1 if lado==0 else 1
        cor=0x78513b if lado==0 else 0xd08c47
        for i in range(3):
            y=-5
            while y<881:
                d=u(47,89)
                x=perfil(paredes,y)[lado]+sinal*(28+i*52)
                h=u(79,125)+i*30
                bloco(x,y,-6,61,d*1.44,h,tint(cor,u(.87,1.17)))
                if rng.random()<.56:
                    m = u(.4,1.32)
                    a,b=x-sinal*u(10,21),y+u(-.18,.24)*d
                    bloco(a,b,h-9,34*m,d*.62*m,16,0xd49347 if lado else 0x916040,True)
                    samambaia(a,b+3,h+5,m*.82)
                    for j in range(3):
                        roseta(a+u(-11,11)*m,b+u(-11,11)*m,h+4,m*u(.39,.8))
                    for j in range(4):
                        trepadeira(a+u(-11,11)*m,b+d*.29*m,h+4,u(.74,1.84))
                if i==0:
                    for _ in range(3):
                        a=y+u(-.5,.5)*d
                        px=perfil(paredes,a)[lado]+sinal*u(4,9)
                        t=u(7,29)
                        bloco(px,a,-1,u(12,22),u(9,25),t,cor)
                        if rng.random()<.65:
                            roseta(px,a,t-1,u(.38,.91))
                        if rng.random()<.44:
                            shadow(px,a,.1,14,8,.39)
                            samambaia(px-sinal*10,a+2,0,u(.38,.91))
                y+=d
    # Escarpas junto à entrada, deixando o caminho sul desimpedido.
    for base in range(-4,661,16):
        if 217<base<398: continue
        y = 733+u(-4,3)+6*cos(base*.022)
        bloco(base,y,-41,21,26,47,0x805231,True)
        bloco(base,y+36,-20,26,49,25,0x48332a)
        for i in range(4):
            x = base+u(-9,9)
            beam((x,y+12,3),(x+u(-3,4),y+u(20,42),0),u(.7,2),0x50311e,5,.46)
        roseta(base,y+u(12,38),1,u(.48,1.26))
        if rng.random()<.48: samambaia(base,y+31,1,u(.56,1.38))


def trepadeira(x,y,z,s):
    cor = pick([0x235840,0x629734,0x497434])
    px,py,pz=x,y,z
    for j in range(6):
        a = x+s*sin(j*.86)*3
        q = y+s*j*.6, z-s*(j+1)*3
        if q[1] < .9: break
        beam((px,py,pz),(a,*q),.41,0x3a5629,4,.38)
        px,py,pz=a,*q
        dx=(-1)**j*u(3.1,5.4)*s
        tri((a,*q),(a+dx,q[0]+.41,q[1]+s),(a+dx*.8,q[0]+2*s,q[1]-3*s),cor)


def canteiros():
    for k, ilha in enumerate(ilhas):
        t,b=ilha[0][0],ilha[-1][0]
        n=max(1,round((b-t)/23))
        for j in range(n):
            v=(j+.5)/n
            y=t+v*(b-t)
            a,c=perfil(ilha,y)
            d=(b-t)/n
            larg=(c-a)/3
            for i in range(3):
                x=a+larg*(i+.5)
                z=(11+v*14)*u(.79,1.15)
                bloco(x,y,-1,larg*1.12,d*1.16,z,pick([0x996135,0xa36938,0x8c6633,0x6b5233]),True)
                shadow(x,y+5,.15,larg*1.19,d*.74,.46)
                if j==n-1:
                    for _ in range(3):
                        trepadeira(x+u(-.35,.35)*larg,y+d*.53,z,u(.71,1.25))
                # A vegetação cresce em altura até a borda sul. No
                # começo baixo de cada ilha o jogador cruza por trás.
                s=min(1.17,(y-t+8)/53)
                if c-a>30:
                    roseta(x,y,z-2,u(.65,1.14)*s)
                    if rng.random()<.57:
                        samambaia(x+u(-7,5),y+5,z-1,u(.63,1.09)*s)
                    if rng.random()<.18:
                        heliconia(x,y+2,z,u(.63,1.11)*s)
            for lado,x in ((-1,a),(1,c)):
                if rng.random()<.6:
                    samambaia(x-lado*4,y+5,2,.64*s)
                for _ in range(3):
                    bloco(x+u(-3,3),y+u(-10,10),-.2,u(4,11),u(3,9),u(2,6),0x9b7645)


def bananeira(x,y,z,s):
    for j in range(9):
        a=tau*j/9
        beam((x+cos(a)*12*s,y+sin(a)*8*s,z-7*s),
             (x+1.2*cos(a),y+1.2*sin(a),z+28*s),
             s*u(3,6),pick([0x785028,0xba8133,0x8c6b29]),6,2*s)
    t=u(.2,1.3)
    for i in range(12):
        c = pick([0x319246,0x58a331,0x349449,0x61b63e,0x75ae3a])
        folha(x,y,z+21*s,t+i*2.4,s*u(8.5,13.5),s*(14+i*2.1),
              s*(53-i*1.41),tint(c,.85+i*.028),True)


def portais():
    # Os sinais são desenhados pelo jogo. Aqui ficam somente as
    # soleiras chanfreadas e os apoios de pedra fora da linha de passo.
    for i,x in enumerate((172,316,452)):
        largura=57 if i==2 else 68
        for y in (51,60,69):
            for j in range(5):
                t=largura/5
                bloco(x+t*(j-2),y,-1,t-.27,8.8,2.4,pick([0xbe9e68,0x9c8962,0xcdb679]))
        for lado in (-1,1):
            a=x+lado*(largura*.5+4)
            bloco(a,69,-.5,10,11,9,0x866343)
            bloco(a,69,8,11,12,3,0xe2bb70)
            roseta(a+lado*4,71,8,.53)


piso()
rochedo()
canteiros()
for x,y,z,s in [(245,99,20,.59),(391,121,19,.66),(227,396,21,1.07),
                (413,493,22,1.06),(194,585,20,.84),(403,314,18,.7)]:
    bananeira(x,y,z,s)
portais()
# Rosetas azuladas em grupos, em especial na face sombreada do cânion.
for x,y in [(118,132),(122,159),(183,234),(357,239),(436,175),(97,288),
            (177,352),(151,578),(264,606),(268,431),(534,394),(460,538),
            (370,603),(576,567),(460,620),(67,645),(523,324),(63,416)]:
    for i in range(4):
        a,b = x+u(-5,5), y+u(-5,5)
        roseta(a,b,.1,u(.21,.54))
        for j in range(4):
            flowers(a+u(-3,3),b+u(-2,2),u(.85,1.61),pick([0x8ddfff,0x66c2f9,0xd4f7ff]),u(3,6))
faces,sombras=scene._faces,scene._shadows
nf,ns=len(faces)//40,len(sombras)//24
assert 0<nf<=500000 and 0<ns<=30000, (nf,ns)
destino=PC/'recursos'/'mapas'/'tropical6.mesh'
destino.write_bytes(struct.pack('<4s4I',b'DWC2',w,h,nf,ns)+faces+sombras)
print(f'TROP06 {w}x{h} | {nf:,} faces | {ns:,} sombras')
