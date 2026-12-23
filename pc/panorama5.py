"""Monte Panorama, encontro com Unimon. Gerar com python -B pc/panorama5.py.

MIHA05, área 233 do disco, base 896 × 512. Eixos no plano de navegação.
A geometria de relevo e a vegetação são criadas aqui, sem textura projetada.
"""
from math import sin, cos, pi, tau, hypot
from pathlib import Path
from random import Random
import struct
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
import scene
from scene import tri, quad, shadow, beam, ball, tint
from arvores import _tuft
from gramado import grass, flowers

W,H=896,512
rng=Random(2330501)
u,pick=rng.uniform,rng.choice


def mix(a,b,k):
    k=min(1,max(0,k))
    return sum(round((a>>i&255)*(1-k)+(b>>i&255)*k)<<i for i in (0,8,16))


def entre(a,b,t):
    return tuple(i+(j-i)*t for i,j in zip(a,b))


def interp(t,pontos):
    for (a,b),(c,d) in zip(pontos,pontos[1:]):
        if t<=c:return b+(d-b)*max(0,(t-a)/(c-a))
    return pontos[-1][1]


# Linha dos capins altos. As extremidades abertas conduzem a 19, 234 e 18.
oeste=[(-12,194),(81,169),(130,166),(194,145),(260,126),
       (309,196),(380,207),(421,237),(470,207),(540,184)]
sul=[(204,635),(409,558),(578,529),(665,487),(735,464),(749,397),
     (805,370),(857,348),(875,280),(922,237)]
norte=[(333,108),(368,143),(432,143),(475,181),(539,156),(609,158),
       (676,131),(714,101),(792,82),(826,80),(930,39)]
# Clareiras castanhas e pequenas ilhas de capim na terra exposta.
barro=[(331,226,81,24,-.16),(299,241,33,38,-.46),(354,246,19,21,.23),
       (285,222,32,17,-.56),(367,307,46,12,.13),(423,319,49,21,.34),
       (481,365,63,19,.26),(527,353,67,20,-.19),(576,346,58,22,.17),
       (461,386,31,11,-.42),(377,416,23,9,.54),(391,442,8,7,.32),(685,310,20,7,-.89)]


def borda(x,y):
    d=min(x-interp(y,oeste),interp(x,sul)-y)
    d=min(d,max(365-x,y-interp(x,norte)))
    return d


def luz(x,y):
    k=.60+.14*sin(.028*x-.041*y)+.13*cos(.037*y+.053*x+sin(.036*x))
    k+=.102*sin(.094*x-.113*y)+.061*cos(.161*x+.172*y)
    return k-.69*max(0,1-max(0,borda(x,y))/72)


def terra(x,y):
    s=-10
    for a,b,w,h,t in barro:
        if abs(x-a)>1.6*w:continue
        v=1.33-((x-a)/w)**2-((y-b-t*(x-a))/h)**2
        s=max(s,v)
    return s+.32*sin(.28*x+.086*y)+.3*sin(.18*y-.113*x)+.21*cos(.26*y+.23*x)


def gasto(x,y):
    # O capim adquire um tom de palha nas três aproximações.
    d=min(hypot((x-260)/83,(y-128)/139),hypot((x-358)/58,(y-481)/119),
          hypot((x-704)/127,(y-255)/54),hypot((x-816)/94,(y-177)/53))
    return max(0,1.04-d+.075*sin(x*.17+y*.19))


def piso(x,y):
    k=luz(x,y)
    v=mix(0x1b6748,mix(0x5dad44,0xbada55,k),.43+k*1.47)
    v=mix(v,mix(0xbe9658,0xe4ce74,k),.78*gasto(x,y))
    t=terra(x,y)
    v=mix(v,0xcbc458,.46+t*.69)
    return tint(mix(v,mix(0xca8952,0xffce8c,k),.33+1.8*t),u(.976,1.027))


