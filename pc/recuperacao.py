"""ROOM11 • área 206, quarto de recuperação na Vila dos Arquivos.
Gerar diretamente com python -B pc/recuperacao.py. A grade, os três pontos
de aparição e a saída ao sul pertencem ao MAP original.
"""
from math import sin,cos,tau
from random import Random
from loja2 import scene,salvar,mix
from scene import box,beam,cylinder,ring,ball,tri,quad,tint,shadow

rng=Random(20611)
u,pick=rng.uniform,rng.choice
noite=0x161828
fumo=0x2f3645
aco=0x567180
prata=0xc2d1c9
vidro=0x64dcca
marfim=0xffefca
papel=0xf6dca9
luz=0xffda79
sol=0xfca737
cobre=0xbc5928
vinho=0x65262b
vermelho=0xd73532
mel=0xd98e4d
pinho=0xad5d2d
cedro=0x783a26
cafe=0x462636
azul=0x26487b
menta=0x349578


def lateral(a,b,r,c):
    beam(a,b,r,c,8)
    ball(*a,r,r*.57,r,c,7,4)


def tubo(pts,r,c):
    for a,b in zip(pts,pts[1:]):lateral(a,b,r,c)


def placa(p,x,y,w,h,z,c):
    quad(p(x,y,z),p(x+w,y,z),p(x+w,y+h,z),p(x,y+h,z),c)


def roda(p,x,y,w,h,z,c,n=18):
    def a(i):
        return p(x+w*cos(i*tau/n),y+h*sin(i*tau/n),z)
    for j in range(n):tri(p(x,y,z),a(j),a(j+1),c)


def tabua(pts,z,h,c):
    base=[(x,y,z)for x,y in pts]
    topo=[(x,y,z+h)for x,y in pts]
    for j in range(len(pts)):
        quad(base[j-1],base[j],topo[j],topo[j-1],tint(c,.86))
    quad(*topo,c)


def bilinear(pts):
    def p(x,y,z):
        s=(1-x)*(1-y),x*(1-y),x*y,y*(1-x)
        return (*[sum(q[j]*w for q,w in zip(pts,s))for j in (0,1)],z)
    return p


def piso():
    # Lâminas de madeira clara paralelas à parede e à linha de fuga da porta.
    box(192,128,-5,415,284,6,0x191528)
    def p(x,y,z):
        return x,y-x*(.058+.00084*y),z
    placa(p,1,71,406,235,-.18,0x996239)
    y=73
    for i in range(13):
        d=10+.96*i
        x=-u(0,100)
        while x<384:
            w=u(90,152)
            c=tint(pick([0xe8ad65,0xe3ad70,0xdfa764,0xeab26d]),1.-.08*(i/12)**2)
            placa(p,x,y,w-.35,d-.34,0,c)
            placa(p,x,y+.1,w-.42,.52,.05,tint(c,1.12))
            for j in range(21):
                h=u(.8,d-.65)
                a=u(.4,w-19)
                tri(p(x+a,y+h,.07),p(x+a+u(4,18),y+h,.07),p(x+a+u(2,5),y+h+u(.1,.42),.07),
                    tint(c,pick([1.08,.91,.96,1.1])))
            for k in [2,d-2]:roda(p,x+1.8,y+k,.43,.26,.08,0x875237,7)
            x+=w
        y+=d
    # Canto escuro em primeiro plano e remate do rodapé de papelão ondulado.
    quad((195,220,.2),(400,174,.2),(400,270,.2),(213,270,.2),0x100e1a)
    def borda(x,y,z):return 195+x+.33*y,220-.224*x+y,z
    placa(borda,-1,-6,205,9,.35,cedro)
    placa(borda,-1,-5.5,205,6,.4,mel)
    for i in range(26):
        x=i*8.
        tri(borda(x,-5,.44),borda(x+7.4,-5,.44),borda(x+4,.3,.44),cafe)
    placa(borda,-2,-7,206,1.2,.48,luz)
    # A faixa de saída começa abaixo do primeiro ponto do treinador.
    for a,b,c in ((244,2,cedro),(246,2,sol),(249,1.3,cedro)):
        tabua([(29,a+12),(185,a-16),(188,a-16+b),(29,a+12+b)],.1,.19,c)
    shadow(84,101,.5,78,12,.33)


