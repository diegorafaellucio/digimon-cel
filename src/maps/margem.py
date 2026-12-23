"""MAYO01 — margem da Floresta Nativa. Malha estática em coordenadas do mapa."""
from math import hypot
from random import Random

from scene import *
from arvores import tree, bush
from gramado import grass, flowers


rng = Random(37119)
u, pick = rng.uniform, rng.choice


def saturar(t):
    return min(1, max(0, t))


def mix(a, b, t):
    t = saturar(t)
    return sum(round(((a>>s)&255)*(1-t)+((b>>s)&255)*t)<<s for s in (0,8,16))


# Cada entrada é y,x. A parede da margem e o gramado compartilham os mesmos vértices.
contorno = [(-30,-33), (196,-33), (226,-10), (239,13), (251,32),
            (270,44), (319,54), (359,56), (389,70), (412,76),
            (470,79), (529,74), (549,85), (567,115), (587,168),
            (603,205), (622,245), (644,286), (682,365)]


def margem(y):
    for (a,x),(b,w) in zip(contorno,contorno[1:]):
        if y <= b:
            return x+(w-x)*(y-a)/(b-a) + 1.5*sin(.18*y) + .85*cos(.33*y)
    return 365


# Quatro acessos e uma derivação curta junto à cabine. O chão é gasto, ainda gramado.
trilhas = [
    [(198,-30,40),(200,88,41),(177,143,34),(181,231,31),(202,307,37),
     (278,345,38),(364,357,44),(429,356,36),(541,332,42),(625,346,35),(800,348,40)],
    [(-20,136,32),(97,137,33),(179,165,34)],
    [(198,91,29),(313,104,22),(471,104,22),(568,158,25),(568,235,25),(541,332,37)],
    [(350,262,26),(365,355,33),(386,448,43),(384,532,39),(388,673,43)]
]
eixos = []
for linha in trilhas:
    for (x,y,r),(a,b,q) in zip(linha,linha[1:]):
        dx, dy = a-x,(b-y)*1.36
        eixos.append((x,y,r,dx,dy,q-r,1/(dx*dx+dy*dy)))


def caminho(x,y):
    d = 20
    for a,b,r,dx,dy,dr,inv in eixos:
        i,j = x-a,(y-b)*1.36
        if abs(i)>240 or abs(j)>255:
            continue
        t = saturar((i*dx+j*dy)*inv)
        d = min(d,hypot(i-t*dx,j-t*dy)/(r+t*dr))
    return d + .13*sin(x*.083+y*.047) + .09*cos(.057*x-.14*y) + .06*sin(y*.29+x*.107)


def luz(x,y):
    t = (.56 + .19*sin(.048*x+.027*y+1.3*cos(y*.057)) + .12*sin(.044*x-.083*y)
         + .083*cos(.073*x+.091*y) + .07*sin(.133*x+.247*y))
    borda = min(hypot((x-20)/112,(y-21)/78), hypot((x-477)/224,(y+11)/77),
                hypot((x-782)/120,(y-94)/160), hypot((x-676)/172,(y-631)/165),
                hypot((x-340)/134,(y-197)/98), (x-margem(y))/26)
    return saturar(t + .21*saturar(borda-1) - .52*saturar((1.36-borda)*1.7))


def pigmento(x,y):
    t,d = luz(x,y),caminho(x,y)
    cor = mix(0x2e7b57,0x73b34d,t*1.95)
    cor = mix(cor,0xb6da60,(t-.49)*1.85)
    cor = mix(cor,0xc3cf60,(1.64-d)*.76)
    cor = mix(cor,mix(0xc29750,0xedc87c,t),(1.18-d)*.83+(.15 if 266<y<326 and 310<x<399 else 0))
    return tint(cor,u(.963,1.034))


