"""Native Forest, MAYO00. Volumes e caminhos desenhados sobre as coordenadas do mapa."""
from scene import *
from arvores import tree, bush
from gramado import grass, flowers
from random import Random
from math import hypot

rng = Random(39176)
u, pick = rng.uniform, rng.choice

# As passagens da mata formam um circuito em volta da grelha.
trilhas = [
    [(368,-34,36),(372,45,39),(312,104,31),(238,173,34),(149,244,32),
     (124,331,31),(142,417,41),(205,468,39),(248,493,35)],
    [(242,173,29),(317,188,27),(390,191,24),(452,171,26),(508,170,29),
     (570,192,31),(670,205,26)],
    [(565,198,26),(568,240,30),(522,297,29),(476,362,28),(486,444,34),
     (451,522,36),(396,603,30),(443,694,28),(449,791,26)],
    [(463,471,25),(384,497,25),(310,482,31),(234,486,31),(158,524,37),
     (100,559,32),(72,620,36),(-32,736,38)],
    [(286,194,17),(305,260,17),(322,314,20)]
]
pontos = []
for tr in trilhas:
    for (x,y,r),(a,b,q) in zip(tr,tr[1:]):
        dx, dy = a-x, (b-y)*1.23
        pontos.append((x, y, r, dx, dy, q-r, 1/(dx*dx+dy*dy)))
def trilha(x,y):
    dist = 1e6
    for a,b,r,dx,dy,dr,inv in pontos:
        i,j = x-a,(y-b)*1.23
        if abs(i)>170 or abs(j)>178:
            continue
        t = min(1,max(0,(i*dx+j*dy)*inv))
        dist = min(dist, hypot(i-t*dx,j-t*dy) / (r+t*dr))
    return dist + .095*sin(x*.102+y*.043) + .068*cos(x*.051-y*.16) + .067*sin(y*.29+x*.107)

def clamp(v): return min(1, max(0, v))
def mix(a,b,t):
    t = clamp(t)
    return sum(round(((a>>s)&255)*(1-t)+((b>>s)&255)*t)<<s for s in (0,8,16))

# As clareiras são mais quentes do que os recortes de luz junto à mata.
def borda(x,y):
    return min(hypot((x-35)/94,(y-382)/131),
               hypot((x-105)/148,(y-66)/167),
               hypot((x-570)/154,(y-0)/122),
               hypot((x-634)/151,(y-384)/121),
               hypot((x-626)/128,(y-644)/133),
               hypot((x-217)/201,(y-760)/94))
def luz(x,y):
    mancha = (.46 + .21*sin(.049*x+.027*y+1.3*cos(y*.053)) + .12*sin(.044*x-.086*y)
              + .08*cos(.073*x+.091*y) + .06*sin(.133*x+.247*y))
    return clamp(mancha + clamp((borda(x,y)-.92)*2)*.28 - clamp((1.21-borda(x,y))*2)*.55)

def pigmento(x,y):
    d, t = trilha(x,y), luz(x,y)
    cor = mix(0x31805d, 0x75b44f, t*1.95)
    cor = mix(cor, 0xb8d95f, (t-.5)*1.84)
    cor = mix(cor, 0xcbd065, (1.55-d)*1.16)
    cor = mix(cor, mix(0xc09656,0xeec97e,t), (1.10-d)*1.62)
    return tint(cor, u(.968,1.034))

# Malha contínua de triângulos intercalados, sem bordas abertas no enquadramento.
linhas = []
for j in range(-2,132):
    linhas.append([(i*10+u(-2.85,2.85),j*6+u(-1.85,1.85),0) for i in range(-2,68)])
for p,q in zip(linhas,linhas[1:]):
    for i in range(1,len(p)):
        a,b,c,d=p[i-1],p[i],q[i],q[i-1]
        if rng.random()<.5: a,b,c,d=b,c,d,a
        for pontos3 in ((a,b,c),(a,c,d)):
            x,y,_ = (sum(coords)/3 for coords in zip(*pontos3))
            tri(*pontos3,pigmento(x,y))

def reservado(x,y):
    return (224<x<408 and 299<y<409 or 174<x<238 and 314<y<366 or
            hypot(x-490,(y-285)*1.52)<24)
