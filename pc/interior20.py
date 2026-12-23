"""ROOM20, área 235 • Pista de gelo da arena.

A câmera do disco mantém o alvo um pouco acima do meio do tablado. A escada
51 dá acesso ao saguão. Na passagem sul o mapa só fornece a posição de saída
52, sem um valor especial nas células de piso. Não há degrau entre os dois.
"""
from interior_comum import *
from santuario import brilho,anel,disco,filao,cristal
import santuario

ceu=0xc5edf8
neve=0xf0ffff
azul_gelo=0x74c0e8
ciano=0x54e5eb
azul_aco=0x367eb3
violeta=0x665eb5
lilas=0xd9c8fc
anil=0x3166c0
rosa=0xe85b88
fundo=0x253267


def poza(x,y):
    # A luz do teto se abre sobre os campos translúcidos de gelo.
    a=max(0,1-hypot((x-171)/149,(y-161)/82))
    b=max(0,1-hypot((x-101)/56,(y-223)/81))
    return mix(mix(azul_gelo,neve,a**.72),ceu,b*.78)


def pista():
    def p(t,r,z=0):
        return 171+132*r*cos(t)-4*r*sin(t),166+54.4*r*sin(t),z
    for i in range(112):
        a,b=tau*i/112,tau*(i+1)/112
        for j in range(31):
            r,s=j/31,(j+1)/31
            x,y,_=p(a,r)
            cor=tint(poza(x,y),u(.983,1.018))
            if j==0:tri(p(a,0),p(a,s),p(b,s),cor)
            else:quad(p(a,r),p(a,s),p(b,s),p(b,r),cor)
        if not (a<.19 or a>5.64 or 1.02<a<2.2):
            filao(p(a,1)[:2],p(b,1)[:2],0,33,azul_aco)
            for r,d,z,c in [(.994,.035,.16,neve),(.959,.022,.27,ciano),(.938,.007,.18,neve)]:
                quad(p(a,r,z),p(b,r,z),p(b,r-d,z),p(a,r-d,z),c)
            if i%3==0:
                h=u(.4,2.9)
                tri(p(a,.988,h),p(a,.924,.41),p(b,.99,.77),neve)
    # Ponte de chegada para a arena ampliada e patamar da escadaria.
    for pts,lateral in [([(98,198),(235,198),(249,264),(78,264)],True),
                        ([(271,135),(400,121),(400,177),(286,177)],False)]:
        t=bilinear(pts)
        for i in range(39):
            for j in range(18):
                x,y,z=t(i/39,j/18,.09)
                c=poza(x,y)
                if lateral and j>8:c=mix(c,lilas,(j-8)*.023)
                placa(t,i/39,j/18,.0257,.0557,.09,tint(c,u(.97,1.031)))
        for i in [0,1]:
            a=(0,i) if not lateral else (i,.225)
            b=(1,i) if not lateral else (i,1)
            filao(t(*a,0)[:2],t(*b,0)[:2],0,29,anil)
            for q,c in [(.036,ceu),(.016,neve)]:
                if lateral:placa(t,(1-q)*i,.225,q,.775,.27-.54*q,c)
                else:placa(t,.117,(1-q)*i,.883,q,.27-.54*q,c)
    # Marcas de deslizamento e reflexos dos tubos sob a superfície.
    for x,y,d in [(131,123,20),(228,126,15),(240,125,12)]:
        for i in range(12):
            t=i/12
            disco(x+sin(i*2.44)*.7,y+t*d,.23,3+7*(x>200),.91,mix(0x5999c0,ceu,t),12)
    for _ in range(67):
        a=u(0,tau)
        b=u(.26,.96)
        x,y,z=p(a,b,.36)
        tri((x-5,y,z),(x+10,y+.42,z),(x+2,y+.62,z),mix(poza(x,y),neve,.47))
    # Alvo de quatro faixas. A perspectiva torna o arco do fundo mais estreito.
    def arco(a,r,z=.41):
        x=178+r*cos(a)*(1+.108*sin(a))
        y=155+r*sin(a)*(.388+.05*sin(a))
        return x,y,z
    for i in range(120):
        a,b=i*tau/120,(i+1)*tau/120
        for r,w,c in [(74,1.44,neve),(72.56,14.9,rosa),(57.66,17.9,ceu),
                      (39.76,15.7,anil),(24.06,1.7,neve),(22.36,22.36,ceu)]:
            m=.06+.25*(.5+.5*cos(a+1.1))**6
            if r==w:tri(arco(a,r),arco(b,r),arco(a,0),mix(c,neve,m))
            else:quad(arco(a,r),arco(b,r),arco(b,r-w),arco(a,r-w),mix(c,neve,m))
        for r in (25.8,57.2,69.9):
            quad(arco(a,r,.5),arco(b,r,.5),arco(b,r-.82,.5),arco(a,r-.82,.5),mix(neve,rosa if r>60 else ceu,.33))
    for j in range(27):
        a=u(0,tau)
        r=u(22,99)
        for i in range(7):
            t=a+i*.024
            quad(arco(t,r,.61),arco(t+.024,r,.61),arco(t+.024,r+.25,.61),arco(t,r+.25,.61),ceu)
    for j in range(45):
        x,y,_=p(u(0,tau),u(.71,.91))
        brilho(x,y,.92,u(.54,1.81))