def parede():
    def costas(x,z,d=0):return x,81-.025*x+d,z
    def direita(x,z,d=0):return x,75+.43*(x-240)+d,z
    for p,a,b in [(costas,-10,241),(direita,240,410)]:
        for i in range(12):
            x=a+(b-a)*i/12
            w=(b-a)/12
            placa(p,x,0,w,132,0,tint(0xdd9a55,u(.95,1.04)))
            for k in range(17):
                j=x+u(0,w-4)
                z=u(8,95)
                tri(p(j,z,.14),p(j+u(1,4),z,.14),p(j+1.7,z+u(.2,1.3),.14),
                    pick([0xe8ad63,0xc78447,0xd08746]))
        for z,r,c in [(4,3.2,cedro),(8,1.15,mel),(94,6.3,fumo),(90,1.6,aco),(96,1.1,cobre)]:
            beam(p(a,z,1),p(b,z,1),r,c,8)
        for i in range(10):
            ball(*p(a+(b-a)*(i+.5)/10,94,5),1.27,.81,1.25,prata,8,5)
    # Pilares, reforços em Y e parede de corte à esquerda.
    quad((-1,-1,0),(16,83,0),(18,270,0),(-1,270,0),0x845237)
    for x in [17,242,391]:
        y=81-.025*x if x<260 else 140
        beam((x,y,0),(x,y,147),4.5,aco,8)
        for z in (1,67,96):
            cylinder(x,y,z,5.6,5,fumo,8)
            cylinder(x,y,z+4,5.6,1,sol,8)
            ball(x,y+3,z+2,1,.81,1,prata,7,5)
        for s in (-1,1):
            beam((x,y,68),(x+21*s,y+(.4 if x>230 and s>0 else -.08)*21*s,93),2.4,aco)
    quad((17,80,.3),(18,283,.3),(27,297,46),(4,80,46),0xb56a3d)
    quad((4,80,46),(27,297,46),(-8,297,46),(-8,80,46),cedro)
    beam((4,80,46),(27,297,46),2.4,fumo)
    beam((17,80,3),(18,283,3),2.1,pinho)
    beam((4,80,46),(16,82,74),2.4,fumo)
    # Marcação do cartão da caixa que serve de cabeceira.
    glifos={'M':(17,27,21,21,17,17,17),'-':(0,0,0,14,0,0,0),
            '9':(14,17,17,15,1,2,12),'8':(14,17,17,14,17,17,14),
            '1':(4,12,4,4,4,4,14),'2':(14,17,1,2,4,8,31),
            '6':(6,8,16,30,17,17,14)}
    for i,s in enumerate('M-981126'):
        for j,f in enumerate(glifos[s]):
            for q in range(5):
                if f & (16>>q):placa(direita,298+11.8*i+q*1.45,24-2.2*j,1.51,2.3,1.9,cafe)
    # Ganchos de roupas e pequenas gavetas no fundo.
    for i in range(4):
        x=67+20*i
        y=81-.025*x
        box(x,y+2,61,19.8,5,13,cedro,-.13)
        box(x,y+5,61,18.6,1.1,11,tint(mel,1-i*.043),-.13)
        beam((x-2,y+6,61),(x+2,y+5.7,61),.87,sol)
        ball(x,y+6,61,1.47,1,1.36,cobre)
    # Prateleira com a lata e o estojo de primeiros socorros.
    box(185,83,74,70,12,2.5,pinho,-.12)
    box(185,89,74,71,1.5,2.8,luz,-.12)
    for x in (155,214):
        beam((x,96-.081*x,57),(x+1,104-.081*x,73),1.42,cedro)
    box(165,86,81,14,7,10,marfim,-.13)
    box(165,86,87,15,8,2,prata,-.13)
    cylinder(183,84,75.5,7,9,vermelho)
    for z in (76,84):ring(183,84,z,7,.51,sol)
    cylinder(183,84,84,6.9,1,prata)
    box(204,81,83,21,10,15,mel,-.12)
    box(204,81,91,22,11,2,cedro,-.12)
    for w,h in [(8,2.7),(2.5,8)]:box(204,86.4,83,w,.8,h,menta)


