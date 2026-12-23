"""MAYO03. Clareira da árvore seca e depósito cercado da Floresta Nativa."""
from scene import *
from arvores import tree, bush, _tuft
from gramado import grass, flowers
from math import hypot
from random import Random

rng = Random(11203)
u, pick = rng.uniform, rng.choice

def mix(a, b, f):
    f = min(1, max(0, f))
    return sum(round(((a >> s) & 255)*(1-f)+((b >> s) & 255)*f) << s for s in (0,8,16))

# Centros das saídas projetados da grade de colisão 100 × 100 do MAYO03.MAP.
# Norte (274,26), oeste (-4,474), leste (770,147) e sudeste (774,519).
# O pisoteio do gramado é mais claro e mais baixo nesses quatro corredores.
tracos = [
    [(271,-24,47),(283,73,40),(353,126,39),(400,175,35),(410,232,34),
     (390,280,35),(342,313,38),(240,341,44),(173,392,39),(98,446,40),(-28,479,58)],
    [(408,201,34),(489,173,36),(559,123,36),(636,118,26),(709,150,28),(788,151,41)],
    [(407,247,31),(436,302,29),(473,351,43),(494,423,43),(548,480,41),
     (639,507,43),(712,520,41),(783,519,51)],
    [(144,421,22),(183,477,27),(258,513,23),(366,526,22),(473,484,21),(504,449,21)]
]
trechos = []
for curva in tracos:
    for (x,y,w),(a,b,v) in zip(curva,curva[1:]):
        dx,dy=a-x,(b-y)*1.28
        trechos.append((x,y,w,dx,dy,v-w,1/(dx*dx+dy*dy)))

def trilha(x,y):
    d = 5
    for a,b,w,dx,dy,dw,k in trechos:
        if abs(a-x)>216 or abs(b-y)>154: continue
        i,j=x-a,(y-b)*1.28
        t=min(1,max(0,(dx*i+dy*j)*k))
        d=min(d,hypot(i-dx*t,j-dy*t)/(w+dw*t))
    return d+.12*sin(.084*x-.15*y)+.078*cos(.21*x+.37*y)+.07*cos(.41*y-.05*x)

def mancha(x,y):
    return hypot(x-359,(y-433)*1.25)+4.4*sin(.14*x+.22*y)+2*cos(.31*y-.25*x)

def luz(x,y):
    orla=min(hypot(x*.69,y-166)/172,hypot(x-729,1.24*(y-317))/152,
             hypot(x-449,1.39*(y+12))/102,hypot(x-729,1.2*y)/101,
             hypot(x-409,2*(y-683))/176,hypot(x-20,y-661)/132)
    return (.62+.21*sin(.043*x+.059*y+sin(.13*y))
            +.12*cos(.052*y-.026*x)+.10*sin(.17*y+.09*x)+.06*cos(.21*x-.13*y)
            -.53*min(1,max(0,(1.4-orla)*1.65)))

def pigmento(x,y):
    d=trilha(x,y)
    sol=luz(x,y)
    c=mix(0x277458,0x70af4e,sol*1.91)
    c=mix(c,0xb1d85d,(sol-.5)*1.96)
    c=mix(c,0xc1d96a,(1.54-d)*.78)
    c=mix(c,mix(0xcda568,0xf0cc7d,sol),(.92-d)*.99)
    # Grama queimada em torno da árvore. O centro escuro é terra exposta.
    r=mancha(x,y)
    c=mix(c,0xdca651,(68-r)/16)
    c=mix(c,0x9d6342,(54-r)/13)
    c=mix(c,0x6c4138,(32-r)/19)
    if x+1.92*y < 159:
        c=mix(0x147e94,0x36cbbe,.4+.5*sin(.3*y+.02*x))
    return tint(c,u(.963,1.026))

def ocupado(x,y):
    return (hypot(x-208,1.37*(y-268))<26 or hypot(x-710,1.4*(y-112))<25 or
            hypot(x-360,1.38*(y-436))<20 or x+1.9*y<168)