def gelo():
    # A curva da parede acompanha o semicírculo posterior do piso.
    def q(x):
        return 151-44*max(0,1-((x-161)/134)**2)**.58
    def p(x,z,d=0):
        return x+(x-180)*.00079*z,q(x)+d,z
    # Mureta curva entre o círculo de jogo e a parede, sem espaço no
    # encontro com o patamar. A massa de neve fica abaixo do plano útil.
    def pe(x):
        return 166-54.4*max(0,1-((x-171)/132)**2)**.5+2.3
    for i in range(132):
        a=39+i*1.94
        b=a+1.99
        y=min(q(a),pe(a))-5
        z=min(q(b),pe(b))-5
        quad((a,y,-.4),(b,z,-.4),(b,pe(b),-.4),(a,pe(a),-.4),
             tint(ceu,u(.93,1.04)))
        if i%4==1:
            tri((a,y,-.21),(b,pe(b),-.21),(b+1,pe(b)+1,-.21),neve)
    for i in range(52):
        x=39+4.78*i
        l=.5+.35*sin(x*.19)+.15*sin(x*.4)
        for j in range(16):
            z=j*15
            cor=mix(0x5a8ac6,0xc1f0ff,min(1,z/94)**.6)
            cor=mix(cor,0x61d6e7,.14+.43*l)
            c=tint(cor,u(.98,1.018))
            quad(p(x,z),p(x+4.8,z),p(x+4.8,z+15),p(x,z+15),c)
        for j in range(3):
            a=x+u(.48,2.34)
            z=u(0,139)
            t=u(23,78)
            tri(p(a,z,.18),p(a+.53,z,.18),p(a+u(-1.5,1.5),z+t,.18),mix(ceu,neve,.37))
        for z,r,c in [(3,1.97,azul_aco),(10,.78,neve)]:
            beam(p(x,z,1.2),p(x+4.81,z,1.2),r,c)
    # Grandes facetas na lateral inclinada da escada.
    def lateral(x,z,a=0):return x,132-(x-282)*.115+a,z
    for i in range(23):
        c=mix(0x638fcf,0x9bd9ff,.49+.44*cos(i*.66))
        for j in range(10):
            placa(lateral,278+5*i,j*18,5,18,.12,mix(c,lilas,j*.04))
    for i in range(74):
        x=u(42,276)
        h=u(145,188)
        brilho(x,q(x)-h*.8,h+3,u(.4,1.41),neve)
    # Cristais sobre a neve da borda, em ambos os lados do acesso.
    for x,y,h in [(49,145,24),(56,134,16),(64,129,12),(78,125,9),(94,118,15),(251,114,12),(266,117,19),(277,124,13),(288,122,11)]:
        for j in range(4):
            cristal(x+u(-5,5),y+u(-2,1),0,u(2,4),h*u(.46,1.04),u(-4,5),
                    pick([ceu,lilas,ciano]),6)