def pedra(x,y,z,r,c,h=.78):
    n=rng.randint(5,8)
    fase=u(0,pi)
    base=[]; meio=[]; topo=[]
    for i in range(n):
        a=fase+tau*i/n
        dx=r*cos(a)*u(.83,1.11)
        dy=r*.62*sin(a)*u(.85,1.14)
        base.append((x+dx,y+dy,z-r*.09))
        meio.append((x+dx*.88,y+dy*.87,z+r*h*u(.27,.68)))
        topo.append((x+dx*.54-.12*r,y+dy*.51,z+r*h*u(.70,.89)))
    for i in range(n):
        quad(base[i-1],base[i],meio[i],meio[i-1],tint(c,u(.67,.93)))
        quad(meio[i-1],meio[i],topo[i],topo[i-1],tint(c,u(.91,1.17)))
        tri(topo[i-1],topo[i],(x-r*.16,y,z+h*r),tint(c,1.11))
    if r>2:shadow(x,y,z+.14,r*1.32,r*.67,.35)


# Triangulação fina dos limites de terra. Capim em feixes e pequenas lascas.
ant=[]
for y in range(-13,H+17,4):
    fila=[(x+u(-1.72,1.72),y+u(-1.15,1.15),0) for x in range(-16,W+18,6)]
    for a,b,c,d in zip(ant,ant[1:],fila[1:],fila):
        if rng.random()<.5:a,b,c,d=b,c,d,a
        for face in ((a,b,c),(a,c,d)):
            px,py,_=(sum(q)/3 for q in zip(*face))
            tri(*face,piso(px,py))
    ant=fila

for i in range(7890):
    x,y=u(0,W),u(0,H)
    d=borda(x,y)
    if d<-17:continue
    t=terra(x,y)
    r=u(.8,4.77)
    cor=tint(piso(x,y),pick([.82,.88,1.13,1.17]))
    quad((x-r,y,.05),(x-.21*r,y-.19*r,.05),(x+r,y+.14,.05),(x+.12*r,y+.23*r,.05),cor)
    if t>.14:
        if rng.random()<.16:
            pedra(x,y,.05,u(.85,2.38),pick([0xcd9664,0xc58650,0xfbd08f,0xba8051]),.49)
        continue
    s=u(.51,1.13)*max(.37,1.0-.41*gasto(x,y)-max(0,t+.23))
    k=.76+.39*luz(x,y)
    for j in range(rng.randint(1,4)):
        grass(x+u(-5,5),y+u(-3,3),s,k,.09)
for i in range(118):
    x,y=u(0,W),u(0,H)
    if borda(x,y)<-6 or terra(x,y)>-.18 or gasto(x,y)>.5:continue
    c=pick([0xffca31,0xfcf8cf,0xffa642,0xffec89,0xffe5ae])
    for j in range(rng.randint(2,7)):
        flowers(x+u(-13,13),y+u(-5,5),u(.62,1.21),c)

