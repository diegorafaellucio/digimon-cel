"""SAIB03, laboratório subterrâneo. Gerar com python -B pc/lab3.py.

O perímetro emaranhado fica atrás da plataforma, com espaço para a
silhueta de SkullGreymon mesmo junto ao bordo norte. O parapeito a
sudeste respeita a travessia 51 da câmara.
"""
from canion2 import (inicio,salvar,p,entre,mix,tri,quad,beam,ball,box,cylinder,
                     shadow,tint,sin,cos,hypot,tau,pi,ceil,u,pick)
from fabrica11 import duto

noite,ferro,aco,zinco=0x181a27,0x29394c,0x536273,0xa1aeab
azul,petroleo,vidro,neon=0x335f7a,0x24545b,0x67b888,0x98fd99
mel,amarelo,cobre=0xf3b45b,0xd68634,0x7e4a30
ameixa,ocre,carne,coral=0x572738,0xa3643e,0xba7054,0xd66959
verde,musgo,marfim=0x60764c,0x7c9956,0xffecbf


def cordao(pts,r,c,aletas=False):
    # Mangote flexível com segmentos cilíndricos e anéis de latão.
    for j,(a,b) in enumerate(zip(pts,pts[1:])):
        k=ceil(hypot(b[0]-a[0],b[1]-a[1])/(1.33*r if aletas else 25))
        for i in range(k):
            def q(t):return p(*entre(a,b,(i+t)/k))
            if aletas:
                beam(q(-.016),q(1.015),r*1.04,tint(c,.91),14,.84*r)
                beam(q(.01),q(.23),r*1.12,tint(c,1.21),16,1.026*r)
                beam(q(.76),q(.86),.96*r,tint(c,.69),16)
            else:
                beam(q(-.012),q(1.023),r,c,9)
        if j:
            ball(*p(*a),r,r*.6,r,c,14,9)
    if aletas:
        a=pts[0]
        for i in range(3):
            beam(p(*entre(a,pts[1],.113*i)),p(*entre(a,pts[1],.113*i+.1)),r*1.24,(ferro,amarelo,zinco)[i],18)


def verruga(x,y,z,r,c,n=16):
    # Rosetas facetadas, com nódulos em grupinhos e linhas de junção.
    co=tint(c,u(.81,1.09))
    ball(*p(x,y,z),r,r*.58,r*.91,co,17,10)
    for j in range(n):
        a=tau*j/n
        w=u(.21,.46)*r
        d=r*u(.71,.98)
        v=p(x+d*cos(a),y+d*sin(a)*.77,z+u(.12,.36)*r)
        cor=mix(co,ameixa if j%3 else marfim,u(.05,.27))
        ball(*v,w,.6*w,w*.97,cor,8,4)
    for j in range(6):
        a=tau*j/6+.37
        l=r*u(.11,.28)
        ball(*p(x+.45*r*cos(a),y+.42*r*sin(a),z+.92*r),l,l*.6,l,tint(c,1.23),8,4)
    ball(*p(x,y,z+r*1.11),r*.29,.17*r,.29*r,ameixa,12,6)
    ball(*p(x-.09*r,y-.091*r,z+r*1.36),r*.073,r*.041,r*.068,mel,10,7)


def membrana(pts,z,c):
    # Película nervurada. Lacunas entre as lâminas em vez de uma superfície
    # opaca sobre o equipamento.
    x=sum(t[0] for t in pts)/len(pts)
    y=sum(t[1] for t in pts)/len(pts)
    for i,(a,b) in enumerate(pts):
        j,k=pts[i-1]
        u=p(a,b,z+3)
        beam(u,p(x,y,z),.66,c,6)
        for m in range(3):
            t=.12+m*.17
            v=entre(u,p(x,y,z),t+.06)
            w=entre(p(j,k,z+1),p(x,y,z),t+.06)
            beam(v,w,.36,c,4)
        tri(p(x,y,z),u,entre(p(j,k,z+1),u,.92),tint(c,.87))


