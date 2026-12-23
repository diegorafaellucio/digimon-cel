"""FRZL02, o corredor entre a fornalha e a bifurcação de Terra Congelada.
Execute python -B pc/neve2.py. A malha mantém as coordenadas de FRZL02.MAP.
"""
from pathlib import Path
from random import Random
from math import cos, sin, tau, pi, hypot
import sys
import struct

sys.dont_write_bytecode = True
from neve import (
    scene, tri, quad, box, beam, cylinder, ball, tint, mix, ponto,
    tufo, cristal, arvore, shadow, latao, marinho, neve,
)

PC = Path(__file__).resolve().parent
rng = Random(510657)
u, pick, num = rng.uniform, rng.choice, rng.randint

# Limites onde o leito encontra o paredão. A primeira coluna é Y lógico.
PEDREIRA = [
    (-80,205,402), (0,202,410), (40,201,429), (68,205,446),
    (99,194,455), (134,167,452), (169,155,449), (201,152,466),
    (244,166,484), (268,173,495), (315,181,516), (351,170,560),
    (397,145,580), (433,116,592), (470,92,593), (495,93,592),
    (516,140,587), (543,184,581), (572,194,578), (622,190,563),
    (661,173,564), (690,164,580), (713,163,605), (757,177,653),
    (790,195,680), (900,208,698),
]


def margem(y, lado):
    k = 1 if lado == -1 else 2
    for a,b in zip(PEDREIRA, PEDREIRA[1:]):
        if y <= b[0]:
            return a[k]+(b[k]-a[k])*(y-a[0])/(b[0]-a[0])
    return PEDREIRA[-1][k]


def piso(x,y):
    d = min(x-margem(y,-1), margem(y,1)-x)
    # À distância o gelo cobre o chão em manchas de azul pálido.
    v = (.39 + .13*cos(.054*x-.026*y)+.15*sin(.031*x+.044*y)
         + .094*cos(.127*x+.108*y)+.08*sin(.017*x-.016*y))
    cor = mix(0x635464,0xb28d78,v)
    cor = mix(cor,0x47303b,(y-389)/802)
    frio = (.1+.13*cos(.019*x-.035*y)+.11*sin(.031*x+.021*y)
            + .13*sin(.099*x+.052*y)+.1*v+.52*(1-y/710))
    cor = mix(cor,mix(0x7295ac,0xb5d4dd,v),frio*.84)
    cor = mix(cor,0xb9daee,(1-d/29)*(.83+.21*sin(.12*y+.26*x)))
    return tint(cor, .93+.055*cos(.033*x+.013*y)+.04*sin(.061*x+.008*y))


def cortar(poligono,dx,dy):
    # Meia distância entre duas sementes de terra rachada, no plano local.
    t=(dx*dx+dy*dy)*.5
    saida=[]
    a,b=poligono[-1]
    c=a*dx+b*dy-t
    for x,y in poligono:
        f=x*dx+y*dy-t
        if (f > 0) != (c > 0):
            frac = c/(c-f)
            saida.append((a+(x-a)*frac,b+(y-b)*frac))
        if f <= 0:
            saida.append((x,y))
        a,b,c=x,y,f
    return saida