def escada():
    # Espelhos estreitos com bocel claro, início depois da faixa 51.
    for j in range(6):
        z=6.4*j
        x=297+j*16.2
        pts=[(x,132-j*1.2),(x+17,130.8-j*1.2),(x+38,165.8-j*1.2),(x+21,167-j*1.2)]
        p=bilinear(pts)
        tabua(pts,-10,z+14.2,0x7094cf)
        placa(p,.01,.015,.975,.98,z+4.33,ceu)
        placa(p,.01,.03,.124,.939,z+4.42,neve)
        placa(p,.735,.05,.05,.91,z+4.45,azul_gelo)
        for i in range(6):placa(p,.27,.07+.162*i,.21,.086,z+4.6,neve)
        for i in (0,1):cylinder(*p(.13,.08+.84*i,z+4.4),.87,.45,azul_aco,8)


def instalacao():
    # Duto coberto de gelo, boca flangeada e presilhas de aço esmaltado.
    tubo([(236,118,1),(236,118,48),(240,117,55),(246,113,59),(250,109,59)],9.4,azul_aco)
    for h in [4,29,47]:
        cylinder(236,118,h,10.92,3.1,prata,16)
        ring(236,118,h+2.71,10.9,.63,ceu,16)
        for j in range(5):
            a=j*pi/4
            porca(236+10.7*cos(a),118+6.42*sin(a),h+1.63,.72,ferro)
    beam((246,113,59),(254,109,60),10.67,prata,19,top=12.03)
    beam((252,110,60),(255,109,60),13.21,azul_aco,18)
    beam((235,114,17),(222,115,17),6.94,prata,19)
    for y,r,c in [(116,12.6,azul_aco),(118,12.2,prata),(120,10.5,anil),(121,8.4,ferro)]:
        beam((222,y,17),(222,y+1.5,17),r,c,20)
    for j in range(8):
        a=j*tau/8
        porca(222+11.2*cos(a),120,17+11*sin(a),.81,neve)
    for x in [-5,-2,1,4]:
        beam((222+x,123,11),(222+x,123,23),.61,aco)
    for i in range(9):
        x=227+i*1.93
        h=u(37,42)
        beam((x,123,h),(x+.2,123,h-u(2,9)),1.2,neve,6,.12)
    for i in range(17):
        x,y,h=237+u(-5,5),123.6,u(8,48)
        brilho(x,y-.8*h,h+2.2,u(.52,1.28))
    shadow(230,126,.76,21,4,.34)
    shadow(134,123,.73,10,3.3,.37)
    # Linha fina da tubulação de refrigeração e manômetro.
    pts=[(134,119,1),(134,119,60),(138,119,65),(156,119,65),
         (163,119,72),(163,119,105),(157,119,113),(136,119,113),
         (130,119,119),(130,119,141),(144,119,158)]
    tubo(pts,1.48,azul_aco)
    for x,y,z in pts[1:-1:2]:
        ball(x,y+.54,z,1.65,1.26,1.74,prata)
    for x in (130,138):
        cylinder(x,119,0,2.03,28,prata)
        for z in (1,8,26):cylinder(x,119,z,2.65,1.64,azul_aco)
    for z in (7,24):beam((130,119,z),(138,119,z),1.72,ferro)
    for y,r,c in [(119,8.66,ferro),(121,8.01,ciano),(122,6.58,neve)]:
        beam((163,y,94),(163,y+1.33,94),r,c,22)
    for j in range(9):
        a=j*pi*.153-.384
        beam((163+4.7*cos(a),124,94+4.7*sin(a)),(163+6.1*cos(a),124,94+6.1*sin(a)),.32,anil)
    beam((163,124,94),(166.2,124,98.1),.59,rosa)
    porca(163,124,94,.87,ferro)


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(235)
    box(192,60,-88,396,272,8,0x121834)
    santuario.rng.seed(23520)
    pista()
    gelo()
    instalacao()
    escada()
    salvar("interior20",384,256)


if __name__=="__main__":
    montar()