# Paredões em colunas assimétricas. Os ressaltos seguem o mesmo contorno da
# base, com estratos inclinados, fendas entre as placas e líquen nas abas.
def paredao(contorno,altura,dx,dy):
    pontos=[]
    for a,b in zip(contorno,contorno[1:]):
        n=max(1,round(hypot(b[0]-a[0],b[1]-a[1])/18))
        pontos.extend(entre(a,b,i/n) for i in range(n))
    pontos.append(contorno[-1])
    n=len(pontos)
    cores=[pick([0x765342,0x776054,0x65483c,0x82614c,0x805b44,0x795944]) for _ in pontos]
    larguras=[u(.84,1.13) for _ in pontos]
    eixos=[u(-8,8) for _ in pontos]
    curvas=[u(-4,3) for _ in pontos]
    ant=None
    # As saliências das camadas recebem uma borda fina de pedra clara.
    for m,(h,d,k) in enumerate([(-6,-1,.59),(9,3,.69),(25,1,.81),(29,-1,.87),
            (31,3,.97),(54,4,.86),(66,2,.88),(69,-2,.73),(73,3,1.08),
            (99,2,.85),(114,1,.91),(118,-1,.71),(120,3,1.05),(152,2,.92),(161,0,.86),
            (166,-3,.81),(170,0,1.09),(201,-4,.91),(220,-7,.87)]):
        linha=[]
        for i,(x,y) in enumerate(pontos):
            a=.77*sin(.84*i+.53)+.82*cos(.42*i+.14)
            v=dx*h/220+u(-1.5,1.5)+eixos[i]+2.23*sin(.048*h+.21*i)
            b=dy*h/220+curvas[i]+d+u(-1.13,1.13)+3*cos(.053*h+.77*i)
            z=altura*(h+6.74*a+2.76*cos(.026*h+.62*i)+u(-.9,.9))/220
            if m==0:z=-10
            if m==1:z=max(2,z)
            linha.append((x+v,y+b,z))
        if ant:
            for i in range(1,n):
                a,b,c,d0=ant[i-1],ant[i],linha[i],linha[i-1]
                col=tint(cores[i],larguras[i]*k*u(.92,1.11))
                if m in (4,8,12,16) and rng.random()<.36:
                    col=pick([0x6f8e35,0x779443,0x537537])
                tri(a,b,c,col)
                tri(c,d0,a,tint(col,u(.89,1.12)))
                # Fragmentos de minerais na lâmina de rocha, inclinados
                # paralelamente ao veio local, sem decalques de textura.
                alto=abs(c[2]-b[2])
                def p(t,q):
                    x,y,z=entre(entre(a,b,t),c,q)
                    return x,y+.424,z+.53
                if alto>8:
                    for _ in range(4):
                        t=u(.02,.61); q=u(.04,.68)
                        l=u(.12,.37); r=u(.036,.126)
                        tri(p(t,q),p(t+l,q+.057),p(t+.3*l,q+r),tint(col,pick([.72,.78,1.23,1.34])))
                    if rng.random()<.48:
                        tri(p(.04,.02),p(.095,.53),p(.079,.12),tint(col,.53))
                if m in (4,8,12,16) and rng.random()<.39:
                    for j in range(7):
                        xx,yy,zz=entre(c,d0,rng.random())
                        grass(xx,yy,u(.58,1.12),u(.74,1),zz)
                        t=u(2,9)
                        tri((xx,yy+.42,zz),(xx+u(1,3),yy+.34,zz),
                            (xx+u(-2,2),yy+1,zz-t),pick([0x5c9735,0x67872f,0x317046]))
        ant=linha
    for x,y in pontos:
        shadow(x,y,.18,u(20,32),u(13,23),.37)
        for i in range(3):
            pedra(x+u(-10,10),y+u(1,9),.12,u(2.2,8.4),pick([0x866449,0x80624d,0x886952,0x64523e]),u(.46,.98))


paredao([(-60,79),(22,67),(85,83),(129,65),(165,61),(178,12),(180,-26)],186,-12,-11)
paredao([(372,-66),(372,54),(381,117),(400,145),(424,138),(457,150),
         (482,174),(512,150),(535,121),(576,104),(625,108),(667,82),
         (713,89),(765,75),(787,45),(823,-43)],230,5,-17)
# A cornija ocidental termina antes da curva da descida ao sul.
paredao([(-42,578),(33,562),(117,539),(177,516),(193,478),(199,456),
         (211,424),(188,391),(158,342),(144,306),(132,277),(107,213),
         (59,194),(-37,168)],192,-94,-19)


def folha(x,y,z,a,w,h,l,c):
    s,t=sin(a),cos(a)
    def p(q,j,d):
        return x+t*l*q-s*j,y+.6*(s*l*q+t*j),z+h*q+sin(pi*q)*w*.75+d
    eixo=[(0,.04),(.29,.77),(.62,1),(.82,.64),(1,.012)]
    for (q,r),(v,b) in zip(eixo,eixo[1:]):
        for lado in (-1,1):
            quad(p(q,0,0),p(v,0,0),p(v,b*w*lado,-b*w*.32),p(q,r*w*lado,-r*w*.32),tint(c,1+.13*lado))
    tri(p(.11,0,.32),p(.52,w*.1,.29),p(.95,0,.27),tint(c,1.29))


# Folhagens na falésia. A copa da direita acompanha a diagonal da faixa
# intransponível da grade, sem entrar no caminho para a saída oriental.
def moita(x,y,z,s,k):
    if x<230:x-=max(0,7-abs((y-z*.8)-268)*.22)
    if 676<x<860:y+=max(0,38-abs(x-741)*.56)
    for i in range(5):
        a=i*2.40
        x0=x+cos(a)*10*s
        y0=y+sin(a)*6*s
        z0=z+(11+i*1.72)*s
        r=s*u(10,14)
        c=pick([0x167451,0x468e40,0x579337,0x519846,0x78a834])
        _tuft(x0,y0,z0,r,.62*r,.81*r,tint(c,k),s)
        for j in range(3):
            folha(x0,y0+2*s,z0+.28*r,j*2.4+a,s*u(3,5),s*u(6,15),s*u(8,15),tint(c,k*u(1.07,1.28)))


