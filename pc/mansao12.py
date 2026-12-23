"""YAKA12, despensa da mansão. Gerar com python -B pc/mansao12.py.

As vigas acompanham a sala oblíqua. A janela e o painel de indução são
altos para deixar os dois portais de mudança de área desobstruídos.
"""
from mansao11a import (inicio,entre,tri,quad,p,mix,tint,salvar,nogueira,ocre,bronze,ouro,
                        marfim,mel,vidro,sombra,cafe,prata,verniz,aceso,
                        u,cos,pi,sin,beam,ball,cylinder,shadow,
                        fita,medalhao)
from loja2 import ferro,aco
from scene import ring


def tela(v):return v[0],v[1]-.8*v[2],v[2]


def tabuas():
    # Os quatro cantos acompanham a perspectiva do recorte inclinado.
    def pt(a,b,h):return p(42+312*a+183*b-9*a*b,420-127*a+152*b-84*a*b,h)
    for i in range(32):
        for j in range(4):
            a,b=j/4,i/32
            def q(v,t,z=0):return pt(a+v/4,b+t/32,z)
            c=tint(mix(0x58333a,0xd49255,.23+.69*sin(pi*(.71*a+.62*b))),u(.82,1.18))
            quad(q(0,0),q(1,0),q(1,1),q(0,1),c)
            quad(q(0,0,.12),q(1,0,.12),q(1,.075,.12),q(0,.075,.12),tint(c,.59))
            quad(q(0,.08,.11),q(1,.08,.11),q(1,.18,.11),q(0,.18,.11),tint(c,1.29))
            for _ in range(24):
                v,t=u(.05,.71),u(.12,.9)
                tri(q(v,t,.19),q(v+u(.09,.26),t,.19),q(v+.09,t+.11,.19),tint(c,u(.73,1.3)))
            for v in (.067,.943):
                cylinder(*q(v,.6,.27),.68,.36,prata,7)
    # Extensões sob os gatilhos 81 e 82.
    for j in range(10):
        a,b=j/10,(j+1)/10
        quad(p(275+a*102,527-a*67,.34),p(275+b*102,527-b*67,.34),
             p(307+b*102,548-b*67,.34),p(307+a*102,548-a*67,.34),tint(ocre,u(.71,1.17)))
        quad(p(395+a*78,318+a*24,.39),p(395+b*78,318+b*24,.39),
             p(422+b*78,297+b*24,.39),p(422+a*78,297+a*24,.39),tint(verniz,u(.69,.94)))
    for i in range(17):
        shadow(52+18*i,422-7.37*i,.51,26,11,.37)


def parede(dir):
    def v(t,b,d=0):
        if dir<0:
            return p(42+t*312-b*58*(1-t),420-t*127-b*(370-t*110),b*291+d)
        return p(354+t*174+36*t*b,293+t*68-b*(260+t*72),b*291+d)
    # Reboco esverdeado com manchas de cal em torno do caixilho.
    for i in range(23):
        for j in range(26):
            def q(a,b,d=0):return v((i+a)/23,(j+b)/26,d)
            k=.43+.21*sin(.24*i+.15*j)+.17*cos(j*.431-i*.08)+u(-.07,.08)
            c=mix(0x517375,0xe9d9a1,k)
            quad(q(0,0),q(1,0),q(1,1),q(0,1),c)
            for _ in range(9):
                a,b=u(.02,.75),u(.06,.91)
                tri(q(a,b,.08),q(a+.26,b-.06,.08),q(a+.12,b+.16,.08),tint(c,u(.86,1.19)))
        for y,k,c in [(0,.026,nogueira),(.1,.069,bronze),(.159,.014,nogueira),(.1,.009,mel),(.145,.009,ocre),(.97,.054,cafe)]:
            t=i/23
            b=(i+1)/23
            f=(4 if y==.1 and k<.03 else 2.7 if y==.145 else 1.2)+9*y
            quad(v(t,y,f),v(b,y,f),v(b,y+k,f),v(t,y+k,f),c)
    for j in range(16):
        t=(j+.5)/16
        if dir==1 and .18<t<.72:continue
        x,y,z=tela(v(t,.127,8))
        medalhao(x,y,z,1.9,ouro)
    # Porta no lado curto, sombreada no vão e com pequenas guarnições.
    if dir==1:
        for j,(w,t,c) in enumerate([(.476,.39,cafe),(.44,.38,ocre),(.428,.364,ouro),(.41,.359,sombra),(.37,.34,0x191828)]):
            a=.451-w*.5
            quad(v(a,0,9+j),v(a+w,0,9+j),v(a+w,t,9+j),v(a,t,9+j),c)
        for a in (.225,.665):
            for h in (.028,.29,.366):medalhao(*tela(v(a,h,19)),3.2,mel)