def solo():
    bordas = []
    for y in range(-15,672,5):
        x = margem(y)
        fila = [(x,y,0)]
        fila += [(x+(791-x)*i/81+u(-1.8,1.8),y+u(-1.05,1.05),0) for i in range(1,82)]
        if bordas:
            for i in range(1,len(fila)):
                a,b,c,d = anterior[i-1],anterior[i],fila[i],fila[i-1]
                if rng.random()<.5:
                    a,b,c,d = b,c,d,a
                for pontos in ((a,b,c),(a,c,d)):
                    px,py,_ = (sum(t)/3 for t in zip(*pontos))
                    tri(*pontos,pigmento(px,py))
        anterior = fila
        bordas.append([(x,y,0),(x-u(.3,2),y,u(-5,-2.7)),(x+u(-2,2),y,u(-19,-11)),
                       (x-u(1,4),y,u(-29,-23)),(x-u(4,7),y,-35)])
    for a,b in zip(bordas,bordas[1:]):
        for i,cor in enumerate([0x5b8e42,0x967354,0x765644,0x5d4944]):
            quad(a[i],b[i],b[i+1],a[i+1],tint(cor,u(.77,1.18)))


def lago():
    # O nível da água fica 32 unidades abaixo da grama.
    z = -32
    anterior = []
    for b in range(175,659,4):
        fila = [(a+u(-3.8,3.8),b+u(-1,1),z) for a in range(-32,370,13)]
        if anterior:
            for i in range(1,len(fila)):
                if fila[i-1][0]>margem(b)+18:
                    break
                a,f,c,d = anterior[i-1],anterior[i],fila[i],fila[i-1]
                for pts in [(a,f,c),(a,c,d)]:
                    x,y,_ = (sum(t)/3 for t in zip(*pts))
                    prof = margem(y)-x+3*sin(.42*y)+4*sin(.16*x+y*.12)
                    tom = .49+.25*cos(.054*x-.086*y)+.12*sin(.41*y+.083*x)
                    cor = mix(0x135b83,0x168ca2,tom)
                    tri(*pts,mix(cor,0x40c0bc,(43-prof)/41))
        anterior = fila
    for _ in range(350):
        y = u(230,624)
        x = u(0,margem(y)-5)
        if x<0:
            continue
        luz = pick([0x45c3c9,0x96e4cd,0x38b7c3,0x40c3b8,0xddf5de,0x69ded6])
        w,h = u(1.4,8.6),u(.33,1)
        quad((x-w,y,z+.12),(x,y-h,z+.12),(x+w,y-.12,z+.12),(x+w*.38,y+h,z+.12),luz)
    for x,y,r in [(13,319,8),(27,315,5),(17,331,4),(51,445,11),(33,450,6),
                  (48,457,7),(41,516,7),(29,523,10),(137,607,8),(154,605,5)]:
        sombra = z+.36
        shadow(x+1,y+1,sombra,r*1.2,r*.74,.31)
        ang = u(0,tau)
        for i in range(12):
            a,b = ang+i*.487,ang+(i+1)*.487
            tri((x,y,sombra),(x+r*cos(a),y+.6*r*sin(a),sombra+.44),
                (x+r*cos(b),y+.6*r*sin(b),sombra+.44),tint(0x75ba52,u(.88,1.14)))
        if r>8:
            for i in range(7):
                a = tau*i/7
                ball(x+2*cos(a),y+1.2*sin(a),z+2,1.8,1.2,1.5,0xffb6c3,5,3)
            ball(x,y,z+3,1.9,1,1.5,0xffc35c,6,3)


tampas = [(209,176,13,.42),(209,532,18,-.45),(686,112,12,.29)]


def reservado(x,y):
    return (x<margem(y)+3 or 270<x<410 and 193<y<288 or
            any(hypot(x-a,(y-b)/.6)<r+2 for a,b,r,_ in tampas))


