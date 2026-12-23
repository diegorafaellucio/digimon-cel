"""YAKA11A, saguão da mansão. Gerar com python -B pc/mansao11a.py.

O pórtico e o mezanino têm dois planos de navegação no disco, mas são o
mesmo salão. As alturas das peças são relativas ao andar ativo. O desenho
da escada e da varanda conserva a projeção ao mudar a área do jogo.
"""
from math import sin,cos,pi,tau,hypot,ceil
from canion2 import (inicio,u,salvar,p,entre,curva,mix,tri,
                     quad,box,beam,ball,cylinder,shadow,tint)

marfim,ocre,nogueira,ouro,veludo,sombra=0xf3dfac,0xc78c4f,0x743c32,0xf5b44e,0x98203a,0x30263d
seda,palha,bronze,mel=0xffefc9,0xe2b176,0x965535,0xffdb78
cafe,vinho,verniz,rosa=0x472530,0x62172f,0xaa5b34,0xd94249
vidro,prata,aceso=0x58cabb,0x91a5a3,0xffffd6
piso=0
andar=181


def fita(pts,r,c,n=7):
    for a,b in zip(pts,pts[1:]):beam(p(*a),p(*b),r,c,n)


def medalhao(x,y,z,r,c=ouro):
    for i in range(8):
        def v(k):
            a=tau*k/8
            d=r*(.34 if k%2 else 1)
            return p(x+d*cos(a),y+d*sin(a),z)
        tri(v(i),v(i+1),p(x,y,z+.23*r),c if i%2 else tint(c,1.15))


def assoalho(x0,x1,y0,y1,z,cor,passo,limite=None):
    # Réguas de madeira encerada com tábuas alternadas e luz de janela.
    y=y0
    j=0
    while y<y1:
        h=min(y1-y,passo*(1+.54*(y-y0)/(y1-y0)))
        x=x0
        k=0
        while x<x1:
            w=min(x1-x,h*u(5.6,11.6) if k else h*u(1,10))
            c=tint(cor(x+w/2,y+h/2),u(.93,1.05))
            def q(t,d,r=0):
                a,b=x+w*t,y+h*d
                if limite:a=max(limite(b)[0],min(a,limite(b)[1]))
                return p(a,b,z+r)
            quad(q(0,0),q(1,0),q(1,1),q(0,1),c)
            quad(q(0,.96,.04),q(1,.96,.04),q(1,1,.04),q(0,1,.04),tint(c,.72))
            quad(q(0,0,.06),q(.008,0,.06),q(.008,1,.06),q(0,1,.06),tint(c,.69))
            quad(q(.025,0,.07),q(.98,0,.07),q(.98,.073,.07),q(.025,.073,.07),tint(c,1.21))
            for _ in range(13):
                a,b=u(.04,.71),u(.1,.89)
                tri(q(a,b,.09),q(a+u(.07,.28),b,.09),q(a+.07,b+.04,.09),tint(c,u(.8,1.24)))
            x+=w
            k+=1
        j+=1
        y+=h


def tapete(x,y,w,a,b,t,z):
    # Cada lance tem um encontro de tecido nas bordas, sem degraus
    # salientes na faixa de travessia.
    def q(i,j,d):return p(x+(w+(b-w)*j)*i,y+(a-y)*j,z+(t-z)*j+d)
    quad(q(-1,0,.41),q(1,0,.41),q(1,1,.41),q(-1,1,.41),veludo)
    for lado in (-1,1):
        for k,m,c in [(0,.36,0xa72538),(.866,.99,vinho),(.936,.964,ocre),(.8,.827,ouro),(.771,.789,vinho),(.03,.047,0xbf4c3b)]:
            quad(q(k*lado,0,.5),q(m*lado,0,.5),q(m*lado,1,.5),q(k*lado,1,.5),c)
    for i in range(max(1,round((a-y)/8))):
        k=max(1,round((a-y)/8))
        for d in (-1,1):
            quad(q(.9*d,(i+.21)/k,.68),q(.936*d,(i+.52)/k,.68),q(.9*d,(i+.91)/k,.68),q(.858*d,(i+.52)/k,.68),mel)
    if a-y>18:
        n=ceil((a-y)/37)
        for j in range(n):
            for l in (-1,1):
                for i in range(13):
                    def v(k,t):
                        return q(l*(sin(k*pi/13)*.237+t),(j+k/13)/n,.67)
                    quad(v(i,0),v(i+1,0),v(i+1,.023),v(i,.023),0xd38249)
            for d in [-1,1]:
                quad(q(0,(j+.19)/n,.78),q(.083*d,(j+.5)/n,.78),q(0,(j+.81)/n,.78),q(.026*d,(j+.5)/n,.78),mel)