anterior=[]
for y in range(-12,661,6):
    linha=[(x+u(-2.3,2.3),y+u(-1.8,1.8),0) for x in range(-20,797,9)]
    for a,b,c,d in zip(anterior,anterior[1:],linha[1:],linha):
        if rng.random()<.5:a,b,c,d=b,c,d,a
        for face in [(a,b,c),(a,c,d)]:
            x0,y0,_=[sum(v)/3 for v in zip(*face)]
            tri(*face,pigmento(x0,y0))
    anterior=linha

def folha(x,y,z,w,t,c):
    def v(a,b,h):
        return x+w*(a*cos(t)-b*sin(t)),y+w*.62*(b*cos(t)+a*sin(t)),z+w*h
    l,m,r=v(-1,0,0),v(0,0,.21),v(1,0,.11)
    for s in [-1,1]:
        a=v(-.12,.53*s,.12)
        tri(l,m,a,c)
        tri(m,a,r,tint(c,.85 if s==1 else 1.13))

# Pequenos acentos de luz no relvado e agrupamentos de flores junto à mata.
for _ in range(2730):
    x,y=u(0,768),u(0,640)
    if ocupado(x,y):continue
    w=u(.8,5.5)
    cor=tint(pigmento(x,y),pick([.86,1.12,1.15]))
    quad((x-w,y,.08),(x-w*.44,y-.22*w,.08),(x+w,y+.08,.08),(x+w*.24,y+w*.21,.08),cor)

for _ in range(2200):
    x,y=u(0,768),u(0,640)
    if ocupado(x,y):continue
    t=trilha(x,y)
    if t<.73 and rng.random()<.85:continue
    if mancha(x,y)<55:continue
    for _ in range(rng.randint(3,7)):
        a,b=x+u(-9,9),y+u(-6,6)
        if not ocupado(a,b):grass(a,b,u(.57,1.34)*min(1.15,.32+t*.75),.85+.32*luz(a,b),.105)

for _ in range(140):
    x,y=u(0,768),u(0,640)
    if ocupado(x,y) or trilha(x,y)<1.05 or mancha(x,y)<65: continue
    c=pick([0xffec83,0xfffeee,0xffc94e,0xb9ccff,0xff9c90])
    for _ in range(rng.randint(3,10)):
        flowers(x+u(-10,10),y+u(-4,4),u(.72,1.46),c,.1)

# Frestas de praias de relva entre as árvores e marcas de vegetação rente.
for x,y in [(19,364),(51,363),(184,296),(544,273),(566,342),(655,209),
            (456,66),(489,70),(226,92),(693,421),(373,31),(717,89)]:
    shadow(x,y,.15,11,6,.27)
    for i in range(16):
        a=tau*i/16+u(-.1,.1)
        w=u(6,13)
        p=(x,y,.14)
        m=(x+cos(a)*w*.48,y+sin(a)*w*.28,w*.53)
        q=(x+cos(a)*w,y+sin(a)*w*.58,w*.22)
        for k in [-1,1]:
            b=(m[0]+k*sin(a)*1.52,m[1]-k*cos(a)*1.05,m[2]-1.8)
            tri(p,m,b,0x469146 if k==1 else 0x77b744)
            tri(q,m,b,0x7bbd51 if k==1 else 0xadc750)
for x,y in [(553,332),(118,349),(631,45),(702,449),(309,145)]:
    for j in range(5):
        s=6.3/(1+j*.65)
        a,b=x+u(-6,6),y+u(-4,4)
        shadow(a,b,.12,s*1.2,s*.64,.31)
        ball(a,b,.6,s,s*.64,s*.62,pick([0x8a745b,0xae9579,0xb5a482]),6,3)