def tanque():
    # Painel inundado de luz verde. Tudo fica atrás do plano superior
    # dos atores, inclusive os tubos grossos que cruzam a parede.
    quad(*[p(x,y,-699) for x,y in [(-23,-21),(920,-21),(920,396),(-23,396)]],noite)
    for i in range(-1,33):
        for j in range(13):
            a,b=i*29,j*19-11
            k=max(0,1-hypot((a-456)/357,(b-127)/193))
            c=tint(mix(0x382834,0x699758,k),u(.83,1.07))
            quad(p(a,b,-585),p(a+29,b,-585),p(a+29,b+19,-585),p(a,b+19,-585),c)
    for j in range(4):
        x=36+141*j
        for i in range(2):duto([(x+i*8,222,-525),(x+i*8,-15,-312)],3.6,zinco)
    for a,b,w,h,c in [(366,36,27,49,ferro),(378,44,17,37,noite),
                      (274,46,63,62,ferro),(284,61,43,36,petroleo),(227,32,25,105,zinco)]:
        box(*p(a,b,-436),w,5,h,c)
    for j in range(15):
        c=mix(0x225552,0x75c576,.61+.36*sin(j*.84))
        quad(p(351+8*j,69,-391),p(359+8*j,69,-391),p(359+8*j,174,-391),p(351+8*j,174,-391),c)
    for x in [354,371,417,453,467]:
        beam(p(x,65,-355),p(x+4,171,-355),1.7,zinco,8)
    for j in range(5):
        beam(p(433,72+j*19,-352),p(433,86+j*19,-352),1.83,neon,7)
    verruga(401,119,-354,14,musgo,12)
    for i in range(55):
        a,b=u(379,474),u(83,162)
        w=u(.27,1.72)
        ball(*p(a,b,-338),w,.57*w,w,neon,8,4)
    # A colonização toma a metade leste. Os tons de âmbar e malva
    # da borda ajudam a separar a silhueta clara de SkullGreymon.
    for j in range(51):
        a,b=u(484,898),u(-12,162)
        z=-411+.75*b+u(-21,21)
        c=mix(musgo,carne,.39+.39*cos(a*.11+b*.043))
        verruga(a,b,z,u(16,38),c,11)
    for j in range(12):
        a=526+29*j
        verruga(a,147+8*cos(j*.51),-229,u(12,22),0x805144,9)
    for a,b,r in [(6,86,48),(86,19,37),(179,133,31),(149,167,23),(57,154,36),
                  (270,128,32),(310,142,32),(343,161,26),(224,174,21),(37,184,21)]:
        verruga(a,b,-221,r,pick([coral,carne,0xaa724f]),14)
    for j in range(7):
        verruga(11+j*31,205-2.8*j,-164,u(7,19),0x8c4838,8)
    caminhos=[
        ([(-17,-37,-174),(55,3,-187),(71,32,-197),(102,49,-178),(119,32,-157)],17,ocre),
        ([(169,-14,-191),(241,41,-175),(289,49,-163),(364,9,-138),(435,-15,-101)],24,verde),
        ([(384,-16,-119),(476,8,-126),(552,53,-151),(622,71,-179),(701,119,-191)],23,0x758272),
        ([(534,-23,-164),(578,17,-147),(673,48,-148),(737,-44,-137)],23,0x8e994e),
        ([(744,-27,-164),(777,19,-182),(843,49,-207),(912,85,-217)],19,0x7c8d54),
        ([(316,50,-258),(327,97,-213),(344,136,-146)],14,cobre)
    ]
    for pts,r,c in caminhos:cordao(pts,r,c,True)
    for j in (0,1):
        cordao([(64+j*8,-14,-167),(45+j*8,37,-160),(46+j*8,77,-139),
                (68+j*8,130,-144),(96+j*8,185,-136)],6.7,carne if j else cobre)
    for pts in [[(10,11),(181,102),(141,151),(6,84)],[(73,19),(247,3),(169,128),(115,76)],
                [(202,63),(279,45),(332,119),(188,164)],[(788,112),(917,36),(889,137),(824,172)]]:
        membrana(pts,-83,0xbda990)