def parede(d):
    # Paredes cônicas seguindo as quatro portas do mesmo corte de câmera.
    def ponto(k,j,h,t=0):
        a=184+k*194
        b=242+k*329
        z=piso+(h if h<145 else 145+(h-145)*.095)
        return p(384+d*(a-t),b-.8*h,z)
    for i in range(18):
        for j in range(5):
            c=mix(0x836052,marfim,.33+.41*sin(i*.18+.34)+.21*cos(j*.69+i*.11))
            a=i/18
            b=(i+1)/18
            def r(t,z,w=0):return ponto(t,0,z,w)
            quad(r(a,57*j),r(b,57*j),r(b,57*(j+1)),r(a,57*(j+1)),tint(c,u(.96,1.04)))
        for l in (0,):
            # Lambris incrustados e friso.
            for k,m,c,t in [(0,68,nogueira,.22),(6,59,verniz,.48),(9,56,ocre,.67),
                             (11,54,bronze,.8),(60,64,ouro,1.1)]:
                w=0 if k in (0,60) else .005
                quad(r(a+w,l+k,t),r(b-w,l+k,t),r(b-w,l+m,t),r(a+w,l+m,t),c)
            beam(r(a,l+66,2),r(b,l+66,2),2,nogueira,7)
            beam(r(a,l+4,2),r(b,l+4,2),3,cafe,7)
            for j in range(3):beam(r(a+.012*j,l+12,1.22),r(a+.012*j,l+52,1.22),.46,ocre)
    # A perspectiva da fachada converge mais depressa no mezanino.
    # O reboco, os lambris e as portas acompanham essa segunda inclinação.
    for i in range(21):
        def q(k,h,s=0):
            x=170+10*k
            y=111+1.02*(x-170)
            return p(384+d*(x-s),y-h,andar+h*.74+s)
        for j in range(9):
            c=mix(0x8d6044,marfim,.87+.097*cos(i*.4+j*.62))
            quad(q(i,j*40),q(i+1,j*40),q(i+1,40*(j+1)),q(i,40*(j+1)),c)
        for h,t,c in [(0,49,verniz),(6,42,ocre),(12,34,bronze),(13,31,0xd89051)]:
            quad(q(i,h,1),q(i+1,h,1),q(i+1,t,1),q(i,t,1),c)
        beam(q(i,46,3),q(i+1,46,3),2.1,nogueira)
        beam(q(i,3,3),q(i+1,3,3),1.71,ouro)
        beam(q(i,3,3),q(i,46,3),.96,nogueira)
    # Passagens abertas, com uma pequena arandela de cada lado.
    for alto,a,b in [(False,.142,.307),(False,.671,.889),(True,.06,.23),(True,.53,.809)]:
        base=andar-piso if alto else 0
        h=94 if alto else 132
        if alto:
            # Piso da galeria encurta a fuga do andar de cima.
            def p0(k,t,z):
                q=(k-a)/(b-a)
                x0,x1=([173,207] if a<.1 else [249,305])
                y0,y1=([115,149] if a<.1 else [192,247])
                return p(384+d*(x0+(x1-x0)*q-t),y0+(y1-y0)*q-.8*z,base+piso+z+12+t)
        else:
            def p0(k,t,z):return ponto(k,0,z,t)
        for j,t,c in [(0,3,cafe),(.008,5,bronze),(.014,7,ouro),(.019,9,0x211b30)]:
            quad(p0(a+j,t,0),p0(b-j,t,0),p0(b-j,t,h-54*j),p0(a+j,t,h-54*j),c)
        for j,c in enumerate((cafe,verniz,ouro)):
            beam(p0(a-.02,4,h+2*j),p0(b+.02,4,h+2*j),3.4-j,c,7)
        for k in (a,b):
            beam(p0(k,6,1),p0(k,6,h),2.24,verniz,8)
            x,y,z=p0(k,11,h*.82)
            beam((x,y,z-9),(x,y,z),1.17,ouro,7)
            ball(x,y,z,3.7,2.4,4.1,aceso,13,7)
            ball(x-.72,y+1.2,z+1.2,2,1.51,3,0xffffee,9,6)