def rocha(x,y,z,r,cor,alto=1.0):
    fase = u(0,1)
    base, ombro, topo = [], [], []
    n = rng.randint(5,8)
    for i in range(n):
        a = i*tau/n + fase
        dx, dy = cos(a)*u(.85,1.12)*r, sin(a)*u(.51,.69)*r
        base.append((x+dx, y+dy, z-r*.09))
        ombro.append((x+dx*.89, y+dy*.89, z+r*alto*u(.28,.62)))
        topo.append((x+dx*.5-r*.12, y+dy*.54, z+r*alto*u(.65,.92)))
    for i in range(n):
        quad(base[i-1],base[i],ombro[i],ombro[i-1],tint(cor,u(.68,.9)))
        quad(ombro[i-1],ombro[i],topo[i],topo[i-1],tint(cor,u(.91,1.15)))
        tri(topo[i-1],topo[i],(x-r*.09,y,z+r*alto*.85),tint(cor,1.18))

# Lascas claras e seixos rasos marcam o piso batido.
for _ in range(2950):
    x,y=u(0,640),u(0,768)
    if reservado(x,y): continue
    d=trilha(x,y)
    if d<1.04:
        if rng.random()<.125:
            rocha(x,y,.07,u(1,3.8),pick([0xcba86a,0xc59d67,0xe1c589]),.36)
            continue
        cor=pick([0xc6965c,0xe8c281,0xf9dd95,0xffe1a8])
    else:
        cor=tint(pigmento(x,y),pick([1.12,1.14,.86,.81]))
    w=u(1,6.7)
    quad((x-w,y,.072),(x-.44*w,y-.21*w,.072),(x+w,y+.12,.072),(x+.41*w,y+.23*w,.072),cor)

# Recortes de vegetação agrupados em ilhas. Não cobrem a arena de batalha.
for _ in range(2500):
    cx,cy=u(0,640),u(0,768)
    d=trilha(cx,cy)
    if d<.8 and rng.random()<.94: continue
    s=u(.65,1.32)*(.75 if d<1.03 else 1)
    sombra=.81+.37*luz(cx,cy)
    for i in range(rng.randint(3,8)):
        x,y=cx+u(-10,10),cy+u(-5.2,5.2)
        if not reservado(x,y):
            grass(x,y,s*u(.68,1.39),sombra,.12)
for _ in range(156):
    x,y=u(5,635),u(5,762)
    if trilha(x,y)<1.06 or borda(x,y)<.88 or reservado(x,y): continue
    cor = pick([0xffeb7a,0xfff5dc,0xffaf7f,0xffdf66,0xe2ecff,0xbecaff])
    for _ in range(rng.randint(3,8)):
        flowers(x+u(-8,8),y+u(-5,5),u(.65,1.42),cor)
for x,y,col in [(502,130,0xfeeb99),(399,228,0xffd16f),(536,258,0xffede0),
                (622,144,0xffb87b),(346,287,0xc4d0ff),(434,106,0xffec8e)]:
    for _ in range(11):
        flowers(x+u(-12,12),y+u(-5,5),u(.73,1.63),col)

# Escarpa da entrada oeste, de pedras partidas e musgo.
for j in range(5):
    for i in range(3):
        x,y = i*39-15+u(-12,12), 247-j*52+u(-8,8)-i*8
        s=u(35,56)
        h=u(1.3,2.1)
        rocha(x,y,0,s,pick([0x86644a,0x977963,0xa88762,0x755245]),h)
        rocha(x-4,y,s*h*.74,s*.54,pick([0x5d8b45,0x6b9842,0x7ba04f]),.47)
        for _ in range(10): grass(x+u(-10,9),y+u(-8,7),1.5,.92,s*h*.925)

# Copas em camadas. As da frente ficam além da saída jogável.
bosque = [
    (152,47,1.36),(209,29,1.06),(182,89,1.09),(149,161,.98),
    (483,60,1.1),(528,48,1.42),(615,87,1.49),(667,60,1.31),(572,101,.94),(507,81,.78),
    (-26,393,1.47),(42,396,1.14),(-3,423,1.26),(46,462,.84),
    (647,418,1.19),(613,422,1.05),(566,401,.87),(640,476,1.21),(584,457,1.03),
    (605,646,1.11),(649,689,1.21),(555,660,1.13),(635,738,1.33),
    (562,772,1.13),(517,807,1.27),(392,808,1.06),(324,796,1.05),
    (247,800,1.12),(173,809,.91),(105,794,1.04),(46,827,.97)]
