"""MIHA00 · Contrafortes do Panorama. Gerar com python -B pc/panorama0.py.

As funções comuns em MIHA usam o mesmo arenito de veios finos e as espécies
botânicas de MIHA05. Este módulo não regenera a área de Unimon ao importar.
"""
from savana0 import *
from arvores import tree, _tuft

rng=Random(18003)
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

def folha(x,y,z,a,w,h,l,c):
    s,t=sin(a),cos(a)
    def p(q,j,d):
        return x+t*l*q-s*j,y+.6*(s*l*q+t*j),z+h*q+sin(pi*q)*w*.75+d
    eixo=[(0,.04),(.29,.77),(.62,1),(.82,.64),(1,.012)]
    for (q,r),(v,b) in zip(eixo,eixo[1:]):
        for lado in (-1,1):
            quad(p(q,0,0),p(v,0,0),p(v,b*w*lado,-b*w*.32),p(q,r*w*lado,-r*w*.32),tint(c,1+.13*lado))
    tri(p(.11,0,.32),p(.52,w*.1,.29),p(.95,0,.27),tint(c,1.29))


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


def trilhos(w,h,trilha,dentro=lambda x,y:True,estrada=False):
    # Terra granular, gradiente de capim-limão e agrupamentos de flores.
    # O plano contínuo é recortado apenas no limite suspenso das vistas do mar.
    def cor(x,y,d):
        k=.5+.15*sin(.026*x-.059*y)+.15*cos(.033*x+.043*y)+.09*sin(.128*x-.061*y)
        c=mix(0x318a4e,0xb7d84d,k)
        v=mix(0xbb7846,0xffdb89,k)
        return mix(mix(c,0xc9c555,1.56*d),v,max(0,min(1,d*1.65-.48)))
    fila=[]
    for y in range(-10,h+12,5):
        atual=[(x+u(-2.5,2.5),y+u(-1.54,1.54),u(-.24,-.02)) for x in range(-15,w+20,7)]
        for a,b,c,d in zip(fila,fila[1:],atual[1:],atual):
            x0,y0,z=entre(a,c,.5)
            if not dentro(x0,y0):continue
            k=trilha(x0,y0)
            v=cor(x0,y0,k)
            e=.019+.032*k
            tri(a,b,c,tint(v,u(1-e,1+e)))
            tri(c,d,a,tint(v,u(1-e,1+e)))
        fila=atual
    for i in range(w*h//30):
        x,y=u(0,w),u(0,h)
        if not dentro(x,y):continue
        d=trilha(x,y)
        if rng.random()<.57-.59*d:
            grass(x,y,u(.62,1.11),u(.79,1.11),.04)
        else:
            r=u(.36,3.83)
            c=tint(cor(x,y,d),u(.76,1.19))
            quad((x-r,y,.02),(x,y-r*.26,.03),(x+r,y,.03),(x+r*.6,y+r*.21,.05),c)
    for i in range(w*h//4270):
        x,y=u(0,w),u(0,h)
        if not dentro(x,y) or trilha(x,y)>.61:continue
        c=pick([0xffdf42,0xfff4d8,0xff9966,0xfbae35,0xe9f78f])
        for k in range(rng.randint(4,9)):
            flowers(x+u(-9,9),y+u(-7,7),u(.47,.99),c)
    for i in range(w*h//(837 if estrada else 2450)):
        x,y=u(0,w),u(0,h)
        if dentro(x,y):
            pedra(x,y,.03,u(.73,3.3),pick([0x916554,0x9f6546,0xb38657,0xd19454]),.55)


def franja(linha,densidade=1,alto=1):
    for a,b in zip(linha,linha[1:]):
        for i in range(int(hypot(a[0]-b[0],a[1]-b[1])*densidade/5)):
            x,y=entre(a,b,rng.random())
            x+=u(-9,9)
            y+=u(-9,9)
            for k in range(6):
                folha(x,y,.06,k*2.4,u(1.6,2.7)*alto,u(6,15)*alto,u(5,17)*alto,
                      pick([0x62a834,0x308458,0x969f25,0x83b441,0x4a993e]))
            if rng.random()<.46:
                for j in range(4):
                    flowers(x+u(-7,7),y+u(-2,4),u(.91,1.21),pick([0xffdc65,0xff9832,0xfff6de]))


def floresta(linha,z=0,escala=1):
    for a,b in zip(linha,linha[1:]):
        for j in range(max(1,int(hypot(a[0]-b[0],a[1]-b[1])/(23*escala)))):
            x,y=entre(a,b,rng.random())
            bush(x+u(-9,9),y+u(-8,8),u(.8,1.73)*escala,u(.74,1.07),z)
            for i in range(4):
                grass(x+u(-12,12),y+u(-13,14),1.3,u(.92,1.01),z)


def arbusto_orbital(x,y,n,r=1):
    # Aglomerado de raízes aéreas em torno de um fruto maduro.
    s=u(13,22)*r
    orbita(x,y,s*2.4,s,pick([0xef866a,0xd95b84,0xb26db6,0xbcb64e]),rng.random()<.12)
    for j in range(n):
        a=2.4*j
        l=u(17,34)*r
        px,py=x+cos(a)*l,y+sin(a)*l*.59
        s=u(6,13)*r
        orbita(px,py,s*u(1.99,2.73),s,pick([0xe694b3,0xdb625c,0x96509a,0xeca74e,0xd3c545,0xe772b0]))


def tomada(x,y,r,ang=0):
    # Placa dupla de cerâmica. Duas fendas e parafusos de retenção.
    def p(a,b,z):
        return x+(a*cos(ang)-b*sin(ang))*r,y+.6*r*(a*sin(ang)+b*cos(ang)),z
    for f,c in enumerate([0x886544,0xa89769,0xe7dda5]):
        placa(p,-13+f,-21+f,26-f*2,42-f*2,c,.31+.25*f)
    for b in (-9,9):
        placa(p,-10,b-7,20,15,0xb5a76c,1.12)
        placa(p,-9,b-6,18,13,0xffefb4,1.21)
        for a in (-5,3):placa(p,a,b-4,2.9,9,tinta,1.42)
    for b in (-18,19):porca(*p(0,b,1.12),1.5*r)


def orientacao(x,y,s=1):
    tubo(x,y,0,2*s,48*s,ferro)
    for j in (1,-1):
        z=(27+j*8)*s
        p=lambda a,b:(x+(a-7)*j*s,y+j*1.5,z+b*s)
        quad(p(0,0),p(26,0),p(26,10),p(0,10),0x80442d)
        tri(p(26,-1),p(33,5),p(26,11),bronze)
        for i in range(3):
            beam(p(12+i*4,3),p(14+i*4,7),.65*s,ouro)
        ponto(p(7,5),1.87*s,zinco)
    shadow(x,y,.16,8,5,.52)


def fio(pts,r,c):
    # Bainha colorida e nervuras nas curvas do cabo.
    ant=pts[0]
    n=5
    for a,b,d in zip(pts,pts[1:],pts[2:]):
        for j in range(n+1):
            f=j/n
            p=entre(entre(entre(a,b,.5),b,f),entre(b,entre(b,d,.5),f),f)
            if ant!=p:
                beam(ant,p,r,c,11)
                beam(ant,entre(ant,p,.24),r*1.07,tint(c,.58),11)
                ponto(p,r,c)
            ant=p
    beam(ant,pts[-1],r,c,11)
    for a,b in [(pts[0],pts[1]),(pts[-1],pts[-2])]:
        flange(a,entre(a,b,.31),r*1.29,zinco)


amarelo=0xffde22


def derivacao():
    inicio=len(scene._faces)
    shadow(208,185,.28,51,26,.55)
    for x in (182,225):
        for y in (157,182):tubo(x,y,0,5,21,grafite)
    box(205,172,24,69,30,18,ferro,-.12)
    box(205,172,33,72,32,4,zinco,-.12)
    for i in range(4):
        x,y=181+i*16,170-i
        roldana(x,y,35,6,3,grafite)
        roldana(x,y,39,4.4,3,amarelo)
    for p in [[(181,170,40),(177,170,85),(194,143,46),(181,140,0)],
              [(197,169,40),(199,161,70),(228,143,64),(224,144,0)],
              [(213,168,40),(211,187,48),(203,189,12),(178,185,16),(174,192,0)],
              [(229,167,40),(254,162,46),(260,174,37),(251,184,2)]]:
        fio(p,3.77,amarelo)
    for i in range(8):
        box(184+6*i,189-i*.64,25,4,3,5,menta if i<5 else grafite)


    # O relevo da central segue a faixa inacessível entre as duas trilhas.
    for off in range(inicio,len(scene._faces),40):
        for k in (4,16,28):
            py,z=struct.unpack_from('<ff',scene._faces,off+k)
            struct.pack_into('<ff',scene._faces,off+k,145+.7*(py-113),z*.7)


def contrafortes():
    w,h=384,768
    base=estrada((63,.38,[(255,-12),(205,92),(104,161),(151,308),(195,553),(178,686)]),
                 (57,.39,[(241,60),(301,169),(195,357)]))
    trilhos(w,h,lambda x,y:max(base(x,y),1.59-(abs(x-169+13*sin(.032*y))/79)**2-((y-744)/132)**2))
    paredao([(-9,217),(3,130),(29,97),(49,74),(116,31),(158,11),(176,-21)],169,-16,-4)
    paredao([(322,-28),(337,39),(381,79),(417,100)],212,25,-16)
    paredao([(-38,538),(4,523),(38,498),(43,440),(15,341),(33,290),(9,241),(1,160)],159,-49,-13)
    paredao([(485,753),(448,684),(426,599),(393,562),(367,539),(403,499)],129,79,-29)
    for x,y,s in [(397,383,1.35),(423,422,1.46),(377,512,1.12),(411,727,1.21),(370,770,1.4)]:
        tree(x,y,s,.89)
    floresta([(384,210),(348,249),(314,296),(342,383),(361,482)])
    floresta([(384,561),(378,663),(307,720)])
    franja([(310,294),(339,370),(375,484)])
    franja([(16,81),(13,213),(48,313),(75,398),(74,484)])
    derivacao()
    tomada(304,575,1.41,-.66)
    cylinder(302,505,.15,19,1.21,ferro,23)
    cylinder(302,505,1.49,16,.31,0xcacab1,23)
    for x in (296,306):box(x,505,1.99,2.6,7,.48,tinta,-.25)
    # Três conectores no paredão, um deles pendurado pelo fio.
    box(355,36,26,64,13,20,ferro,.54)
    for x,y,c in [(317,41,amarelo),(338,53,gelo),(351,76,fogo)]:
        boca((x,y-10,25),(x,y+4,12),6,c)
        beam((x,y+4,12),(x,y+5,11),4.3,c)
    fio([(353,43,31),(331,61,25),(339,64,13),(349,70,18)],1.11,tinta)
    for x,y in [(9,208),(25,324)]:
        box(x,y,26,32,21,55,grafite)
        boca((x,y,31),(x+16,y+18,19),17)
    fio([(24,298,37),(46,275,56),(3,243,61)],1.74,cobre)
    box(75,464,21,28,26,42,turquesa,-.42)
    box(82,477,19,22,4,33,tinta,-.42)
    box(75,464,43,30,28,3,0x94d69d,-.42)
    for k in range(6):box(85,476,7+4*k,19,6,1.6,zinco,-.42)
    fio([(15,450,26),(46,469,36),(54,484,11),(72,470,13)],3,ferro)
    for x,y,r in [(351,756,67),(307,756,49),(261,773,28),(12,735,62),
                  (63,766,55),(29,677,22),(72,533,13),(88,538,6)]:
        pedra(x,y,0,r,pick([0x73503e,0x8c5d3c,0x856255]))
    for x in (30,293):
        roldana(x,768,19,29,16,ferro)
        for j in range(6):box(x-12+j*5,776,43,2,37,2,lima,.31)
    fio([(333,736,35),(293,702,20),(259,703,16),(242,706,5)],4,amarelo)
    for x in (38,47,56,65):
        fio([(x,781,0),(x,762,26),(x+21,752,44)],3.5,fogo)
    for x,y in [(27,623),(337,598),(34,369),(55,327),(30,184),(377,89)]:
        bush(x,y,1.02)
    salvar('panorama0',w,h)


if __name__=='__main__':
    contrafortes()