def gramado():
    for _ in range(2400):
        x,y = u(0,768),u(0,640)
        if reservado(x,y):
            continue
        w = u(1,6.7)
        if caminho(x,y)<.9:
            cor = pick([0xc6965c,0xe8c281,0xf9dd95,0xffe1a8,0xb9ae59])
        else:
            cor = tint(pigmento(x,y),pick([1.12,1.14,.87,.83]))
        quad((x-w,y,.072),(x-.44*w,y-.21*w,.072),(x+w,y+.12,.072),(x+.41*w,y+.23*w,.072),cor)
    for _ in range(2150):
        cx,cy = u(0,768),u(0,640)
        d = caminho(cx,cy)
        if d<.73 and rng.random()<.9:
            continue
        s = u(.62,1.36)*(.72 if d<1.06 else 1)
        sombra = .8+.37*luz(cx,cy)
        for _ in range(rng.randint(3,8)):
            x,y = cx+u(-10,10),cy+u(-5,5)
            if not reservado(x,y):
                grass(x,y,s*u(.68,1.38),sombra,.12)
    for _ in range(136):
        x,y = u(0,768),u(0,640)
        if reservado(x,y) or caminho(x,y)<1.12:
            continue
        cor = pick([0xffed98,0xfff5dc,0xffaf7f,0xffdf66,0xe2ecff,0xbecaff])
        for _ in range(rng.randint(2,6)):
            flowers(x+u(-7,7),y+u(-4,4),u(.68,1.4),cor)


def arvoredo():
    for x,y,s in [
        (-16,94,1.15),(49,83,1.03),(89,50,.94),(15,39,1.17),
        (328,50,.91),(385,32,1.05),(453,26,.87),(522,47,1.16),
        (581,29,1.31),(659,59,1.07),(732,58,1.38),(779,104,1.43),
        (738,118,1.05),(763,158,1.18),(724,193,.84),(751,215,1.22),(798,240,.87),
        (596,570,.94),(562,599,1.10),(622,606,.92),(735,621,1.07),
        (674,643,1.16),(793,627,1.23),(719,702,1.25),(665,719,1.3),(808,687,1.45)
    ]:
        tree(x,y,s,u(.83,1.04))
    for a,b in [(7,94),(92,78),(340,47),(415,38),(489,43),(587,34),(646,75),
                (708,99),(697,170),(716,219),(762,233),(547,584),(597,630),(644,601),(774,544)]:
        for _ in range(3):
            bush(a+u(-25,25),b+u(-10,10),u(.55,1),u(.78,1.04))

def canteiro(x,y,z,s):
    sombra = pick([0x348250,0x468c36,0x609f3d,0x508c42,0x5f9e3a])
    for i in range(9):
        a = (i+u(-.28,.28))*tau/9
        r = u(4.7,11.6)*s
        h = u(4.2,9.6)*s
        def pt(d,t,alto):
            return (x+r*(d*cos(a)-t*sin(a)),y+.6*r*(d*sin(a)+t*cos(a)),z+h*alto)
        base,cume,ponta = pt(0,0,0),pt(.47,0,1),pt(1,.09,u(.13,.81))
        for lado in [-1,1]:
            aba = pt(.56,lado*.22,.72)
            tri(base,aba,cume,tint(sombra,.93+lado*.11))
            tri(cume,aba,ponta,tint(sombra,1.28+lado*.17))


def beira():
    for y in range(238,650,3):
        x = margem(y)
        canteiro(x+u(2,13),y,0,u(.68,1.58))
        canteiro(x+u(7,23),y+u(1,4),0,u(.73,1.21))
    for y,cor in [(240,0xffefed),(255,0xff7646),(285,0xfbe9ff),(302,0xb8afff),
                  (372,0xffeded),(387,0xfe7851),(458,0xc1b7ff),(479,0xff7142),(505,0xff8b4b),
                  (557,0xfff7de),(577,0xff9851),(598,0xffe9fd),(631,0xffe4dd),(645,0xd4b5fa)]:
        for i in range(4):
            b = y+u(-6,6)
            flowers(margem(b)+u(5,25),b,u(1.91,2.97),cor,u(5.2,8.5))
    for a in [283,348,419,502,539,568,594,610]:
        for _ in range(4):
            y = a+u(-4,4)
            x = margem(y)-u(7,12)
            h = u(15,27)
            dx = u(-4,2)
            beam((x,y,-33),(x+dx,y,h-30),.61,0x68974a,4,.36)
            beam((x+dx,y,h-32),(x+dx*1.14,y,h-26),1.28,0xab653b,6,1)
            canteiro(x,y,-32,u(.6,1))


