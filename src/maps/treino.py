"""Academia verde, TRAI00. As estações usam as coordenadas do fundo do disco."""
from math import hypot, atan2
from random import Random
from scene import *
from arvores import tree, bush
from gramado import grass, flowers

rng = Random(319743)
u, pick = rng.uniform, rng.choice
ink, night, navy = 0x1d2333, 0x17283c, 0x243e52
iron, blue, green = 0x3b626e, 0x3c8894, 0x207e77
aqua, silver = 0x71ded2, 0xa8c8cf
wood, grain, honey = 0x84412c, 0xb36638, 0xe5a356
orange, rust, red, rose = 0xf07a2b, 0x974129, 0xe5393e, 0xfb4372
amber, gold, pearl = 0xffb02b, 0xffdc4d, 0xfff4ce
daisies = [0xfff8e1,0xffcf39,0xff9c59,0xffeda3,0xff8685,0xdedbff]


def mix(a,b,t):
    t = min(1,max(0,t))
    return sum(round(((a>>i)&255)*(1-t)+((b>>i)&255)*t)<<i for i in (0,8,16))


def trilha(x,y):
    # Pista reta para a corrida, duas travessas de terra batida e a saída.
    pista=288+6*sin((x-35)*.009)-.00057*max(x-293,0)**2
    centro=abs(y-pista)/(42+3*cos(x*.011))
    baixo=hypot((x-151)/95, (y-578+.22*(x-150))/55)
    direita=hypot((x-562)/128,(y-413+.34*(x-562))/62)
    saida=hypot((x-449)/86,(y-774+.055*x-25)/51)
    return (min(centro,baixo,direita,saida) + .065*cos(.045*x+.141*y)
            + .038*sin(.215*x-.106*y)+.054*cos(.094*x+.055*y))


def luz(x,y):
    tom=.56+.15*sin(x*.061+y*.024)+.16*cos(y*.048-x*.023)
    tom+=.095*sin(y*.087+x*.061+1.12*cos(x*.022))+.07*cos(y*.069-x*.107)
    sombra=max(0,1-hypot(x-69,y-30)/196,1-hypot(x-25,y-740)/180,
               1-hypot(x-622,y-757)/156,1-hypot(x-635,y-467)/105)
    return max(0,min(1,tom-.74*sombra))


def solo(x,y):
    d=trilha(x,y)
    k=luz(x,y)
    base=mix(0x367d57,0x78b74e,1.95*k)
    base=mix(base,0xb0ce51,(k-.48)*1.86)
    base=mix(base,0xbbc158,(1.38-d)*2.0)
    areia=mix(0xc48851,0xf6ce8b,k+.18-.22*d)
    return tint(mix(base,areia,(1.04-d)*3.55),u(.973,1.028))


def pedra(x,y,z,r,cor,alto=.8):
    n=rng.randint(5,8)
    ang=u(0,pi)
    meio,base,topo=[],[],[]
    for i in range(n):
        a=ang+(i+u(-.11,.11))*tau/n
        raio=r*u(.87,1.12)
        dx,dy=raio*cos(a),raio*.61*sin(a)
        base.append((x+dx,y+dy,z-r*.14))
        meio.append((x+.96*dx,y+dy,z+alto*r*u(.24,.58)))
        topo.append((x+.57*dx-r*.08,y+.55*dy,z+alto*r*u(.78,1.09)))
    for i in range(n):
        quad(base[i-1],base[i],meio[i],meio[i-1],tint(cor,u(.65,.91)))
        quad(meio[i-1],meio[i],topo[i],topo[i-1],tint(cor,u(.89,1.14)))
        tri(topo[i-1],topo[i],(x-.07*r,y,z+r*alto*1.05),tint(cor,1.12))
    if r>4:
        shadow(x,y,.06,r*1.3,r*.8,.32)
    return topo