def calendario():
    def p(x,y,z):
        return 111+x+y*.083,90-.076*x+z,61-y*1.25
    placa(p,-1,-1,41,33,.3,cedro)
    placa(p,0,0,39,31,.7,marfim)
    for i in range(10):placa(p,1,1+i*1.3,37,1.31,.77,mix(0x2b7abc,0x85eef8,i/10))
    roda(p,8,6,4.1,4.1,.91,luz)
    for x,y in [(4,8),(11,9),(29,4),(32,5)]:roda(p,x,y,4.8,.9,1.1,marfim)
    for x,y,c in ((29,4,menta),(17,7,0x225a71),(21,3,vermelho)):
        tri(p(x,y,1.38),p(x+9,14,1.38),p(x-11,14,1.38),c)
    tri(p(21,3,1.46),p(24.7,7.5,1.46),p(17,7.5,1.46),marfim)
    for i in range(7):
        for j in range(3):
            x,y=2.5+i*5,16+j*4.8
            placa(p,x,y,3.6,3.38,1.5,0xe8cf9e)
            placa(p,x+.8,y+.5,1.8,.62,1.6,vermelho if i==0 else azul)
            placa(p,x+1.8,y+.7,.42,1.86,1.6,azul)
    for x in (3,10,17,24,31,37):beam(p(x,-1,2.4),p(x,1.1,2.4),.42,aco)
    for x in (2,36):beam(p(x,-.7,2),p(19,-6.3,2.2),.38,cafe,5)
    ball(*p(19,-6.2,2.8),1.3,.85,1.4,vermelho)


def tapete():
    def p(x,y,z):return 34+x+.39*y,102-.116*x+.9*y,z
    placa(p,0,0,155,20,.23,cedro)
    placa(p,.2,0,154.6,19.4,.31,azul)
    for x in [-3,155]:
        for j in range(17):
            placa(p,x,1+j*1.07,3,.53,.32,pick([papel,sol,azul]))
    for i in range(4):
        x=i*38.6+1.1
        placa(p,x,1,36.5,17.8,.38,sol)
        placa(p,x+.6,1.6,35.3,16.6,.42,0xffda83)
        placa(p,x+1.5,2.2,33.6,15.4,.45,azul)
        placa(p,x+2,2.6,32.6,14.6,.48,0xebbd70)
        for j in range(14):
            placa(p,x+2,2.8+j*1.07,32.6,.13,.49,0xffdc8b)
        # Motivos tecidos. Infinito, cogumelo, gota e pegada.
        a=x+18
        if i==0:
            for y in (7.5,12.4):
                roda(p,a,y,5.9,3.34,.55,azul)
                roda(p,a,y,2.96,1.49,.61,0xebbd70)
            placa(p,a-9,4,18,1,.68,azul)
        if i==1:
            roda(p,a,12.7,11,2.95,.59,azul)
            placa(p,a-2,7,4,6.8,.65,azul)
            roda(p,a-2,6.07,5.9,2.3,.59,azul)
        if i==2:
            roda(p,a,12,10.34,3.72,.55,azul)
            tri(p(a-4,3,.62),p(a-4,11,.62),p(a+6,11,.62),azul)
            roda(p,a+4,11,1.55,.85,.69,marfim)
        if i==3:
            roda(p,a,12.4,8,3.9,.56,azul)
            for j in range(3):roda(p,a-6+6*j,5.9+abs(j-1),2.59,2.24,.55,azul)
    # Recipiente esmaltado ao lado do calendário.
    x,y=42,96
    shadow(x,y,.74,16,7,.4)
    cylinder(x,y,0,10,26,azul,18)
    for z,c,h in [(1,fumo,2),(11,sol,3),(15,prata,10),(24,fumo,2)]:
        cylinder(x,y,z,10.5,h,c,18)
        ring(x,y,z+h,10.4,.53,prata if z==24 else noite)
    cylinder(x,y,26,9,.54,aco,18)
    cylinder(x-4,y,26.5,2.8,1.7,mel,12)