for x,y,s in [
    (-23,190,1.31),(28,182,1.01),(62,166,1.02),(116,186,1.06),(161,196,.99),
    (83,218,.87),(35,232,1.09),(-12,267,1.22),(32,294,.77),(-21,306,1.03),
    (431,29,1.08),(477,39,1.06),(513,15,1.15),(699,19,1.06),(758,49,1.14),
    (694,335,1.02),(742,344,1.19),(775,298,.92),(771,396,1.03),
    (13,693,.89),(60,729,1.21),(111,717,.83),(300,749,1.15),(366,752,1.24),
    (455,745,.99),(543,761,1.28),(589,729,1.09)
]:
    tree(x,y,s,u(.76,1.07))
for x,y,s in [
    (2,112,1.1),(37,97,.86),(80,66,.93),(112,62,.81),(136,36,1),(163,24,.95),
    (395,14,.8),(423,37,1),(459,46,.93),(491,31,.86),(523,23,.95),
    (690,43,.71),(719,58,.94),(765,74,1.15),(636,298,.88),(628,322,.97),
    (656,338,1.29),(679,349,1.35),(710,362,.97),(742,377,1.41),(764,398,1.1),
    (13,299,.94),(62,270,.79),(164,219,.92),(132,221,.93),(30,629,1.35),
    (83,642,1.23),(134,642,.83),(317,636,.91),(381,642,.99),(502,646,1.14),(565,642,1.14)
]:
    bush(x,y,s,u(.81,1.09))
    for _ in range(14):
        grass(x+u(-16,16),y+u(-.6,10),u(1.21,2.12),u(.86,1.1),.16)

# Flores grandes na borda do bosque e junto à água.
for x,y,c in [(48,102,0xffecda),(66,81,0xff9c56),(118,76,0xffeff4),(138,51,0xff9f55),
              (166,57,0xff6898),(185,20,0xffedf1),(425,20,0xff77aa),(435,61,0xf77fa6),
              (463,49,0xff6ca7),(639,23,0xff769e),(671,46,0xff7dad)]:
    for j in range(9):
        t=tau*j/9
        folha(x+5*cos(t),y+4*sin(t),u(2,5),6,t,pick([0x3e9354,0x458747,0x7ea841]))
    for s in [-1,1]:
        flowers(x+3*s,y+u(-1,1),u(2.7,4.6),c,4)

# A árvore queimada ainda presa na base circular de metal. A silhueta
# principal está marcada em coordenadas de tela. A profundidade de cada
# nó define a sua altura real e a sombra do ramo sobre o solo.
for _ in range(445):
    a,r=u(0,tau),u(8,65)
    x,y=358+r*cos(a),434+.74*r*sin(a)
    if mancha(x,y)<20:continue
    folha(x,y,u(.18,.74),u(.64,3.54),a+u(-2,2),
          pick([0xb76631,0xeeae53,0xce793e,0xffdc70,0xf1a345,0x975038,0x713834]))
for i in range(83):
    a,r=u(0,tau),u(48,64)
    x,y=359+r*cos(a),433+.73*r*sin(a)
    for j in range(3):
        tri((x+j*.7,y,.1),(x+j*.7+1.3,y+.4,.1),(x+u(-4,5),y+1,u(2.5,6.8)),
            pick([0xb37735,0xd59a40,0xd8b347,0x8b9e38]))

shadow(360,437,.3,47,23,.42)
shadow(360,441,.3,23,14,.43)
cylinder(360,438,.28,14.7,7.3,0x374343,20,16.9)
ring(360,438,6.8,16.3,1.38,0x273d39,24)
ring(360,438,8.3,16.2,.74,0x868462,24)
cylinder(360,438,7.6,15.5,1.1,0x615c45,20)
ring(360,438,8.8,12.8,.83,0x373d30)
for i in range(8):
    a=tau*i/8+.15
    cylinder(360+14.5*cos(a),438+8.67*sin(a),8.7,.97,.8,0xb5a674,6)
    r=u(10,15)
    beam((360,438,18),(360+r*cos(a),438+r*.6*sin(a),9.35),3.2,
         pick([0x634034,0x623e37,0x55312a]),6,.86)

def no(x,y,p):
    return x,438+p,(438+p-y)/.8