for _ in range(34):
    y=u(112,533)
    x=min(114,interp(y,oeste)-68)-u(21,134)
    moita(x,y,u(73,138),u(1.16,2.3),u(.79,1.09))
for x,y,z,s in [(61,227,136,1.52),(51,318,132,1.81),(91,369,155,1.48),
                (71,458,133,2),(26,505,137,1.9),(108,385,119,1.57)]:
    moita(x,y,z,s,.92)
for i in range(62):
    x=u(397,949)
    y=interp(x,sul)+u(39,147)
    moita(x,y,0,u(.99,2.09),u(.73,1.07))
for i in range(67):
    x=u(404,932)
    y=interp(x,sul)+u(23,49)
    moita(x,y,0,u(.59,1.21),u(.87,1.17))
for i in range(24):
    x=u(456,899)
    y=interp(x,sul)+u(26,59)
    c=pick([0x43963d,0x76a43b,0x62a537])
    for j in range(8):
        folha(x,y,0,j*2.4,u(3,7),u(17,36),u(11,24),tint(c,u(.78,1.22)))


# A franja inferior é uma mata contínua. Alguns galhos se projetam acima do
# limite da clareira; as folhas individuais quebram a silhueta das copas.
for x in range(639,956,31):
    for y in range(306,675,33):
        if y<interp(x,sul)+83:continue
        # A copa alta deve começar depois da curva da passagem oriental.
        y+=max(0,46-abs(x-745)*.65)
        moita(x+u(-9,9),y+u(-9,9),u(33,55),u(1.49,2.03),u(.67,.99))
for x,y in [(498,569),(531,572),(631,543),(681,512),(737,489),(771,421),
            (804,394),(847,388),(857,379),(868,351),(887,274),(901,248)]:
    moita(x,y,0,1.14,1.02)


def cipo(pts,r,c,final=.33):
    q=len(pts)-1
    for i,(a,b) in enumerate(zip(pts,pts[1:])):
        r0=r*(1-(1-final)*i/q)
        r1=r*(1-(1-final)*(i+1)/q)
        beam(a,b,r0,tint(c,.87+.21*i/q),6,r1)


# Cápsulas de cor sobre escoras violetas. As faixas de cor acompanham
# os gomos da superfície. Alguns frutos secos trazem a trama aberta.
def capsula(x,y,z,r,cor,trama=False):
    n=16
    ant=None
    fase=u(0,pi)
    def p(t,a,k=1):
        d=r*k*sin(t)*(1+.037*cos(6*a+fase))
        return x+cos(a)*d,y+.6*sin(a)*d,z-r*cos(t)*1.07*k
    for j in range(11):
        t=pi*j/10
        fila=[p(t,tau*i/n) for i in range(n)]
        if ant:
            for i in range(n):
                col=mix(tint(cor,.58),cor,min(1.,j*.18))
                if j>=7:col=mix(cor,0xffdfa0,.15*(j-6))
                quad(ant[i-1],ant[i],fila[i],fila[i-1],tint(col,1+.041*cos(i*2.3)))
        ant=fila
    if trama:
        for i in range(7):
            for s in (-1,1):
                pts=[p(j*pi/13,i*tau/7+s*j*.203,1.02) for j in range(1,13)]
                cipo(pts,.047*r,0xefa275,.92)
    else:
        # Reflexos perlados em grupo no quadrante superior esquerdo.
        for i in range(3):
            a=2.37-.26*i
            t=2.23+.14*i
            rr=r*(.159-.038*i)
            ball(*p(t,a,1.018),rr,.6*rr,rr,0xfff3c3,7,4)
    for i in range(5):
        a=tau*i/5
        folha(x,y,z-.96*r,a,1.48,.31*r,.7*r,pick([0x713383,0x8d4a9c,0xa94481]))