def bueiro(x,y,r,a):
    shadow(x,y,.08,r*1.38,r*.84,.48)
    cylinder(x,y,0,r,1.1,0x3f5c49,28)
    cylinder(x,y,1,r*.91,.54,0x7e9589,28)
    ring(x,y,1.35,r*.89,.81,0xc2ccaf,28)
    ring(x,y,1.54,r*.62,.4,0x59685a,20)
    for i in [-1,1]:
        px,py = x+.4*i*r*cos(a), y+.24*i*r*sin(a)
        box(px,py,1.74,2.7,r*.38,.35,0x324544,a)
    for i in range(8):
        t = i*tau/8
        cylinder(x+.76*r*cos(t),y+.456*r*sin(t),1.45,.83,.68,0xc7dbbe,5)
    for i in [-1,0,1]:
        box(x,y+i*2.4,1.84,r*.43,1.2,.38,0xb1c5aa,a)


def cabine():
    angle = -.264
    c,s = cos(angle),sin(angle)
    def p(x,y,z):
        return (341+c*x-s*y/.6,249+.6*s*x+c*y,z)
    def bloco(x,y,z,w,d,h,cor):
        box(*p(x,y,z),w,d,h,cor,angle)
    shadow(340,244,.09,125,61,.41)
    shadow(351,257,.11,85,43,.36)
    # Piso elevado com soleira e juntas escuras. O batente abre para o sul.
    bloco(0,0,2,108,67,5,0x593c35)
    for i in range(-5,6):
        bloco(i*9.45,0,5,9.16,66,2.3,tint(0xac784b,u(.89,1.15)))
    bloco(0,32.5,4.4,91,4,4.7,0xd6a562)
    bloco(0,-28.8,47,101,5,90,0x503d3b)
    for i in range(-5,6):
        bloco(i*8.7,-26.3,48,8.2,2,86,tint(0x81533c,u(.89,1.12)))
    for lado in [-1,1]:
        bloco(lado*49,-1,46,6,61,90,0x694130)
        for i in range(10):
            bloco(lado*49,i*6-27,47,7.6,5.67,88,tint(0xa3653e,u(.88,1.14)))
        for y in [-30,31]:
            bloco(lado*49,y,48,10,7,91,0xcd9359)
            bloco(lado*49,y,5,12,8.3,10,0x4d5051)
            bloco(lado*49,y,11,12,8.3,2,0xc9844d)
            bloco(lado*49,y,82,11,8,6,0x8a4531)
            for alto in (5,16,83):
                ball(*p(lado*49,y+4,alto),1.36,1,1.36,0xf8ca75,6,4)
        beam(p(lado*27,31,89),p(lado*47,31,68),3.2,0xb66a42,5)
        bloco(lado*43,0,10,4,57,7,0x79503b)
    # Bacia de cerâmica com borda oval e duas áreas de apoio.
    shadow(342,250,6.34,27,30,.39)
    def oval(rx,ry,z):
        return [p(rx*cos(tau*i/30),2+ry*sin(tau*i/30),z) for i in range(30)]
    ultimo = oval(18,22,6)
    for rx,ry,h,cor in [(20,23,10,0xa1b7af),(19,22,12,0xe8edd7),(14,19,12.6,0xfffae4),
                         (11,16,8.6,0xbecbc0),(9,13,7.2,0x718680),(0,0,7.2,0x417481)]:
        novo = oval(rx,ry,h)
        for i in range(30):
            quad(ultimo[i-1],ultimo[i],novo[i],novo[i-1],cor)
        ultimo = novo
    for lado in [-1,1]:
        bloco(21*lado,2,8,9,26,3.6,0xe3e4c8)
        for j in range(6):
            bloco(21*lado,2+j*4-10,10,8,.86,1,0xfff4dc)
    beam(p(33,3,25),p(45,3,25),1.72,0x5a6059)
    beam(p(34,3,25),p(43,3,25),5.1,0xfff4dc,10)
    bloco(38,6,20,8.9,.4,10,0xffefd4)
    # Estrutura de aço pintada, telhas planas e aba de cobre avermelhado.
    bloco(0,0,94,117,70,10,0x804235)
    for i in range(-3,4):
        bloco(i*15.5,0,100,15.1,65,3,tint(0x76888b,u(.88,1.15)))
        if i<3:
            bloco(i*15.5+7.75,0,101,1.64,66,2.5,0x9ba9a6)
    for lado in [-1,1]:
        bloco(lado*57,0,99,5,71,8,0xc75835)
        bloco(0,lado*34,99,118,3.6,8,0xda643a)
        bloco(0,lado*35.6,101,118,.73,1.7,0xffaa5c)
        for i in range(-3,4):
            cylinder(*p(i*17.5,lado*34,103),1.34,.8,0xffbe78,6)
    for i in range(-2,3):
        for j in range(2):
            a,b,_ = p(i*21,-44-j*7,0)
            bush(a,b,1.29,u(.7,.94))
    for lado in [-1,1]:
        for i in range(5):
            a,b,_ = p(lado*u(74,77),i*13-33,0)
            bush(a,b,u(1.1,1.33),u(.81,1.04))
            bush(a,b,u(.94,1.17),u(.85,1.03),16)
            bush(a+lado*11,b+4,u(.86,1.3),u(.81,1.1))
    # A hera enraíza atrás da cabine e dobra sobre o canto nordeste da cobertura.
    for i in range(6):
        bush(*p(76-i*2,-31,0)[:2],1.27,.93,i*18)
    for x,y,t in [(45,-23,1.21),(55,-14,.95),(29,-27,.93),(38,-9,.78),(21,-18,.57),(50,3,.57)]:
        a,b,h = p(x,y,102)
        bush(a,b,t,1,h)
    for x,y in [(10,-15),(36,6),(12,-22),(48,13),(27,-5),(58,5)]:
        canteiro(*p(x,y,101.5),.68)
    for x,y,l in [(18,-18,7),(40,0,10),(49,-6,9)]:
        for i in range(l):
            a = x + 1.7*sin(.94*i)
            b = y+i*2.9
            al = 103.8+.8*cos(i*.4)
            base = p(a,b,al)
            fim = p(x+1.7*sin(.94*(i+1)),b+2.9,al)
            beam(base,fim,.61,0x517c39,4)
            k = (-1 if i%2 else 1)*u(4,6)
            ponta = p(a+k,b+3,al)
            for s0 in [-1,1]:
                aba = p(a+k*.58+s0*1.26,b+1.2-s0*1.8,al+.9)
                quad(base,aba,ponta,p(a+k*.46,b+1.4,al+1.8),pick([0x79ad3c,0x87c447,0x68a139,0x9bce42]))


solo()
lago()
gramado()
arvoredo()
beira()
for x,y,dx,dy,h in [(661,152,-1,-4,13),(656,186,1,-3,17),(673,165,-8,13,4),
                     (676,243,14,12,2),(742,237,13,-11,11),(675,511,4,-6,13)]:
    cor = pick([0x80513c,0x644136,0x9e6646])
    beam((x,y,0),(x+dx,y+dy,h),2.4,cor,6,1.9)
    beam((x+dx,y+dy,h),(x+dx*1.03,y+dy*1.03,h+.87),1.73,0xd4a565,6,1.3)
    for i in [-1,1]:
        grass(x+i*2,y+.6,1.42,.94)
for tampa in tampas:
    bueiro(*tampa)
cabine()
save('margem',768,640)