# Piso irregular, contínuo entre as cores da grama e o leito da pista.
linhas=[[(i*9+u(-2,2),j*5.5+u(-1.5,1.5),0) for i in range(-2,76)] for j in range(-2,144)]
for p,q in zip(linhas,linhas[1:]):
    for i in range(1,len(p)):
        a,b,c,d=p[i-1],p[i],q[i],q[i-1]
        if rng.random()<.5:
            a,b,c,d=b,c,d,a
        for t in [(a,b,c),(a,c,d)]:
            x,y,z=(sum(col)/3 for col in zip(*t))
            tri(*t,solo(x,y))

for _ in range(4700):
    x,y=u(-2,642),u(-2,770)
    d=trilha(x,y)
    if d<=1.14:
        if rng.random()<.064:
            pedra(x,y,.04,u(1.3,4),pick([0xbe935e,0xf7dc9e,0xdba66c]),.33)
        else:
            tamanho=u(.75,4.85)
            cor=pick([0xdeb477,0xffdf9d,0xd09e68,0xf2cc86,0xeab273])
            tri((x,y,.04),(x+tamanho,y+.32,.04),(x-tamanho*.57,y+tamanho*.46,.04),cor)
    elif rng.random()<.30:
        r=u(2,10)
        cor=tint(solo(x,y),u(.85,1.14))
        tri((x-r,y,.02),(x+r,y+.2*r,.02),(x,y-.46*r,.02),cor)

for _ in range(2100):
    x,y=u(0,640),u(0,768)
    if trilha(x,y)<1.05 or (200<x<604 and y<138):
        continue
    s=u(.52,1.24)
    for i in range(rng.randint(3,7)):
        grass(x+u(-9,8),y+u(-4,4),s*u(.7,1.5),.78+.41*luz(x,y),.12)


def floreira(x,y,n,escala=1):
    c=pick(daisies)
    for i in range(n):
        dx,dy=x+u(-12,12)*escala,y+u(-5,5)*escala
        grass(dx,dy,u(1,2)*escala,u(.85,1.1),.13)
        if i%2==1:
            flowers(dx,dy,u(.87,1.53)*escala,c if i%5 else pearl,.16)


for _ in range(114):
    x,y=u(1,639),u(0,762)
    if trilha(x,y)>1.28 and (x<165 or x>492 or y>625 or y<195):
        floreira(x,y,rng.randint(5,13),u(.66,1.1))

# A pedreira tem um miolo de rocha cinzenta com veios de quartzo e uma
# saia irregular de pedras soltas. A borda inferior é a área de treinamento.
for x,y in [(225,55),(267,94),(297,63),(325,109),(363,108),(402,115),
            (447,114),(488,99),(521,79),(551,65),(567,24)]:
    for j in range(3):
        r=u(17,31)
        pedra(x+u(-15,15),y+u(-8,8),0,r,pick([0x99775a,0xbe9864,0xb29476,0xaa805d]),u(.73,1.3))

for i in range(72):
    a=u(-.1,pi+.1)
    x=405+181*cos(a)+u(-11,11)
    y=39+104*sin(a)+u(-8,10)
    r=u(5,17)
    pedra(x,y,0,r,pick([0xb59371,0xb0937f,0x957457,0x9f8568]),u(.56,1.03))
    if i%3==0:
        for _ in range(8):
            grass(x+u(-15,15),y+u(3,11),u(.8,1.75),u(.82,1.09))

for j in range(4):
    for i in range(7):
        x=248+i*50+u(-10,10)
        y=82-28*j-0.0017*(x-403)**2+u(-12,12)
        r=u(30,45)
        cor=pick([0x988470,0xaa9182,0xb19476,0x846956,0x957e63])
        if 310<x<490 and j<2:
            cor=pick([0x887973,0x77676a,0xa49381])
        h=u(1.12,1.54)
        topo=pedra(x,y,0,r,cor,h)
        if rng.random()<.48:
            pedra(x-2,y,r*h*.89,r*.66,pick([0x749041,0x64843b,0x86a341]),.36)
        if i%2==0 and j==0:
            for k in [1,2]:
                a,b=topo[k],topo[k+1]
                beam(a,b,.66,0xf3d49b,4)