def arco(x,y,z,d,s):
    # Arabesco sobre a face vertical da varanda.
    for l in (-1,1):
        pts=[]
        for j in range(12):
            a=pi*j/11
            v=x+s*l*7.4*sin(a*.77)
            pts.append((v,y+s*(6*cos(a)-.05*(v-x)*d),z-j*.016))
        fita(pts,.65*s,bronze,5)
    medalhao(x,y-2,z,3*s,ouro)


def varandas():
    # A área superior foi traçada com a grade da variante B.
    lados=[(111,168),(139,204),(175,243),(206,273),(233,301)]
    perf=[(111,52),(134,52),(147,52),(155,118),(181,141),(194,134),(202,131),(215,145),(224,179),(233,208)]
    for d in (-1,1):
        def q(t,w,z=0):
            l=curva(perf,t); a=curva(lados,t)
            return p(384+d*(l+(a-l)*w),t,andar+z)
        for j in range(32):
            a,b=111+122*j/32,111+122*(j+1)/32
            for i in range(4):
                w,r=i/4,(i+1)/4
                c=tint(mix(nogueira,ocre,.41+.24*cos(j*.31)),u(.93,1.08))
                quad(q(a,w),q(a,r),q(b,r),q(b,w),c)
                quad(q(a,w,.14),q(b,w,.14),q(b,w+.004,.14),q(a,w+.004,.14),tint(c,.72))
                for _ in range(3):
                    t=u(.04,.67)
                    tri(q(a+t,w+.01,.13),q(a+1,w+.17,.13),q(a+1.6,w+.04,.13),tint(c,1.12))
        # Balcões de ferro e corrimão envernizado. Plano inferior termina
        # acima da primeira célula do saguão.
        pontos=[(331,148),(268,148),(249,151),(239,155),(248,166),
                (253,179),(249,191),(235,202),(208,214),(165,222),
                (123,227),(83,228),(66,226)]
        ant=None
        for k,(a,b) in enumerate(zip(pontos,pontos[1:])):
            n=max(1,ceil(hypot(b[0]-a[0],b[1]-a[1])/9))
            for i in range(n+1):
                if i==0 and k:continue
                x,y=entre(a,b,i/n)
                x=384+d*(384-x)
                def v(z):return p(x,y-.8*z,andar+z)
                if ant:
                    for j,t,c in [(-20,-18,nogueira),(-18,-16,ouro),(-16,-2,ocre),(-2,1,cafe),(1,3,mel)]:
                        quad(ant(j),v(j),v(t),ant(t),c)
                    for j,r,c in [(31,1.47,ouro),(29,2.71,nogueira),(5,1.31,bronze)]:
                        beam(ant(j),v(j),r,c,8)
                cylinder(*v(3),1.14,27,bronze,9)
                for h,r,c in [(6,2.1,ouro),(15,1.86,verniz),(18,1.45,ouro),(26,1.64,ouro)]:
                    ball(*v(h),r,.6*r,r*1.37,c,9,5)
                medalhao(x,y+7.2,andar-5,3.4,bronze)
                if i%2==0:medalhao(x,y+7,andar-4,1.65,mel)
                ant=lambda t,x=x,y=y:p(x,y-.8*t,andar+t)
    assoalho(224,544,103,154,andar,lambda x,y:mix(nogueira,ocre,.47),6)
    tapete(384,113,33,154,37,andar+.07,andar+.07)