def estrada():
    """Crosta com sulcos facetados. O tamanho aumenta na direção da câmera."""
    quad((-35,-40,-.4),(680,-40,-.4),(680,820,-.4),(-35,820,-.4),0x4f495d)
    linhas=[]
    y=-40
    while y<821:
        r = 10.5+.026*y
        x = margem(y,-1)-100+u(-r,r)
        linha=[]
        while x < margem(y,1)+116:
            linha.append((x+u(-.46,.46)*r,y+u(-.43,.43)*r,r))
            x+=r
        linhas.append(linha)
        y+=r*.86

    for j,linha in enumerate(linhas):
        vizinhos = sum(linhas[max(0,j-2):j+3],[])
        for x,y,r in linha:
            if (x<margem(y,-1)-67 or x>margem(y,1)+72 or
                    y<-15 or y>795 or x<-30 or x>670):
                continue
            p=[(-r,-r),(r,-r),(r,r),(-r,r)]
            for X,Y,_ in vizinhos:
                dx,dy=X-x,Y-y
                if (dx or dy) and dx*dx+dy*dy < 4.5*r*r:
                    p=cortar(p,dx,dy)
            cor=tint(piso(x,y),u(.95,1.04))
            nivel=u(.015,.12)
            d=u(.919,.986)
            h=u(.12,.35)
            esc=u(.3,.9)
            def face(v,f,z):
                a,b=v
                return x+a*f,y+b*f,z
            for i,v in enumerate(p):
                a,b=p[i-1],v
                fora1,fora2=face(a,1,nivel),face(b,1,nivel)
                dentro1,dentro2=face(a,d,nivel+h),face(b,d,nivel+h)
                sombra=tint(cor,u(.8,.91))
                # Fissuras onde os empurrões das placas revelam o gelo.
                grau=.53*(1-y/615)+.21*cos(.04*x+.06*y)+u(-.31,.2)
                c=mix(sombra,0xc4e9f7,grau)
                if i%3==2:
                    c=mix(c,cor,.58)
                quad(fora1,fora2,dentro2,dentro1,c)
                tri(dentro1,dentro2,(x,y,nivel+h+esc*.07),tint(cor,u(.968,1.032)))
    for j in range(3950):
        y=u(0,770)
        x=u(margem(y,-1),margem(y,1))
        r=u(.36,2.77)*(.6+y/1000)
        c=piso(x,y)
        if j%35==0:
            ball(x,y,.51,r,r*.71,r*.44,tint(c,.76),6,2)
        else:
            k=u(.68,1.37)
            cor=tint(c,k) if j%8 else mix(c,0xc4e8f4,.75)
            tri((x-r,y,.54),(x+r,y+.29*r,.54),(x+.1*r,y-.63*r,.54),cor)


def pegadas():
    # Pegadas desencontradas sobre a parte congelada da estrada.
    trilhas=[[(377,788),(345,655),(278,544),(297,461)],
             [(328,391),(325,341),(305,276),(290,214),(315,119),(310,34)],
             [(448,401),(437,384),(409,341),(413,318)]]
    for pontos in trilhas:
        for a,b in zip(pontos,pontos[1:]):
            r=hypot(a[0]-b[0],a[1]-b[1])
            n=max(1,int(r/(12+.007*a[1])))
            for i in range(n):
                if rng.random()<.1:
                    continue
                x,y=ponto(a,b,i/n)
                f=.64+y*.00076
                x+=(-1 if i%2 else 1)*u(3,4.68)*f
                ang=(a[0]-b[0])/r + u(-.27,.27)
                c=tint(piso(x,y),u(.73,.91))
                box(x,y,.61,3.73*f,5.12*f,.14,c,-ang)
                box(x+ang*5*f,y+4.3*f,.61,3*f,1.86*f,.16,c,-ang)
                for s in [-1,0,1]:
                    box(x+s*f*1.2-ang*5*f,y-3.45*f,.59,f*.67,.91*f,.17,c,-ang)