def plataforma():
    # Chapas com circuitos da mesa cirúrgica, ocluindo só a base
    # das estruturas do fundo. A fita 51 atravessa o setor iluminado.
    contorno=[(-25,238),(149,207),(286,189),(418,173),(507,157),
              (727,152),(851,162),(888,201),(845,244),(676,290),
              (650,325),(564,373),(465,406),(-25,416)]
    for j in range(len(contorno)):
        a,b=contorno[j-1],contorno[j]
        quad((*a,-6),(*b,-6),(*b,-62),(*a,-62),ferro)
        tri((*a,-3),(*b,-3),(454,241,-3),0x364255)
        beam((*a,-2),(*b,-2),2.03,aco)
    def chao(a,b,z=0):return p(104+122*a+84*b,228-17*a+32*b,z)
    for i in range(-6,8):
        for j in range(-1,6):
            def v(a,b,z=0):return chao(i+a,j+b,z)
            x,y,_=v(.5,.5)
            if y<160 or x>900 or (y>300 and x>685):continue
            c=tint(mix(0x3a4450,0x739392,.28+.41*sin(.007*x+.019*y)+.19*cos(.073*y)),u(.83,1.06))
            if 325<x<494:c=mix(c,zinco,.24)
            quad(v(0,0,0),v(1,0,0),v(1,1,0),v(0,1,0),c)
            for a in (0,1):
                def q(t,k,z):return v(k if a else t,t if a else k,z)
                quad(q(0,0,.09),q(1,0,.09),q(1,.028,.09),q(0,.028,.09),ferro)
                quad(q(0,.028,.1),q(1,.028,.1),q(1,.043,.1),q(0,.043,.1),tint(c,1.21))
            for a,b in [(.08,.11),(.92,.11),(.08,.89),(.92,.89)]:
                cylinder(*v(a,b,.2),1.51,.32,ferro,7)
                cylinder(*v(a,b,.52),.9,.27,zinco,6)
            for k in range(71):
                a,b=u(.07,.83),u(.06,.89)
                tri(v(a,b,.12),v(a+.07,b-.02,.12),v(a+.03,b+.032,.12),tint(c,u(.86,1.17)))
    for x,y,s in [(144,276,1),(541,191,.77)]:
        for r,c,z in [(46,noite,1.1),(43,zinco,1.3),(39,ferro,1.45),(32,noite,1.53)]:
            def w(a,d,t):return p(x+d*s*cos(a),y+d*.422*s*sin(a),t)
            for j in range(32):
                tri(w(j*tau/32,r,z),w((j+1)*tau/32,r,z),p(x,y,z),c)
        for j in range(6):
            a=j*tau/6
            quad(w(a,4,1.72),w(a+.41,35,1.72),w(a+1.02,35,1.72),w(a+.51,4,1.72),aco)
        for j in range(5):
            a=j*tau/5
            beam(w(a,0,2.61),w(a,38,2.61),1.4,ferro,6)
        cylinder(x,y,2.5,5,1.7,zinco,8)
    # Ranhuras de manutenção na borda frontal, retículas e lascas.
    def q(a,b,z):return p(222+296*a+69*b,301-52*a+31*b,z)
    for d,z,c in [(0,.66,zinco),(.05,.78,ferro),(.11,.92,noite)]:
        quad(q(d,d,z),q(1-d,d,z),q(1-d,1-d,z),q(d,1-d,z),c)
    for j in range(16):
        a=.119+.048*j
        quad(q(a,.13,1.01),q(a+.029,.13,1.01),q(a+.029,.86,1.01),q(a,.86,1.01),aco)
        quad(q(a,.13,1.12),q(a+.029,.13,1.12),q(a+.029,.19,1.12),q(a,.19,1.12),zinco)
    # Luz dos biorreatores e reflexos ao redor do alçapão.
    for j in range(5):
        x,y=355+27*j,342-j*4.21
        for m,r,c in [(1,6,ferro),(1.47,4,petroleo),(1.9,2,neon)]:
            cylinder(x,y,m,r,.39,c,13)
        beam(p(x+7,y,1.18),p(x+19,y-1.6,1.18),.84,zinco)
    for j in range(3):
        y=291+j*5
        beam(p(11,y,.88),p(96,y-8,.88),.82,ferro,6)
        beam(p(47,y-3,1.07),p(91,y-7,1.07),.4,vidro,5)
    for j in range(4):
        x=258+52*j
        duto([(x,236,.69),(x+47,229,.69),(x+66,236,.69),(x+101,231,.69)],.89,petroleo,False)
    for j in range(13):
        a,b=j/13,(j+1)/13
        def t(k,r,z):return p(432+k*276+r,181+68*k-r*.21,z)
        quad(t(a,0,.82),t(b,0,.82),t(b,11,.82),t(a,11,.82),zinco)
        quad(t(a,2,.95),t(b,2,.95),t(b,9,.95),t(a,9,.95),amarelo if j%2==0 else ferro)


def garras():
    # Junta orgânica na lateral, três segmentos de marfim sobre o suporte.
    for i in range(8):
        verruga(664+i*39,365-10*i,38,u(21,44),carne,10)
    for i in range(6):
        verruga(743+i*36,300-16*i,28,u(19,31),ocre,11)
    for i in range(4):
        verruga(901-i*9,223-i*17,23,22,carne,13)
    cordao([(736,383,13),(779,311,34),(797,282,39),(836,260,54),(914,241,62)],24,verde,True)
    for i in range(3):
        a=758+34*i
        for j in range(15):
            def v(k):
                t=k/15
                return p(a-37+129*t,321-i*32-58*sin(pi*t)+t*29,54+66*sin(pi*t))
            beam(v(j),v(j+1),12*(1-j/15)+1.14,mix(0x918f62,marfim,j/15),13,12*(1-(j+1)/15)+1.07)
        ball(*v(0),15,9,15,cobre,15,8)
    for x,y in [(799,258),(705,375),(864,201),(823,229)]:
        shadow(x,y,.32,54,31,.36)
    for j in range(12):
        x=873+j*4
        box(*p(x,101+2*j,59),6,4,275,tint(zinco,1-.054*j))
    for j in range(6):beam(p(873,17+j*38,82),p(910,27+j*38,82),2.32,ferro,7)
    for pts in [[(745,283),(806,257),(898,178),(883,300)],[(693,356),(733,304),(787,289),(819,339)]]:
        membrana(pts,51,0xb8b09d)


def laboratorio():
    inicio(221)
    tanque()
    plataforma()
    garras()
    salvar('lab3',896,384)


if __name__=='__main__':
    laboratorio()