def cortina():
    # Painel de espelhos no alto, armação gótica e veludo franzido.
    for i in range(24):
        x=210+i*14.5
        for j in range(11):
            y=j*13-14
            cor=mix(0x1e2034,0x6b7286,.63*max(0,1-hypot(x-374,1.52*(y-59))/127))
            quad(p(x,y,andar+1),p(x+14.5,y,andar+1),p(x+14.5,y+13,andar+1),p(x,y+13,andar+1),cor)
    def v(x,y,t=1):return p(x,y,andar+t+1.17*(111-y))
    for i in range(-6,7):
        x=384+i*18
        beam(v(x,111,5),v(x,-5,5),1.1,bronze,7)
        if abs(i)<5:
            for d in (-1,1):
                pts=[(x+18*d*j/8,38-4.2*j+.17*j*j,andar+12+4.1*j) for j in range(9)]
                fita(pts,.81,ouro)
    for y in (16,34,86,106):
        beam(v(265,y,4),v(503,y,4),1.16,nogueira,8)
    for i in range(8):
        def q(t,r):return p(384+r*sin(t*pi/4),59-r*cos(t*pi/4),andar+78)
        tri(q(i,19 if i%2==0 else 6),q(i+1,19 if i%2 else 6),p(384,59,andar+80),mel)
    ball(*p(384,59,andar+81),5.4,3.6,6.6,aceso,14,8)
    for d in (-1,1):
        for j in range(16):
            for i in range(13):
                def ponto(k,t):
                    x=384+d*(94+4.5*k-46*max(0,1-t/49)**2-7*cos(.048*t))
                    return p(x,t,andar+7+3*cos(1.56*k)+1.16*(118-t))
                c=mix(0x591128,0xcd3044,.46+.4*cos(1.54*j)+.08*sin(i*.27))
                y=i*11-14
                quad(ponto(j,y),ponto(j+1,y),ponto(j+1,y+11),ponto(j,y+11),c)
            beam(ponto(j,36),ponto(j+1,36),2,ouro,7)
        fita([(384+d*104,36,andar+107),(384+d*95,51,andar+95),(384+d*97,64,andar+90)],1,ouro)
        cylinder(*p(384+d*97,71,andar+88),2.49,7,mel,8,1.33)


def escada():
    # Dois lances e um patamar liso. Os primeiros degraus da base
    # coincidem com o limite do gatilho 116, a descida com o 113.
    for i in range(30):
        a,b=i/30,(i+1)/30
        za,zb=andar-181*a,andar-181*b
        y=154+239*a
        v=154+239*b
        w=39+20*a
        r=w+20/30
        z=za
        patamar=10<=i<=12
        h=0 if patamar else 3.55
        def t(x,y,z):return p(384+x,y,z)
        c=tint(palha,1.04 if i%2 else .94)
        quad(t(-w,y,z),t(w,y,z),t(r,v-h,zb+h*1.25),t(-r,v-h,zb+h*1.25),c)
        quad(t(-r,v-h,zb+h*1.25),t(r,v-h,zb+h*1.25),t(r,v,zb),t(-r,v,zb),bronze)
        tapete(384,y,37+10*a,v-h,37+10*b,zb+h*1.25,za)
        if h:
            quad(t(-37-10*b,v-h,zb+h*1.25+.47),t(37+10*b,v-h,zb+h*1.25+.47),
                 t(37+10*b,v,zb+.47),t(-37-10*b,v,zb+.47),vinho)
        for d in (-1,1):
            beam(t(w*d,y,za),t(r*d,v,zb),1.4,ouro,6)
    tapete(384,392,47,566,67,piso,piso)
    for i in range(2):
        for j in range(37):
            x=384+(-1 if i==0 else 1)*(39+j*.54)
            y=155+6.4*j
            z=andar-4.91*j
            cylinder(*p(x,y-15,z+19),1.31,13,bronze,8)
            ball(*p(x,y-14,z+17),1.75,1.1,2.17,ouro,9,5)
            beam(p(x,y,z),p(x,y-14,z+17),1.252,nogueira,8)
        for m,c,r in [(19,nogueira,2.37),(21.6,ouro,1.22)]:
            fita([(384+(-1 if i==0 else 1)*(39+j*.54),155+6.4*j-.8*m,andar-4.91*j+m) for j in range(37)],r,c)