def aparelho():
    # Cabo da TV até a tomada e brinquedos em cima do gabinete.
    shadow(195,90,.75,32,8,.55)
    tubo([(212,89,10),(218,89,3),(225,85,3),(234,83,4.8),
          (243,84,4.2),(252,90,3),(256,90,12)],1.4,fumo)
    box(256,86,12,7,7,8,aco,.5)
    box(256,90,12,4,3,5,fumo,.5)
    for x in (177,205):
        cylinder(x,90,0,3,6,fumo,8,top=2)
    # Caixa da TV com chanfros, tela curva e grades de ventilação.
    def p(x,y,z):
        return 171+x-.86*z,89+.123*x+z,5+y
    def moldura(l,b,w,h,t,r):
        return [p(l+x,b+y,t) for x,y in [(r,0),(w-r,0),(w,r),(w,h-r),
                                     (w-r,h),(r,h),(0,h-r),(0,r)]]
    def painel(l,b,w,h,t,r,c):
        q=moldura(l,b,w,h,t,r)
        for j in range(1,7):tri(q[0],q[j],q[j+1],c)
        return q
    def lado(q,v,c):
        for j in range(8):quad(q[j-1],q[j],v[j],v[j-1],c)
    q=moldura(2,1,36,37,-12,2)
    for a,b,w,h,t,r,c in [(0,0,40,39,-9,2.7,vinho),(0,0,40,39,-.6,2.7,vermelho),
                          (.9,.9,38.2,37.2,.5,2.5,0xe9503a),(1.6,1.6,36.8,35.8,.84,2,vinho)]:
        v=painel(a,b,w,h,t,r,c)
        lado(q,v,c)
        q=v
    painel(1.8,1.8,36.4,35.3,1.1,2,mel)
    painel(2.7,2.7,27.9,33.4,1.42,4,cafe)
    painel(3.1,3.4,27.1,32.5,1.68,4.8,prata)
    painel(3.8,4.4,25.7,30.4,1.91,4.8,fumo)
    painel(4.5,5.3,24.3,28.5,2.19,5,0x436572)
    painel(5.8,9.4,22,23,2.4,5,0x628f9b)
    for k in range(12):
        placa(p,7.5,10+k*1.66,18.4,.26,2.6,0x547987)
    for x,w in ((8,4.4),(14,1.5)):
        quad(p(x,29,2.84),p(x+w,29,2.84),p(x+w-2,21,2.84),p(x-2,21,2.84),0x97b5b0)
    for y in (8,20,30):
        a,b,c=p(34.3,y,1.4)
        beam((a,b,c),(a,b+2,c),3.22,fumo,14)
        beam((a,b+2,c),(a,b+2.4,c),2.52,aco,12)
        beam((a-1,b+2.6,c-1),(a+1,b+2.8,c+1),.36,prata,5)
    for j in range(7):beam(p(32,13+j*.49,1.5),p(37,13+j*.49,1.5),.145,cafe,4)
    ball(*p(28,2.3,2.7),.75,.51,.75,vidro)
    for j in range(6):
        beam(p(40.2,7+j*3.9,-7.1),p(40.2,7+j*3.9,-2.3),.57,vinho)
    for x,y,h in [(184,84,6),(202,87,3.4)]:
        ball(x,y,44+h*.45,3,2.2,h*.68,menta)
        ball(x,y,45+h,3.15,2,2.66,0x73bd60)
        for i in (-1,1):
            ball(x+3*i,y,44+h*.5,1,1,1.5,0x73bd60)
            ball(x+1.38*i,y+1.6,45.6+h,.83,.51,.87,marfim)
            ball(x+1.38*i,y+1.94,45.7+h,.44,.35,.49,noite)
        cylinder(x,y,47+h,1.7,2.9,vermelho,8,top=.4)