# Copas nas esquinas e corredores abertos junto à cerca.
for x,y,s in [(5,85,1.14),(89,47,1.12),(177,45,.99),(604,29,1.26),
              (-51,182,1.04),(669,101,1.15),(660,507,1.27),(645,532,.89),
              (612,815,1.27),(546,824,1.08),(663,760,1.24),(-7,733,1.20),
              (52,794,1.21),(147,833,1.39),(-8,811,1.28)]:
    tree(x,y,s,u(.82,1.05))
for x,y in [(12,174),(14,153),(59,98),(134,66),(182,55),(191,76),(222,70),
            (245,103),(299,121),(382,142),(461,124),(551,110),(611,51),
            (639,64),(632,465),(632,501),(621,521),(12,555),(29,629),
            (46,671),(107,702),(139,752),(198,764),(535,754),(569,702),
            (614,695),(637,659),(613,743)]:
    bush(x,y,u(.65,1.34),u(.81,1.07))
    floreira(x+8,y+8,14)

# Molduras esmaltadas com filetes, parafusos e pequenas lascas de ferrugem.
class Face:
    def __init__(self,x,y,ang):
        self.x,self.y,self.ang=x,y,ang
        self.c,self.s=cos(ang),sin(ang)

    def p(self,a,b,z):
        return self.x+a*self.c-b*self.s,self.y+.60*(b*self.c+a*self.s),z

    def bloco(self,a,b,z,w,d,h,cor):
        box(*self.p(a,b,z),w,.6*d,h,cor,self.ang)

    def linha(self,pontos,b,largura,cor):
        for (a,z),(c,h) in zip(pontos,pontos[1:]):
            beam(self.p(a,b,z),self.p(c,b,h),largura,cor,6)

    def pol(self,pontos,b,cor):
        pts=[self.p(a,b,z) for a,z in pontos]
        for j in range(1,len(pts)-1):
            tri(pts[0],pts[j],pts[j+1],cor)

    def disco(self,x,b,z,r,cor,h=1,n=28):
        p=self.p(x,b,z)
        anel=[self.p(x+r*cos(tau*i/n),b,z+h*r*sin(tau*i/n)) for i in range(n)]
        for j in range(n):
            tri(p,anel[j-1],anel[j],cor)

    def estrela(self,x,b,z,n,r,q,cor,ang=0):
        for i in range(n):
            a=tau*i/n+ang
            arco=[self.p(x+rad*cos(a+d),b,z+rad*sin(a+d))
                  for rad,d in [(q,-pi/n),(r,0),(q,pi/n)]]
            quad(self.p(x,b,z),*arco,cor)

    def lascas(self,x,b,z,w,h,quantidade):
        for _ in range(quantidade):
            a=x+u(-w,w)*.47
            c=z+u(-h,h)*.37
            r=u(.5,1.72)
            self.pol([(a-r,c),(a,c-r*.46),(a+r*.7,c),(a+.4*r,c+.62*r)],b,pick([rust,grain,iron]))

    def pilar(self,x,altura,larg=6):
        self.bloco(x,0,altura*.5,larg,larg,altura,iron)
        self.bloco(x,0,3,larg+4,larg+5,6,navy)
        self.bloco(x,0,7,larg+2,larg+2,2,orange)
        self.bloco(x,0,altura+1,larg+2,larg+2,3,blue)
        self.bloco(x,0,altura+3,larg-1,larg-1,1,silver)
        self.lascas(x,larg*.5+.05,altura*.52,larg,altura*.74,9)
        shadow(*self.p(x,0,.1),larg*1.45,larg*.85,.56)

    def chapa(self,w,h,z,cor=navy):
        self.bloco(0,0,z,w,6,h,navy)
        self.bloco(0,3,z,w-3,2,h-4,iron)
        self.bloco(0,4,z,w-7,1.6,h-7,cor)
        for i in [-1,1]:
            a=i*(w*.5-2)
            self.bloco(a,4,z,3,2.1,h-5,green)
            self.bloco(a-i*2,5,z,.72,.6,h-9,honey)
            c=z+i*(h*.5-2)
            self.bloco(0,1,c,w+3,10,4.2,blue)
            self.bloco(0,6,c+.8,w+2,.48,.62,aqua)
            self.lascas(0,6.12,c,w,3,int(w*.09))
            for k in [-1,1]:
                self.bloco(a,5,z+k*(h*.5-5),6,3,8,iron)
                self.disco(a,6.61,z+k*(h*.5-5),1.09,gold,1,7)
                self.bloco(a-i*4,5.21,z+k*(h*.5-5),2.7,1.1,1.5,orange)