def candelabro(d):
    x=384+47*d
    y=245
    z=andar-66
    cylinder(*p(x,y,z),3.12,83,bronze,11,1.85)
    for h,r,c in [(0,6,bronze),(4,5,ouro),(21,4.2,bronze),(25,3.5,mel),(61,4,ouro)]:
        cylinder(*p(x,y-h*.8,z+h),r,3,c,12)
    for k in range(-2,3):
        a=x+10*k
        t=y-67+4.5*abs(k)
        fita([(x,y-46,z+57),(a,t+19,z+70),(a,t+4,z+79)],1.5,ouro)
        cylinder(*p(a,t+6,z+79),4.1,2.36,mel,11)
        ball(*p(a,t,z+86),4.31,2.67,6.17,aceso,14,9)
        ball(*p(a-1,t-1,z+92),2.1,1.36,4.1,0xffffff,12,7)


def serpente(d):
    # Volutas esculpidas, cabeça de dragão e asas nas bases do corrimão.
    x=384+d*51
    for j,h,w,c in [(0,5,23,bronze),(5,17,19,ocre),(22,5,23,bronze),(27,3,24,ouro)]:
        box(x,395+.8*piso,piso+j+h/2,w,12,h,c)
    medalhao(x,388,piso+15,5,mel)
    pts=[]
    for j in range(35):
        t=j/34
        a=x+d*8*sin(t*2.11*tau)
        y=370-48*t
        z=piso+33+57*t
        pts.append((a,y,z))
        if j:
            beam(p(*pts[-2]),p(*pts[-1]),3.4+t*1.81,bronze,10)
        if j%3==1:
            ball(*p(a,y-1,z+4),3,2.04,2.17,ouro,11,6)
    ball(*p(x,322,piso+96),9,5.4,9,ocre,16,10)
    ball(*p(x+d*7,326,piso+93),6,4,4,ouro,14,7)
    ball(*p(x+d*2,320,piso+104),2.2,1.41,2.38,sombra,10,7)
    ball(*p(x+d*4,319,piso+106),1.23,.9,1.27,vidro,9,6)
    for i in range(4):
        beam(p(x-3*d,321,piso+96),p(x-d*(10+1.5*i),307+i*4,piso+109),3,ouro,8,.12)