for x,y,s in bosque:
    tree(x,y,s,u(.79,1.04))
for x,y in [(199,126),(163,144),(144,175),(109,221),(88,256),(54,292),
            (34,414),(71,438),(33,475),(476,80),(500,96),(531,118),
            (554,105),(581,114),(621,105),(645,130),(623,324),(585,338),
            (551,362),(523,384),(540,419),(560,449),(581,472),(542,569),
            (582,549),(546,635),(519,674),(500,706),(111,705),(182,696),
            (229,712),(292,687),(354,694),(411,747)]:
    for _ in range(2):
        bush(x+u(-15,15),y+u(-6,6),u(.7,1.3),u(.85,1.17))
    if rng.random()<.47:
        rocha(x-8,y+9,0,u(6,14),pick([0x809276,0x9e8a6b,0x938470]))
    for _ in range(18):
        grass(x+u(-20,20),y+u(-1,13),u(1.28,2.02),u(.77,1.07),.17)

# Marcas tecnológicas da clareira. Grelha, tampa quadrada e poço circular.
def tampa(cx,cy,w,d,ang,grade):
    def p(x,y,z):
        return cx+x*cos(ang)-y*sin(ang)/.6,cy+x*sin(ang)*.6+y*cos(ang),z
    def bloco(x,y,z,larg,prof,h,cor):
        box(*p(x,y,z),larg,prof,h,cor,ang)
    moldura=0x897760 if grade else 0x887561
    shadow(cx,cy+4,.19,w*.59,d*.66,.22)
    bloco(0,0,.9,w,d,1.8,moldura)
    bloco(0,0,1.94,w-7,d-5,.72,0x524d44)
    bloco(0,0,2.4,w-14,d-9,.5,0x222933 if grade else 0x977c5b)
    if grade:
        for i in range(-11,12):
            bloco(i*5.77,0,2.91,2.05,d-10,.75,0x434a4d)
        for j in range(-8,9):
            bloco(0,j*4.2,3.23,w-13,1.31,.76,0x414a52)
        for i in [-1,1]:
            bloco(i*34,0,3.66,3.1,d-10,.81,0x656563)
        for i in range(12):
            bloco(-59+i*3.4,d/2-4,3.15,2.4,2.7,1.45,0xe99835 if i in [1,2,4,5,8,10,11] else 0x583f34)
    else:
        for i in [-1,1]:
            bloco(0,i*9.4,2.81,21,1.6,.58,0x453932)
    for i in [-1,1]:
        for j in [-1,1]:
            cylinder(*p(i*(w*.5-5),j*(d*.5-3.2),2.4),1.64,1.2,0xc6ae87,6)
tampa(318,354,156,86,.212,True)
tampa(206,340,46,37,.207,False)
shadow(491,289,.16,22,13,.32)
cylinder(490,287,.24,21.8,3.6,0x3d5444,32)
cylinder(490,287,3.84,20.6,.83,0x7e9c62,32)
ring(490,287,4.71,19.5,1.36,0x577344,32)
ring(490,287,4.61,17.3,.44,0xb4ae76,32)
cylinder(490,287,4.67,15,.46,0x9b9569,24)
ring(490,287,5,14.95,.58,0x676c4a,32)
box(490,287,5.17,19.6,9.4,.4,0x4e4e42,-.32)
box(490,287,5.46,16.7,8.4,.25,0xab956c,-.32)
box(490,287,5.69,13.9,5.9,.36,0xc5ad80,-.32)
box(490,287,5.91,7.2,1.23,.29,0x7d694d,-.32)
for i in (-1,1):
    box(490+i*9.8,287-i*1.9,5.63,2.66,8.1,.75,0x303637,-.32)
    cylinder(490+i*16.3,287-i*3.1,5.2,1.13,1,0xd8c68b,7)
    for j in (-1,1):
        ang=.82*j
        cylinder(490+i*cos(ang)*16,287+i*sin(ang)*9.6,4.64,.82,1.06,0x82794f,6)
save('forest',640,768)