def banco(lado):
    # Paredão de basalto, cornija azul irregular e ombro superior de neve.
    def borda(y):
        return (margem(y,lado)+5*sin(.101*y)+2*sin(.293*y)+2.7*cos(.155*y),
                32+4.6*cos(.035*y-1.7*lado)+u(-1.83,1.83))
    ant=None
    for i in range(114):
        y=i*8-30
        x,h=borda(y)
        parede=[(x+lado*dx,y+u(-1,1),z) for dx,z in [
            (0,-2), (u(-5,1),.23*h), (u(-4,3),.58*h), (-1,.98*h),
            (-5,h+2), (-4,h+7), (2,h+11), (18,h+14), (33,h+15)]]
        if ant:
            for k,c in enumerate([0x343247,0x464255,0x524a62,0x6994ab,
                                0x8cbde1,0xb6d7f1,0xd9e9f9,0xe7f2fa]):
                a,b,m,n=ant[k],parede[k],parede[k+1],ant[k+1]
                tri(a,b,m,tint(c,u(.87,1.06)))
                tri(a,n,m,tint(c,u(.89,1.07)))
            # Leve ondulação na parte de cima, inclusive junto à borda do quadro.
            a,b=ant[-1],parede[-1]
            xfora=700 if lado==1 else -50
            quad(a,b,(xfora,b[1],b[2]+3),(xfora,a[1],a[2]+3),tint(neve,u(.95,1.04)))
        ant=parede
        if i%3==0:
            tufo(x+lado*6,y,h+4,12,u(14,22),u(7,12),0xdbeeff,9)
        if i%7 in (0,1):
            for _ in range(num(1,3)):
                cristal(x-lado*5.5,y+u(-4,4),h+5,u(9,31),u(1.5,3))
        if i%8 in (2,3,4):
            shadow(x-lado*4,y,.16,15,22,.27)
        if i%3==1:
            r=u(48,88)
            tufo(x+lado*(r+u(11,24)),y,41,r,u(32,56),u(7,15))
        if i%3==0:
            for _ in range(2):
                X,Y=x-lado*u(0,14),y+u(-4,4)
                cor=pick([0x605767,0x625661,0x777189,0x574c5c])
                w=u(2.3,8.9)
                ball(X,Y,.16,w,.8*w,.71*w,cor,6,3)
                tufo(X,Y,w*.4,w*.87,w*.61,w*.34,0xb9d6eb,6)


def acumulos():
    # Quatro montículos marcam a transição para o gelo. Raspas pequenas
    # interrompem as bordas e deixam o leito liso sob os pés.
    for x,y,w,d,h in [(183,263,59,42,23),(198,257,42,27,26),
                      (160,497,57,45,19),(133,473,34,24,20),
                      (211,754,49,54,22),(212,772,57,44,22),
                      (497,328,59,39,19),(543,373,62,39,22),(559,403,36,24,18)]:
        tufo(x,y,.32,w,d,h,0xe1eefb,16)
        for _ in range(9):
            a=u(-.1,2*pi)
            X,Y=x+w*.88*cos(a),y+d*.88*sin(a)
            tufo(X,Y,.32,u(.12,.32)*w,u(.13,.36)*d,u(.11,.47)*h,0xd6e8f9,9)
    for s in (-1,1):
        for j in range(26):
            y=u(22,780)
            x=margem(y,s)-s*u(3,22)
            w=u(4,16)
            tufo(x,y,.17,w*.92,w*1.25,w*.31,0xbdd7eb,8)
            for k in range(3):
                X,Y=x+u(-8,8),y+u(-16,16)
                tufo(X,Y,.21,w*.34,w*.34,w*.17,0xb1d1e6,6)