def placa(tipo,x,y,angulo,w):
    f=Face(x,y,angulo)
    for lado in [-1,1]:
        f.pilar(lado*w*.31,52,4)
        for _ in range(6):
            a,b,_=f.p(lado*u(w*.28,w*.52),u(-4,5),0)
            grass(a,b,u(1,2),u(.9,1.16))
    f.chapa(w,53,34,0x163a43)
    shadow(x,y,.1,w*.71,7,.24)
    for i in range(7):
        a,b,_=f.p(u(-w*.49,w*.49),u(4,10),0)
        pedra(a,b,.15,u(.95,2.2),pick([0x968250,0xede18a]),.5)
    if tipo=='coracao':
        def ponto(t,k,b):
            a=16*sin(t)**3
            v=13*cos(t)-5*cos(2*t)-2*cos(3*t)-cos(4*t)
            return f.p(k*a,b,37+k*v)
        for b,k,c in [(5.16,1.363,gold),(5.27,1.201,ink),(5.38,1.09,rose)]:
            for i in range(48):
                cor=0xcb244b if c==rose and 14<=i<=32 else c
                tri(f.p(0,b,36),ponto(i*tau/48,k,b),ponto((i+1)*tau/48,k,b),cor)
        f.disco(-9,5.48,44,3.4,0xffb8ab,.65,14)
        f.disco(-4.7,5.49,42.8,1.22,pearl)
        f.estrela(17,5.57,45,4,4.33,1.26,pearl,.14)
    if tipo=='sol':
        f.estrela(0,5.06,34,10,21.3,15.1,orange,.12)
        f.estrela(0,5.16,34.8,10,21,14.5,gold,.12)
        f.disco(0,5.28,34,13,ink)
        f.disco(0,5.36,34.4,11.4,0x3568cb)
        f.disco(-1,5.47,36.3,9.48,0x39b9f2,.94)
        f.disco(-4.1,5.55,40,3.36,0xb4fdff,.65)
        f.disco(2,5.56,40,1.29,pearl)
    if tipo=='velocidade':
        f.pol([(-19,23),(-19,45),(-6,34)],5.17,rose)
        f.pol([(-17,31),(-17,41),(-11,35)],5.26,0xff93a4)
        for i,cor in [(-3,gold),(10,pearl)]:
            for s in [-1,1]:
                f.pol([(i+1,34),(i+10,34),(i-6,34+16*s),(i-15,34+16*s)],5.24,cor)
    if tipo=='alvo':
        for i,(r,c) in enumerate([(20,0x257ad1),(17.5,aqua),(15.7,ink),(14.1,pearl),(7.3,ink),(4.8,0x426c98)]):
            f.disco(0,5.15+i*.09,34,r,c)
        f.disco(-2,5.74,37,2.2,pearl)
        f.estrela(15,5.85,45,4,4.4,1.55,gold)
    if tipo=='forca':
        f.disco(0,5.07,34,18.7,rose)
        f.disco(0,5.13,34,15.8,ink)
        for i in range(8):
            a=i*tau/8
            pts=[(r*cos(a+d),34+r*sin(a+d)) for r,d in [(3,-.3),(14,-.24),(14,.24),(6,.3)]]
            f.pol(pts,5.25,pearl)
        f.linha([(-18,22),(18,46)],5.49,2.42,rose)
        f.disco(0,5.65,34,3,amber)