def pendentes():
    for x,y,h,cor in [(258,91,51,prata),(274,99,50,vermelho),(291,106,46,0xdd3882)]:
        # Alça com elos alternados e presilha sobre a carcaça.
        for i in range(6):
            z=h+18+i*7
            if z>97:break
            w=1.8 if i%2 else .62
            def q(j):
                return x+i*.78+w*cos(j*tau/10),y-1+i*.11,z+4.25*sin(j*tau/10)
            for j in range(10):beam(q(j),q(j+1),.49,fumo,5)
            if i%2:beam(q(3),q(4),.47,prata)
        cylinder(x,y,h+13,2.1,4,sol,8)
        box(x,y,h,13,7,29,tint(cor,.81),-.11)
        box(x,y+2,h,12.6,6,28,cor,-.11)
        box(x,y+5,h-3,9,1.1,17,cafe,-.11)
        box(x,y+5.8,h-3,7,.9,14,azul,-.11)
        box(x,y+6.5,h-3,5.5,.7,9,vidro,-.11)
        box(x-1,y+7,h-1,1.4,.34,5,marfim)
        for dx in (-3,3):ball(x+dx,y+5,h+10,1,.82,1,sol)
        for dx in (-4,4):beam((x+dx,y+5,h-14),(x+dx,y+5,h-11),.8,marfim)


def cama():
    # Estrado de papelão na diagonal. A parte alta recua para liberar
    # a faixa andável ao lado da cama, inclusive no ponto (288,117).
    pts=[(259,151),(335,135),(393,160),(304,182)]
    p=bilinear(pts)
    shadow(316,168,.52,59,17,.42)
    tabua(pts,0,6,cedro)
    tabua(pts,6,6,pinho)
    for z,c,r in [(4,sol,.81),(8,papel,.7),(12,mel,1.15)]:
        for a,b in [((0,0),(0,1)),((0,1),(1,1)),((0,0),(1,0))]:
            beam(p(*a,z),p(*b,z),r,c)
    # Colchão espesso com feixes de palha, trançados e laços de fita.
    tabua(pts,12,3.4,mel)
    for j in range(42):
        for i in range(7):
            a=i/7+u(-.016,.006)
            b=(i+1)/7+u(-.005,.017)
            y=(j+.5)/42
            cor=pick((0xe7ac50,0xfabe5d,0xd38633,0xe8a039,0xf4c058))
            z=u(15.3,16.1)
            beam(p(a,y,z),p(b,y+u(-.017,.017),z),1.16,cor,6)
            beam(p(a,y,z+.95),p(b-.03,y+u(-.017,.017),z+.94),.25,luz,4)
    for k in range(285):
        x,y=u(.04,.94),u(.03,.98)
        a=p(x,y,17)
        b=p(x+u(.02,.1),y+u(-.056,.056),17.76)
        tri(a,b,(a[0]+.37,a[1]+.81,17.1),pick((luz,papel,mel,0xd08333)))
    for f in (0,.97):
        tubo([p(j/16,f+.006*sin(j*1.7),17)for j in range(17)],.59,cedro)
    # Laterais onduladas duplas, miolo visível entre as folhas superiores.
    for s in (0,1):
        def q(t,k,z):return p(t,s+k*(1 if s else -1),z)
        def topo(x):
            return 20+3*sin(x*tau*.5)+s*(23+7*sin(x*tau*.5))
        for i in range(30):
            a,b=i/30,(i+1)/30
            for k,c in ((0,cedro),(.04,mel),(.08,pinho),(.12,cobre)):
                t,v=topo(a),topo(b)
                if not s:
                    t-=6*(1-a)
                    v-=6*(1-b)
                quad(q(a,k,0),q(b,k,0),q(b,k,v),q(a,k,t),c)
                beam(q(a,k,t),q(b,k,v),.54,luz)
                if k<.1:
                    m=(a+b)*.5
                    tri(q(a,k,t-.48),q(m,k+.04,(t+v)*.5-.48),q(b,k,v-.48),cafe)
                if s and k>.1:
                    for z in (14,t-4):beam(q(a,k+.01,z),q(b,k+.01,z+v-t),.4,mel)
                    if i%5==0:beam(q(a,k+.01,3),q(a,k+.01,t-1),.78,cedro)
    # Duas chapas e as cabeças dos rebites na peseira.
    for x in (.08,.90):
        for z in (7,35):
            ball(*p(x,1.15,z),1.35,.91,1.4,sol)
    # Travesseiro e debrum, fora da zona de aproximação.
    ball(328,143,19,18,8,4.45,marfim,18,8)
    for i in range(26):
        def t(k):return 328+17.6*cos(k*tau/26),143+7.9*sin(k*tau/26),19
        beam(t(i),t(i+1),.48,0xd89d68,5)