def galho(*nos):
    for i,((x,y,p,r),(a,b,q,w)) in enumerate(zip(nos,nos[1:])):
        v,z=no(x,y,p),no(a,b,q)
        madeira=tint(0x5c3630,u(.87,1.26))
        beam(v,z,r,madeira,9 if r>2 else 6,w)
        if i>0 and r>.6:
            ball(*v,r,.58*r,r,madeira,6,3)
        if r>2.3:
            for j in [-1,1]:
                p1=(v[0]+j*r*.68,v[1]+r*.4,v[2])
                p2=(z[0]+j*w*.62,z[1]+w*.42,z[2])
                beam(p1,p2,r*.13,0xa26739 if j==-1 else 0x422635,4,.6*w*.11)

galho((360,431,0,6.4),(358,420,1,4.3),(362,406,1,4.1),(356,390,0,3.5),
      (350,374,-3,3.1),(352,359,-7,2.4),(348,343,-7,1.8),(352,328,-8,1.25),(349,311,-6,.27))
galho((361,405,1,3.3),(347,400,4,2.8),(333,397,5,2.2),(323,386,9,1.8),
      (315,382,8,1.2),(303,381,12,.37))
galho((353,382,-1,2.6),(342,370,3,2.3),(337,358,4,1.8),(326,349,7,1.5),(313,347,12,1.1),(301,349,12,.24))
galho((361,405,1,3.7),(373,397,3,3.1),(380,387,5,2.6),(384,374,7,2.1),
      (383,357,10,1.7),(370,345,13,1.1),(369,334,10,.3))
galho((380,389,5,2.1),(397,389,7,1.9),(406,382,7,1.4),(417,379,5,1),(427,368,1,.27))
galho((383,374,7,1.9),(392,356,7,1.55),(402,348,3,1.29),(398,332,2,.3))
galho((352,359,-7,1.9),(363,346,-13,1.7),(363,335,-18,1.15),(371,319,-19,.27))
galho((333,397,5,1.24),(317,401,9,.9),(304,395,12,.24))
galho((373,397,3,1.55),(390,405,3,1.15),(397,414,5,.23))
galho((343,370,3,1.38),(331,365,1,1.14),(322,356,-3,.24))
for x,y,p,dx,dy in [
    (323,386,9,-2,-18),(315,382,8,-5,13),(333,397,5,-3,-18),(326,349,7,-2,-19),
    (337,358,4,-1,-20),(313,347,12,-7,-13),(348,343,-7,-10,-18),
    (352,328,-8,9,-14),(349,318,-6,-9,-7),(363,335,-18,-4,-16),
    (363,346,-13,15,-6),(370,345,13,10,-13),(383,357,10,13,-19),
    (402,348,3,12,-8),(392,356,7,16,-1),(406,382,7,0,-14),(417,379,5,12,9),
    (397,389,7,8,13),(390,405,3,8,-10),(347,400,4,-1,-21),(333,397,5,6,12),
    (380,387,5,15,-15),(383,357,10,6,-21),(352,359,-7,-13,-9),
    (373,397,3,2,14),(356,390,0,10,-11),(317,401,9,-4,9)
]:
    m,n,d=x+dx*.6+u(-2,2),y+dy*.57+u(-2,1),p+u(-4,5)
    galho((x,y,p,1.08),(m,n,d,.77),(x+dx,y+dy,d+1,.23))
    for k in [-1,1]:
        hx,hy=.24*(dx-k*dy),.25*(dy+k*dx)
        t=(m+hx,n+hy,d+u(-4,3),.44)
        galho((m,n,d,.58),t,(t[0]+.86*hx+u(-1,1),t[1]+.84*hy+u(-1,1),d+4,.14))
        if rng.random()<.63:
            galho(t,(t[0]+.62*hx-.68*hy,t[1]+.62*hy+.68*hx,d+u(-2,3),.16))