placa('alvo',500,165,-.425,54)
placa('velocidade',319,239,-.06,54)
placa('sol',205,368,-.21,59)
placa('coracao',464,373,.25,59)
placa('forca',240,488,-.49,64)

# Letras de perfil chanfrado para as duas placas grandes, sem atlas de texto.
tracos={
    'A': ['00163640','1232'],
    'B': ['0006364544330343413000'],
    'C': ['4536160501103041'],
    'E': ['46060040','0333'],
    'G': ['45361605011030414323'],
    'L': ['060040'],
    'M': ['0006234640'],
    'N': ['00064046'],
    'R': ['00063645443303','2340'],
    'S': ['453616050413334241301001'],
    'T': ['0646','2620'],
    'Y': ['062346','2320'],
}
def texto(f,nome,x,z,escala,cor,prof=6.45):
    largura=5.75*len(nome)-1.75
    for j,letra in enumerate(nome):
        for seg in tracos[letra]:
            for sombra in [True,False]:
                col=ink if sombra else cor
                d=prof if sombra else prof+1.23
                raio=escala*(.84 if sombra else .55)
                pts=[]
                for ax,az in zip(seg[::2],seg[1::2]):
                    a=x+(5.75*j+int(ax)-largura/2)*escala
                    b=z+(int(az)-3)*escala*1.12-(1.48 if sombra else 0)
                    pts.append((a,b))
                    f.disco(a,d,b,raio,col,1,8)
                for (a,b),(c,h) in zip(pts,pts[1:]):
                    ang=atan2(h-b,c-a)
                    dx,dz=raio*sin(ang),-raio*cos(ang)
                    f.pol([(a+dx,b+dz),(c+dx,h+dz),(c-dx,h-dz),(a-dx,b-dz)],d,col)


def aula():
    # Base metálica do quadro de instruções, na diagonal do recuo oeste.
    f=Face(100,129,-.73)
    for s in [-1,1]:
        f.pilar(s*76,129,9)
        f.bloco(s*76,0,1.2,24,25,2.4,iron)
        f.bloco(s*76,0,3,18,21,2,blue)
        f.linha([(s*50,47),(s*76,8)],-1.5,3.6,navy)
        for a in [-1,1]:
            cylinder(*f.p(s*76+7*a,8,3),1.85,2,amber,6)
    f.chapa(191,114,74,0x164148)
    for s in [-1,1]:
        f.bloco(0,2,74+56*s,198,12,6,blue)
        f.bloco(0,8.11,74+57*s,194,.51,1.4,aqua)
        f.bloco(87*s,4,74,5,5,103,iron)
        f.lascas(0,8.11,74+56*s,183,5,22)
        for z in [27,121]:
            f.bloco(88*s,8,z,9,3,13,orange)
            f.disco(88*s,9.55,z,2.7,navy,1,6)
            f.disco(88*s,9.7,z,1.58,gold,1,6)
    f.estrela(-50,5.41,81,6,30,17,gold,.08)
    for i,(r,c) in enumerate([(21,ink),(18,0x29baa5),(15.4,pearl),(7.7,night),(5.7,iron)]):
        f.disco(-50,5.53+i*.1,81,r,c)
    f.disco(-52,6.1,85,2.95,pearl)
    f.estrela(-67,6.15,106,4,5,1.65,pearl)
    texto(f,'BATTLE',31,97,3.19,gold)
    texto(f,'CLASS',30,61,2.94,pearl)
    f.bloco(30,5.3,79,91,.35,1.28,green)
    for i in range(3):
        f.pol([(-75+14*i,35),(-65+14*i,35),(-56+14*i,45),(-66+14*i,45)],5.2,orange)
    for i in range(2):
        f.bloco(29,5.2,35+i*4,86,.38,1,blue)
    for p in [(48,155),(155,97),(86,133)]:
        floreira(*p,15)