def janela():
    def v(a,b,z=0):return p(144+a,279-b-.29*a,136+1.07*b+z)
    for i,(r,c) in enumerate([(62,nogueira),(59,ocre),(55,bronze),(51,0x162e42)]):
        pts=[(-r,-26+i*2),(r,-26+i*2),(r,21),(0,61-i*4),(-r,21)]
        for j in range(5):tri(v(0,0,5*i),v(*pts[j-1],5*i),v(*pts[j],5*i),c)
    for j in range(-2,3):
        x=j*19
        for a in (-1,1):
            for k in range(3):
                t=x+a*(9 if k%2 else -9)
                m=x-a*(9 if k%2 else -9)
                b=-19+k*20
                if k==2 and abs(j)==2:continue
                beam(v(t,b,27),v(m,b+20,27),1.28,aco,6)
                ball(*v(t,b,29),1.92,1.19,1.87,mel,8,5)
    # Reflexos de luz fria nos dois cantos do caixilho.
    for a,b in [(-31,18),(18,33),(-5,-6)]:
        medalhao(*tela(v(a,b,29)),4.15,vidro)
    for i in range(3):
        beam(v(-61,-26-i*2,24),v(61,-26-i*2,24),4,(ouro,bronze,verniz)[i],7)


def estante():
    for j in range(2):
        x,y=316,205+43*j
        h=132-41*j
        def v(a,b,z):return p(x+a+1.17*b,y-.256*a+b-z*.8,h+z)
        for d in (-1,1):
            beam(v(d*24,0,-2),v(d*24,0,-29),2.25,ferro,9)
            beam(v(d*24,0,-25),v(d*24,8,-4),1.67,aco,8)
            ball(*v(d*24,0,-30),2.61,2,2.7,ouro,9,5)
        quad(v(-37,-7,0),v(37,-7,0),v(37,6,0),v(-37,6,0),ocre)
        quad(v(-37,6,0),v(37,6,0),v(37,6,-7),v(-37,6,-7),nogueira)
        beam(v(-37,6,-2),v(37,6,-2),1.21,ouro,6)
        for d in (-1,1):
            a=d*13
            c=(vidro,0x294a55,marfim,bronze)[2*j+int(d>0)]
            r=6 if d<0 else 8
            cylinder(*v(a,-1,0),r,13,c,17)
            cylinder(*v(a,-1,13),r,6,c,17,r*.49)
            cylinder(*v(a,-1,19),r*.49,5,c,14)
            cylinder(*v(a,-1,23),r*.58,3,mel,14)
            ring(*v(a,-1,3),r,1,ouro,16)
            beam(v(a-r*.36,r*.43,6),v(a-r*.36,r*.43,14),.88,aceso,6)
            medalhao(*tela(v(a,r*.61,9)),3.6,mel)
    # Tubo preso à parede e bobina de três garras.
    conduto=[(-7,237,196),(43,224,186),(112,214,182),(158,198,192),(197,169,194),
             (258,178,188),(292,153,191),(319,158,193)]
    for a,b in zip(conduto,conduto[1:]):
        beam(p(*a),p(*b),3.35,ferro,10)
        beam(p(*a),p(*entre(a,b,.11)),5.2,prata,11)
        ball(*p(*a),4.3,3,4.4,aco,10,6)
    for a in [38,112,192,257]:
        y,h=min(((b,z) for x,b,z in conduto if abs(x-a)<10))
        beam(p(a,y-12,h+1),p(a,y+12,h+1),3.36,aco,7)
        ball(*p(a,y+12,h+3),3.46,1.7,3.2,ouro,9,5)
    # Feixes da descarga repercutem no isolador de porcelana.
    for j in range(7):
        x=307+4*j
        beam(p(x,156,185),p(x+4,155,185),18-j*.94,ferro if j%2 else prata,17)
    for d in [-1,0,1]:
        fita([(334,154+d*8,199),(344,154+d*16,201),(354,151+d*20,204),(359,154+d*22,207)],2.44,bronze)
        ball(*p(359,154+d*22,208),3.15,1.84,3.01,mel,11,6)


def despensa():
    inicio(54)
    quad(*[p(x,y,-11) for x,y in [(-3,-3),(643,-3),(643,643),(-3,643)]],0x161625)
    tabuas()
    parede(-1)
    parede(1)
    janela()
    estante()
    salvar("mansao12",640,640)


if __name__=='__main__':
    despensa()