def orbita(x,y,z,r,cor,trama=False):
    shadow(x,y,.16,r*1.69,r*.86,.47)
    for i in range(8):
        a=tau*i/8+u(-.18,.18)
        dx,dy=cos(a)*r,sin(a)*r*.6
        pts=[(x,y,z-.45*r),(x+.78*dx,y+.78*dy,z-.61*r),
             (x+1.24*dx,y+1.24*dy,z*.51),(x+1.47*dx,y+1.47*dy,z*.19),
             (x+1.71*dx,y+1.71*dy,.18)]
        cipo(pts,.123*r,pick([0x8851ae,0xab65c7,0x9254b1,0x7853ae]),.14)
        if i%2==0:
            folha(*pts[2],a+.74,.16*r,.56*r,.87*r,0xb278d9)
    capsula(x,y,z,r,cor,trama)


def esporo(x,y,z,r,c):
    # Flor esférica de pétalas estreitas.
    beam((x,y,0),(x,y,z),1.06,0x692d73,6,.71)
    for i in range(23):
        a=i*2.4
        t=-.94+1.9*i/22
        h=t*r
        l=r*(1-t*t)**.5
        p=(x+cos(a)*l,y+.6*sin(a)*l,z+h)
        beam((x,y,z),p,.116*r,tint(c,u(.92,1.19)),5,.21)
        ball(*p,.113*r,.081*r,.113*r,tint(c,1.29),5,3)


def broto(x,y,r):
    pts=[]
    for i in range(8):
        t=i/8
        pts.append((x-7*r*sin(t*2),y,52*r*t))
    for i in range(18):
        a=1.8*pi*i/17
        k=1-i*.041
        pts.append((x+r*(.7-8*k*cos(a)),y-.3*i,46*r+8*r*k*sin(a)))
    cipo(pts,3.3*r,0x81c55a,.45)
    for j in range(5):
        folha(x,y,2*r,j*2.4,r*4.4,r*(8+3*j),r*u(8,21),pick([0x37945b,0x669836,0x92c347]))


for x,y,z,r,c in [(59,167,26,14,0xe2b443),(99,154,35,14,0xe56674),
                  (123,155,19,9,0xc44489),(138,129,28,9,0xdcb254),
                  (151,123,16,7,0xd4689e),(121,96,25,9,0xdaa34d),
                  (541,164,30,9,0xd3a248),(558,162,22,9,0xa8488c),
                  (570,160,28,9,0xf085a1),(597,141,43,17,0xe16778),
                  (593,173,20,10,0xc8af36),(615,150,23,11,0xc54887),
                  (635,155,19,8,0xb960b5),(656,140,37,14,0xe25871),
                  (677,141,23,9,0xe99755),(694,127,29,10,0xb1498d),
                  (802,84,19,9,0xe55d8d),(832,59,46,14,0xd8558b),
                  (881,60,40,16,0xc3b541),(896,252,30,10,0xe7b142)]:
    orbita(x,y,z,r,c)
orbita(546,135,31,12,0x6d3f53,True)
orbita(848,72,35,15,0x624157,True)
for x,y,z,r,c in [(97,98,66,13,0xff729a),(159,135,22,8,0xe76291),
                  (567,178,18,10,0xe4518d),(611,149,27,9,0xe8a547),
                  (847,76,19,10,0xffca4a)]:
    esporo(x,y,z,r,c)
for x,y,s in [(141,103,1.36),(652,147,.98),(712,98,.74),(875,63,1.07)]:
    broto(x,y,s)


# As moitas de gramíneas cobrem a base dos paredões e dos frutos. Ramos
# curtos ficam abaixo do corpo de Unimon durante o diálogo em (426,215).
for a,b,n in [((538,170),(703,128),39),((719,101),(861,71),24),
              ((96,84),(147,155),17),((367,50),(390,143),12),
              ((54,229),(188,426),40),((181,454),(158,529),18)]:
    for _ in range(n):
        x,y=entre(a,b,rng.random())
        x+=u(-17,16); y+=u(-11,14)
        for i in range(7):
            folha(x,y,0,i*2.4,u(1.1,2.54),u(4,18),u(4,14),pick([0x509a43,0x4a8735,0x99bd3a,0x75b139]))
        if rng.random()<.43:
            for i in range(4):
                flowers(x+u(-7,7),y+u(3,9),u(.86,1.65),pick([0xffc940,0xffeada,0xffa73e]))

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'panorama5.mesh').write_bytes(cab+f+s)
print(f'MIHA05 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