def detalhes():
    # Composição simétrica. As pilastras ficam paralelas às jambas,
    # deixando o vão de cada porta visível desde a direção de chegada.
    for d in (-1,1):
        x=384+d*274
        for i in range(8):
            a=pi*i/7
            f=7*cos(a)
            q=[(x+f,373,piso+8),(x+d*20+f,238,andar+43),(x+d*67+1.6*f,-12,andar+313)]
            fita(q,1.41,tint(ocre,.79+.22*sin(2*a)))
        for y,a,z in [(365,0,piso+17),(245,19,andar+41),(231,21,andar+51),
                      (151,36,andar+136),(69,52,andar+218)]:
            for k,c in [(0,nogueira),(2,ouro),(4,bronze)]:
                beam(p(x+d*a-12,y-k,z+k),p(x+d*a+12,y-k,z+k),2.12,c,7)
        # Arandelas geminadas sobre as colunas do salão.
        for a,y,z,s in [(234,259,piso+76,1),(347,347,piso+167,.97),(185,55,andar+121,1.14)]:
            x=384+d*a
            for r,c,t in [(8,nogueira,0),(6,ouro,3),(4,bronze,6)]:
                ball(*p(x,y,z+t),r,1.7,1.58*r,c,13,7)
            for d0 in (-1,1):
                n=x+10*d0*s
                fita([(x,y,z+8),(n,y+2,z+8),(n,y-7,z+22)],1.33,ouro)
                cylinder(*p(n,y-7,z+23),4.39,2.61,bronze,11)
                ball(*p(n,y-14,z+30),3.97,2.52,6.01,aceso,14,8)
                ball(*p(n-.89,y-15,z+34),2.1,1.4,3.21,0xffffee,14,7)
        # O intradorso recebe filetes de ouro e louros entalhados.
        chave=[(49,237),(89,240),(134,239),(177,232),(211,223),(232,214),
               (244,205),(250,191),(237,165)]
        for a,b in zip(chave,chave[1:]):
            n=ceil(hypot(b[0]-a[0],b[1]-a[1])/18)
            for j in range(n):
                u0,v0=entre(a,b,j/n)
                u1,v1=entre(a,b,(j+1)/n)
                def t(v,w):
                    return p(384+d*(384-v),w,andar+21)
                if v0>=212:
                    quad(t(u0,v0-11),t(u1,v1-11),t(u1,v1+6.5),t(u0,v0+6.5),ocre)
                    for h,r,c in [(4,1.55,nogueira),(6,1.26,ouro),(-10,1.1,nogueira)]:
                        beam(t(u0,v0+h),t(u1,v1+h),r,c,7)
                x=384+d*(384-(u0+u1)*.5)
                y=(v0+v1)*.5-2
                if y>210:
                    arco(x,y,andar+24,d,.95)
                    medalhao(x,y,andar+26,2.86,mel)
        # Placa esmaltada de bronze acima da entrada lateral.
        x=384+d*254
        y=77
        z=andar+113
        for w,h,c,k in [(17,27,cafe,0),(15,25,ouro,2),(14,23,nogueira,4),(12,20,veludo,6)]:
            def v(a,b):
                return p(x+a,y+b+d*.35*a,z+k-b)
            quad(v(-w,-h),v(w,-h),v(w,h),v(-w,h),c)
            tri(v(-w,h),v(w,h),v(0,h*1.3),c)
        medalhao(x,y,z+15,9,mel)
        for i in (-1,1):
            fita([(x+i*9,y+11,z+1),(x+i*6,y+15,z+1),(x,y+17,z+1)],1,ouro)
        # Fechamento da penumbra na parede posterior, sem cruzar o piso.
        for i in range(5):
            x=384+d*(85+22*i)
            beam(p(x,170,andar-27),p(x,235,piso+9),1.51,nogueira,6)
        for i in range(5):
            x=384+d*(44+i*11)
            y=148
            for t in (2,5,8):
                ball(*p(x,y-t,andar+41),1.54,.84,1.41,ouro,9,5)
    # Rosácea no espelho e pontos de costura nas quinas da passadeira.
    for i in range(24):
        def v(a,r):return p(384+cos(a*tau/24)*r,59+sin(a*tau/24)*r,andar+98)
        beam(v(i,20),v(i+1,20),.64,bronze,6)
        if i%3==0:ball(*v(i,20),1.31,1,1.5,mel,8,5)
    for d in (-1,1):
        for i in range(5):
            x=384+d*(13+8*i)
            medalhao(x,551,piso+1.02,2.57,ocre)
    beam(p(318,560,piso+1.27),p(450,560,piso+1.27),.87,ouro)
    for i in range(39):
        x=321+3.29*i
        beam(p(x,566,piso+.63),p(x,569+(i%3),piso+.63),.53,mel,4)


def sala(alto=False):
    global piso,andar
    inicio(52)
    # O corrimão é baixo na segunda câmera. A faixa vazada de balaústres
    # entra no piso da B, para não ocultar o ator nas portas laterais.
    piso=-265 if alto else 0
    andar=piso+181
    quad(*[p(x,y,piso-22) for x,y in [(-4,-4),(774,-4),(774,645),(-4,645)]],0x171525)
    def luz(x,y):
        k=1-hypot((x-384)/459,(y-417)/362)
        return mix(0x693c34,0xeab775,k)
    assoalho(-2,770,230,608,piso,luz,10)
    assoalho(263,505,608,651,piso,luz,11)
    for j in range(14):
        x=j*62
        quad(p(x,113,piso),p(x+62,113,piso),p(x+62,252,piso),p(x,252,piso),tint(0x553439,u(.84,1.21)))
        shadow(x,261+.8*piso,piso+.24,82,76,.67)
    for d in (-1,1):parede(d)
    varandas()
    cortina()
    escada()
    detalhes()
    for d in (-1,1):
        serpente(d)
        candelabro(d)
    salvar('mansao11b' if alto else 'mansao11a',768,640)


if __name__=='__main__':
    sala()