def mata():
    # A abertura no alto à direita deixa a peça coberta de neve visível.
    for s in [-1,1]:
        for k in range(13):
            y=68+63*k+u(-29,29)
            x=margem(y,s)+s*u(36,95)
            if s==1 and 221<y<387:
                continue
            arvore(x,y,u(.45,.89),.53,41)
        for k in range(19):
            y=48+43*k+u(-13,13)
            x=margem(y,s)+s*u(17,89)
            if s==1 and 212<y<416:
                continue
            arvore(x,y,u(.26,.47),u(.16,.55),42)
    for x,y,a in [(38,64,.81),(54,199,1.02),(146,199,.84),(92,244,.84),
                  (63,294,.63),(99,334,.78),(25,420,1.07),(-18,519,.96),
                  (25,667,1),(72,676,.71),(80,763,.84),(146,813,.92),
                  (500,142,.78),(562,186,.85),(522,219,1.1),
                  (630,362,.66),(627,558,1.1),(653,675,.73)]:
        arvore(x,y,a,u(.03,.2),47)
        tufo(x,y,45,a*23,a*12,a*7)
        for _ in range(3):
            tufo(x+u(-13,14),y+u(-10,10),47,u(6,11),u(3,9),u(4,8))
    # Pequenas roseiras selvagens nos bancos de neve.
    for x,y,z in [(188,56,49),(109,166,52),(172,484,11),(182,736,16),
                  (460,342,10),(550,416,14),(625,522,45),(127,327,42),
                  (124,166,41),(68,474,44),(223,257,11),(201,701,41),
                  (481,206,44),(588,305,48),(607,628,43)]:
        for j in range(7):
            a=(x+u(-3,3),y,z-7)
            b=(x+u(-9,9),y+u(-3,3),z+u(5,14))
            c=(b[0]+u(-6,7),b[1]+u(-4,4),b[2]+u(5,13))
            beam(a,b,.99,0x5a3844,5,.75)
            beam(b,c,.75,0x634352,5,.29)
            if j%3==1:
                for k in range(4):
                    X,Y,Z=c[0]+u(-3,3),c[1]+u(-2,2),c[2]+u(-2,1)
                    ball(X,Y,Z,1.79,1.04,1.6,pick([0xc53442,0xfa3f2e,0xe5522f]),6,3)
                    ball(X-.55,Y,Z+1.12,.71,.62,.57,neve,5,2)