def entrada():
    f=Face(263,633,-.29)
    for s in [-1,1]:
        f.pilar(s*42,112,9)
        f.bloco(42*s,0,20,11,12,8,orange)
        f.bloco(42*s,0,84,11,12,8,green)
        f.linha([(24*s,107),(40*s,83)],-4,3.5,iron)
        for z in [22,46,69,92]:
            f.disco(42*s,5.2,z,1.62,gold,1,6)
        floreira(*f.p(s*41,11,0)[:2],16)
    f.bloco(0,0,108,104,14,12,blue)
    f.bloco(0,0,115,108,16,3,iron)
    f.bloco(0,8.2,113,102,.44,1.3,aqua)
    f.lascas(0,7.1,108,98,9,23)
    for s in [-1,1]:
        f.bloco(42*s,8.35,109,13,2,7,orange)
        f.disco(42*s,9.55,109,2.33,night,1,6)
        f.disco(42*s,9.72,109,1.28,pearl)
        f.linha([(s*17,87),(s*17,105)],2,1.63,honey)
    # O letreiro fica suspenso e mantém livre o vão à direita.
    f.chapa(62,87,51,0x153d46)
    f.estrela(0,5.12,78,6,12.65,6.9,gold)
    f.disco(0,5.24,78,6.15,orange,1,12)
    f.disco(0,5.37,78,3.75,pearl)
    for s in [-1,1]:
        for i in range(2):
            f.bloco(16*s,5.4,76+i*4,11-i*3,.55,1.4,aqua)
    texto(f,'GREEN',0,56,1.78,aqua)
    texto(f,'GYM',0,34,2.83,gold)
    f.bloco(0,5.31,19,42,.53,1.55,rose)


def cerca(pontos):
    for i,(x,y) in enumerate(pontos):
        h=u(44,51)
        ang=atan2((y-pontos[i-1][1])/.6,x-pontos[i-1][0]) if i else 0
        f=Face(x,y,ang)
        f.pilar(0,h,7.4)
        f.bloco(0,0,h-5,8.5,8,4.5,orange)
        f.bloco(0,0,15.5,9.3,9.4,6.5,green)
        for k in range(11):
            grass(x+u(-10,10),y+u(-2,6),u(.9,2.2),u(.82,1.12))
        if not i:
            continue
        a,b=pontos[i-1]
        g=Face((x+a)*.5,(y+b)*.5,ang)
        w=hypot(x-a,(y-b)/.6)
        for j in range(2):
            z=14+j*23
            g.bloco(0,0,z,w+3,5.5,5.9,iron)
            g.bloco(0,3,z+.85,w,.77,2.63,blue)
            g.lascas(0,3.46,z,w,5,8)
            for s in [-1,1]:
                g.bloco(s*(w/2-4),3.5,z,6,1,7,green)
                g.disco(s*(w/2-4),4.21,z,1.31,honey,1,6)
        if i%2==0:
            g.linha([(-w*.43,15),(w*.43,36)],-.5,2.1,green)
        if w>26 and i%3==0:
            g.bloco(0,3,30,19,2,14,navy)
            for a in [-7,-2,3]:
                g.pol([(a-1,25),(a+2,25),(a+6,35),(a+3,35)],4.31,gold)


def bandeirolas(a,b):
    x,y,z=a
    X,Y,Z=b
    def p(t):
        return (x+t*(X-x),y+t*(Y-y),z+t*(Z-z)-sin(t*pi)*8)
    for i in range(9):
        t=(i+.5)/9
        cor=[red,gold,0x2fae9d,pearl][i%4]
        beam(p(i/9),p((i+1)/9),.75,wood,5)
        u,v,w=p(t)
        ponta=(u+3,v+2,w-13)
        tri(p(t-.044),p(t+.044),ponta,cor)
        tri(p(t-.044),p(t-.027),ponta,tint(cor,.72))


aula()
entrada()
cerca([(-12,621),(28,651),(70,661),(107,658),(146,644),(180,646),(220,635)])
cerca([(460,592),(487,579),(519,567),(551,560),(590,550),(626,547),(659,545)])
cerca([(-12,179),(24,172),(32,158)])
cerca([(164,94),(196,83),(204,46)])
cerca([(587,18),(607,44),(637,62)])
bandeirolas((466,586,51),(553,562,49))
bandeirolas((112,659,51),(213,636,54))