# Duas pequenas escotilhas de inspeção. Mesmo diâmetro e encaixes da tampa
# da entrada da floresta, com a orientação de cada elemento no MAYO03.
def tampa(x,y,t):
    shadow(x,y+2,.23,24,16,.38)
    cylinder(x,y,.22,21.4,3.1,0x3d5444,32)
    cylinder(x,y,3.32,20.5,1.07,0x85a468,32)
    ring(x,y,4.33,19.5,1.35,0x557442,32)
    ring(x,y,4.35,17.5,.55,0xb4ae76,32)
    cylinder(x,y,4.39,15.4,.46,0xb5b184,28)
    ring(x,y,4.81,15.1,.58,0x686c4a,32)
    box(x,y,5.07,19.6,9.4,.4,0x494c41,t)
    box(x,y,5.38,16.7,8.4,.25,0xad986c,t)
    box(x,y,5.6,13.9,5.9,.27,0xd1be89,t)
    box(x,y,5.85,7.2,1.23,.23,0x89754e,t)
    for k in (-1,1):
        box(x+k*9.8*cos(t),y+k*5.88*sin(t),5.62,2.5,8.1,.7,0x302f36,t)
        cylinder(x+k*16.4*cos(t),y+k*9.84*sin(t),4.71,1.19,.96,0xe0ce91,7)
        for j in (-1,1):
            a=.89*j+t
            cylinder(x+k*16*cos(a),y+k*9.6*sin(a),4.77,.87,.9,0x82794f,6)
tampa(208,269,-.35)
tampa(710,114,.47)

# Depósito junto à cerca, à esquerda. Uma árvore arrancou o aro da base
# com as raízes e tombou para o lado do gramado; sua copa fecha o caminho.
def ramo(seq):
    for (x,y,z,l),(a,b,c,t) in zip(seq,seq[1:]):
        m=tint(0x92604a,u(.85,1.18))
        beam((x,y,z),(a,b,c),l,m,8,t)
        ball(x,y,z,l,l*.6,l,m,7,3)

for a,b,w,c in [
    ((195,239,8),(211,231,14),11,0x6c5237),
    ((208,233,13),(216,229,17),15,0x1a493b),
    ((212,231,15),(215,229.5,16.5),15.3,0x5d914e),
    ((216,229,17),(219,227.5,18),15.6,0x718f50),
    ((219,227.5,18),(219.5,227,18.2),13.6,0x524435),
]:
    beam(a,b,w,c,16)
shadow(207,230,.1,25,16,.46)
for i in range(9):
    a=i*tau/9
    y,z=234+5*sin(a),10+7*cos(a)
    ramo([(209,y,z+4,2.8),(199,y+5,z,2.2),(188+u(0,3),y+5,z+u(-2,2),.6)])
ramo([(213,231,15,7),(235,219,13,6),(249,199,11,4.6),(253,173,14,2.5),(247,144,10,.8)])
ramo([(224,226,16,5),(258,228,11,4.8),(288,237,15,2.7),(315,246,17,.88)])
ramo([(246,202,11,4.1),(273,201,14,2.9),(302,200,16,1.1)])
ramo([(252,175,14,3),(264,178,13,2.4),(288,177,19,1.4)])
ramo([(285,237,16,2.2),(290,251,14,1.8),(289,276,15,.55)])
for x,y,r in [(252,148,20),(256,158,16),(272,171,18),(291,186,20),(272,201,16),
              (294,206,21),(310,220,18),(283,225,20),(319,240,19),(291,257,21),
              (305,262,14),(291,274,13),(298,241,19)]:
    shadow(x+4,y,.04,1.34*r,.85*r,.42)
    for k in range(4):
        w=r*(.87-.11*k)
        _tuft(x+u(-9,9),y+u(-5,6),w+4*k,w,w*.63,w*.98,
              pick([0x3f8f45,0x519942,0x83b948,0x70aa37]),1.12,True)
for x,y in [(266,191),(234,144),(314,186),(308,263),(279,240),(285,271)]:
    for _ in range(14):
        folha(x+u(-13,13),y+u(-8,8),.24,u(1,3.1),u(-pi,pi),pick([0x8cb52e,0x5c8d38,0xc5d94e]))