def mesa():
    pts=[(204,180),(242,173),(264,193),(221,202)]
    p=bilinear(pts)
    shadow(233,192,.53,35,12,.48)
    for i,j in ((.08,.09),(.91,.09),(.08,.93),(.91,.93)):
        cylinder(*p(i,j,0),2.72,11,cedro,8)
        cylinder(*p(i,j,1),3,1,sol,8)
    tabua(pts,8,1.5,cafe)
    tabua(pts,9.5,3,mel)
    for y in (.18,.46,.72):
        beam(p(.02,y,12.55),p(.98,y,12.55),.28,pinho,4)
    for i,j in ((.1,.13),(.92,.13),(.08,.87),(.91,.87)):
        cylinder(*p(i,j,12.45),3.04,1.28,fumo,10)
        cylinder(*p(i,j,13.7),2.17,.31,aco,10)
    # Ossinhos, caneca de chá e pote de remédio com rótulo.
    for a,b in [((213,181,14),(226,188,14)),((245,180,14),(239,188,14))]:
        beam(a,b,1,marfim)
        for pt in [a,b]:
            for i in [-1,1]:ball(pt[0]+.54*i,pt[1]-.55*i,pt[2],1.31,.81,1.28,papel)
    shadow(235,186,12.68,11,4,.37)
    x,y=229,182
    cylinder(x,y,12.6,3.41,5.9,marfim,14)
    cylinder(x,y,18.5,2.95,.15,cafe,14)
    ring(x,y,16,3.4,.41,azul,14)
    for i in range(11):
        def q(k):return x-3-2.42*sin(k*tau/22),y,15.5+1.71*cos(k*tau/22)
        beam(q(i),q(i+1),.47,marfim,5)
    shadow(247,190,12.68,8,5,.48)
    x,y=243,189
    cylinder(x,y,12.5,4.71,7.2,vinho,14)
    cylinder(x,y,14.5,4.88,4.5,marfim,14)
    cylinder(x,y,19.7,4.71,2.31,cobre,14,top=3)
    cylinder(x,y,22,3.64,1.91,sol,14)
    for w,h in [(1,3.6),(3,1.2)]:box(x,y+2.96,16.6,w,.56,h,vermelho)


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(20611)
    piso()
    parede()
    calendario()
    tapete()
    aparelho()
    pendentes()
    cama()
    mesa()
    salvar("recuperacao",384,256)


if __name__=="__main__":
    montar()