def equipamento():
    """Armário metálico inclinado e a tampa que se soltou ao lado da trilha."""
    x0,y0=577,252
    ang=-.548
    co,si=cos(ang),sin(ang)
    visor, chapa, luz = 0x13283e,0x508096,0x95ccd7
    def p(x,y,z):
        return x0+x*co-y*si, y0+.60*(x*si+y*co), z
    def bloco(x,y,z,w,d,h,c):
        box(*p(x,y,z),w,.6*d,h,c,ang)
    def parafuso(x,y,z,r=1):
        beam(p(x,y,z),p(x,y+2,z),r,marinho,8)
        beam(p(x,y+2,z),p(x,y+2.6,z),r*.82,latao,7,r*.71)
    # Corpo e porta vertical entreaberta, base de aço e juntas.
    bloco(7,-4,44,68,78,84,0x325065)
    bloco(7,-4,52,66,82,66,chapa)
    bloco(7,-4,84,71,82,7,luz)
    bloco(8,-4,89,73,84,7,neve)
    for sx in [-1,1]:
        c=7+sx*31
        bloco(c,35,55,5,6,63,0x25435c)
        bloco(c,38,55,2,1,60,0xa8d5dc)
        for z in [32,56,80]:
            parafuso(c,38,z)
    # Toldo coberto de gelo, pingentes e parafusos.
    for i in range(4):
        for j in range(4):
            x,y,z=p(24-i*16,23-j*18,92)
            tufo(x,y,z,u(13,20),u(9,15),u(4,10),0xe2effe)
    for c in (-28,-20,-16,23,28):
        cristal(*p(c,39,92),u(9,25),u(1.3,2.46))
    bloco(6,39.3,69,52,2,20,marinho)
    for i in range(6):
        bloco(6,40.4,62+2.6*i,44,1.92,1.2,chapa)
        bloco(6,41.1,62.4+2.6*i,44,.92,.46,luz)
    for c in (-17,29):
        parafuso(c,41,69)
    bloco(-44,-6,61,12,78,60,0x315e72)
    bloco(-45,-6,62,13,73,55,chapa)
    bloco(-44,-6,88,15,79,5,0xa6c8ce)
    bloco(-49,2,88,6,31,5,0xf8e2af)
    for y in [-31,-8,24]:
        bloco(-34,y,60,10,6,11,0x20344a)
        cylinder(*p(-35,y,56),1.74,9,latao,8)
    for i in range(8):
        tufo(*p(-42,-34+8*i,90),7.4,5.54,u(2,4))
    # Tampa lateral com painel de instrumentos, pinos e venezianas.
    bloco(-51,-6,62,1.1,64,45,marinho)
    bloco(-51.5,-6,62,1.15,61,41,0x476579)
    for k in range(4):
        bloco(-52,-6,46+k*3,1.6,47,1.46,visor)
        bloco(-52.53,-6,46.7+k*3,1.68,47,.64,luz)
    bloco(-52,-13,70,2,29,15,visor)
    bloco(-53,-13,70,1.5,25,11,0x27717a)
    for k in range(3):
        bloco(-54,-18+k*6,70,1,3.48,5.5,0x88e9ed)
    for Y in (14,-26):
        for Z in (43,78):
            beam(p(-52,Y,Z),p(-53,Y,Z),1.3,latao,7)
    for k in range(4):
        bloco(-53,8+k*3.9,70,1.64,2,13,marinho)
    # A moldura inferior ficou caída sobre o gelo. Fragmentos de vidro
    # azulado estão distribuídos em alturas diferentes, sobre o metal.
    def local(x,y,z):
        return p(-96+x,81+y,71+z)
    def tampa(x,y,z,w,d,h,c):
        bloco(-96+x,81+y,71+z,w,d,h,c)
    tampa(0,0,0,59,35,6,marinho)
    tampa(0,0,3,59,36,5,chapa)
    tampa(0,0,5.7,51,27,1.1,visor)
    for lado in (-1,1):
        tampa(0,16*lado,6,60,4,4,luz)
        tampa(28*lado,0,6,4,34,4,0xb2d4e0)
        for t in (-1,1):
            cylinder(*local(t*26.9,lado*14,8.1),1.18,1,latao,7)
    for k in range(33):
        X,Y,Z=u(-22,22),u(-10,9),u(6.63,8.21)
        larg,alt=u(4,8),u(3,6)
        v=[local(X+dx,Y+dy,Z+dz) for dx,dy,dz in
          [(-larg*.52,-alt*.45,0),(-larg*.47,alt*.48,.45),(larg*.5,alt*.52,.38)]]
        tri(*v,pick([0x9fdef1,0x70a1be,0xc7effd,0x446a87]))
    for i in range(5):
        tufo(*local(u(-25,25),u(-14,14),8),u(4,7),2.67,u(.84,2.22))
    for s in (-1,1):
        X,Y,Z=local(20*s,16,4)
        cristal(X,Y,Z,u(13,28),2.12)
        beam(local(21*s,-4,-67),local(21*s,11,-3),2.83,marinho,6)
        beam(local(21*s,-4,-18),local(21*s,11,-3),3.15,chapa,6)
        tufo(*local(21*s,4,-14),9,6,6)
    # Cabos que ainda ligam o painel ao gabinete.
    curva=[(-40,27,69),(-50,39,67),(-59,47,66),(-67,49,65),
           (-78,52,64),(-85,58,67),(-86,69,70)]
    for cor,q in [(0xc66e32,0),(0x2c4663,4)]:
        pts=[p(x,y+q,z) for x,y,z in curva]
        for a,b in zip(pts,pts[1:]):
            beam(a,b,1.45,cor,6)
        beam(pts[-2],ponto(pts[-2],pts[-1],.67),2.26,latao,7)
    shadow(525,280,1,38,19,.44)
    tufo(*p(-14,37,31),11,7,7)
    tufo(*p(12,45,33),18,9,8)
    tufo(*p(-38,38,32),8,6,6)


def gerar():
    estrada()
    pegadas()
    banco(-1)
    banco(1)
    acumulos()
    mata()
    equipamento()
    f,s=scene._faces,scene._shadows
    cab=struct.pack('<4s4I',b'DWC2',640,768,len(f)//40,len(s)//24)
    destino=PC/'recursos/mapas/neve2.mesh'
    destino.parent.mkdir(parents=True,exist_ok=True)
    destino.write_bytes(cab+f+s)
    print(f'{destino.name}: {len(f)//40:,} triângulos, {len(s)//24} sombras')


if __name__ == '__main__':
    gerar()