def plataforma():
    f=Face(7,425,.232)
    # Andaime do equipamento na margem oeste. A parte que se move
    # pertence aos objetos interativos da cena.
    for k in [-1,1]:
        x=51*k
        for j in [-1,1]:
            a,b,_=f.p(x,55*j,0)
            post=Face(a,b,f.ang)
            post.pilar(0,85,6)
            post.bloco(0,0,51,8,9,7,orange)
            post.bloco(0,0,44,7,8,2,silver)
            post.bloco(0,0,76,9,10,11,navy)
        f.bloco(x,0,78,7,116,10,iron)
        f.bloco(x,0,16,5,108,6,green)
        beam(f.p(x,-54,28),f.p(x,54,69),2.8,navy)
        beam(f.p(x,29,82),f.p(x,54,62),3.2,blue)
        beam(f.p(x,-30,82),f.p(x,-54,62),3.2,blue)
    for j in [-1,1]:
        f.bloco(0,55*j,77,106,7,11,iron)
        f.bloco(0,55*j,83,108,8,3,blue)
        f.bloco(0,55*j,42,98,8,5,navy)
    for i in range(6):
        y=-42+16*i
        f.bloco(1,y,64,85,15,9,tint(grain,u(.81,1.09)))
        for j in [-1,1]:
            f.bloco(j*37,y,69,4,13,1,wood)
            cylinder(*f.p(j*37,y,69),1.6,1.5,honey,6)
    f.bloco(7,0,73,44,90,10,navy)
    for i in [-1,0,1]:
        f.bloco(7,i*28,80,40,27,8,grain)
        f.bloco(7,i*28,84,38,25,3,0xe3b07c)
        f.bloco(7,i*28,86,31,23,1,0xf7d6a7)
        a,b,z=f.p(7,i*28,86.6)
        cylinder(a,b,z,10.8,.65,pick([red,orange,red]),20)
        cylinder(a,b,z+.7,6,.35,pearl,16)
        cylinder(a,b,z+1.1,2.63,.3,red)
        beam(f.p(6,i*28,88),f.p(-42,i*28,118),3,navy)
        beam(f.p(1,i*28,91),f.p(-5,i*28,95),4.8,honey)
    for y in [-34,-12,11,34]:
        f.bloco(45,y,83.6,12,5,3,blue)
        cylinder(*f.p(43,y,85.2),1.46,1.54,amber,7)
    f.bloco(19,59,76,42,4,12,night)
    for i in range(5):
        x=i*7
        f.pol([(x,72),(x+4,72),(x+9,80),(x+5,80)],61.08,gold)
    f.lascas(9,58.56,78,65,8,24)
    shadow(15,429,.03,53,31,.46)
    for x,y in [(51,460),(69,403),(30,479)]:
        floreira(x,y,15)
    for a in [33,22,11]:
        beam((a,456,3),(a+15,444,3),2.72,grain)
        beam((a,456,3),(a+2,454,3),3,wood)


plataforma()

# Rebentos que sobem pelas fissuras e pequenos agrupamentos de flores.
for x,y in [(216,112),(277,122),(333,145),(447,152),(558,114),
            (36,185),(16,225),(89,361),(76,519),(211,628),(303,634),
            (512,527),(595,481),(614,308),(479,711),(186,705),(554,680)]:
    floreira(x,y,20,1.12)
    for j in range(8):
        pedra(x+u(-18,18),y+u(-9,6),.08,u(1.9,4.5),pick([0xb89a66,0x92954b,0xcab17b]),.42)
for x,y in [(282,275),(388,301),(113,310),(474,269),(573,213)]:
    for j in range(5):
        a,b=x+u(-20,20),y+u(-6,6)
        r=u(2.2,6.9)
        tri((a-r,b,.09),(a+r,b+.2,.09),(a-.53*r,b+1.6,.09),pick([0xffdb93,0xc59c68]))

save('treino',640,768)