# Linhas de arame tensionadas sobre mourões, com travas de metal nas pontas.
estacas=[(-14,353),(30,339),(79,335),(126,319),(158,288),(159,253),(181,213),(190,171)]
for j,(x,y) in enumerate(estacas):
    shadow(x,y,.12,6,4,.35)
    box(x,y,10.4,4.6,3,21.2,0x65412e,.16)
    box(x,y,18.3,5.5,3.4,2.1,0x342e34,.16)
    box(x,y,21.1,5.5,3.4,1.13,0xb38957,.16)
    for z in [3.1,15.4]:
        cylinder(x,y,z-.72,3,1.9,0x9b7242,8)
    if not j:continue
    a,b=estacas[j-1]
    for z in [3.1,15.4]:
        for k in [0,1]:
            ponto=((a+x)/2,(b+y)/2,z-1.2+k*.8)
            beam((a,b,z+k*.8),ponto,1.04,0x473334 if k==0 else 0x81533e,5)
            beam(ponto,(x,y,z+k*.8),1.04,0x473334 if k==0 else 0x81533e,5)
    for _ in range(29):
        t=rng.random()
        grass(a+(x-a)*t+u(0,7),b+(y-b)*t+u(-4,9),u(.74,2.23),.84,.15)

def enrolar(a,b,larg,cores):
    v=[t-s for s,t in zip(a,b)]
    def pt(f):
        return tuple(s+f*d for s,d in zip(a,v))
    beam(a,b,larg,cores[0],18)
    for i,c in enumerate(cores):
        beam(pt(i/len(cores)),pt((i+1)/len(cores)),larg+.06,c,18)
    for i in [0,.97]:
        beam(pt(i),pt(i+.03),larg+.62,0x5c3b3e,18)
    beam(b,pt(1.025),larg*.75,tint(cores[-1],.79),18)
    beam(b,pt(1.03),larg*.39,0x473349,14)

# Rolos de mangueira rosa, roxa e dourada, nas posições do original.
enrolar((113,246,9),(143,257,9),11,[0xaa3752,0xf08c8b,0xc94174,0xfc9e72]*3)
shadow(126,250,.13,24,11,.4)
for z in (2.8,7,11.3,15.6):
    ring(47,318,z,18.7,2.44,0x5034a8 if z<11 else 0x704fc4,24)
for t in (.32,2.35,4.54):
    x,y=47+18.7*cos(t),318+11.2*sin(t)
    box(x,y,9.8,6.8,3,18.6,0x453651,t)
    box(x,y,19.3,6.8,3,1.2,0xa06c42,t)
shadow(47,318,.12,24,14,.38)
box(105,292,3.7,75,33,7.4,0x684935,-.45)
for j in range(5):
    a=-.45
    x,y=105-(j-2)*6.4*sin(a)/.6,292+(j-2)*6.4*cos(a)
    box(x,y,8,73,5.9,2.4,pick([0x996341,0xbd8c5a,0xb28149]),a)
for k in [-1,1]:
    box(105+18*k,292-5.22*k,9.77,3.6,33,2,0x674d3b,-.45)
enrolar((66,285,16),(117,274,16),8.7,[0xd99a21,0xf6b928,0xffce46,0xe99721]*3)
beam((117,274,16),(132,270,16),8.66,0xf7ad30,15,.75)
beam((95,278.6,16),(98,278,16),9.4,0x7b513b,13)
for k in [-1,1]:
    for j in [-1,1]:
        cylinder(105+18*k+9.7*j,292-5.22*k+12.1*j,10.71,1.13,.85,0xe1b679,7)
shadow(101,292,.1,47,23,.32)

# Água ao fundo do barranco.
for _ in range(94):
    x,y=u(-4,155),u(0,82)
    if x+1.91*y>141: continue
    w=u(1,8)
    tri((x-w,y,.25),(x+w,y,.25),(x+.3*w,y+u(.35,1.2),.25),pick([0x6edcce,0x8df1dd,0x318cb8]))

save('clareira',768,640)
