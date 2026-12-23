"""OMOC07 • Sala das Estrelas. Gerar com python -B pc/brinquedo7.py."""
from brinquedo6 import (p, interp, faixa, placa, blocos, escada, piso, marinho,
    azul, cobalto, ceu, branco, marfim, ouro, mel, coral, verde, menta, lima, rng,
    ball, beam, tri, quad, box, tint, shadow, mix, tau, cos, sin, salvar)


def perspectiva(i,j):
    # H do mapa OMOC07, aplicado também aos centros das saliências.
    z=26.4516012*i-77.1505035*j+6348.38429
    return ((43957.0858*i-1483.16694*j-1375169.12)/z,
            (-4327.16025*i+12620.8841*j+170911.212)/z)


def palco():
    box(190,11,-94,510,430,4,0x101637)
    def cor(i,j):
        if j<41:return azul
        if j>=57:
            if not 44<=i<56:return None
            return mel if 48<=i<52 else verde
        if j<43 or j>=55 or i<36 or i>=64:return verde
        if 40<=i<60 and 47<=j<51:return coral
        return mel
    piso(perspectiva,range(34,66),range(40,67),cor)
    for a,b in [((34,57),(44,57)),((56,57),(66,57)),((44,57),(44,67)),((56,57),(56,67))]:
        def q(t,h):
            x,y=perspectiva(*interp(a,b,t))
            return x,y,h
        for i in range(9):
            placa(q(i/9,-1.3),q((i+1)/9,-1.3),q((i+1)/9,-36),q(i/9,-36),0x197553)


def degraus():
    # Vãos em perspectiva. O recuo corresponde às células 81 a 83.
    for x in (36,46,56):
        a,b=perspectiva(x,41),perspectiva(x+8,41)
        dx=-(x-29)*.89
        dy=75-(x-36)*.63
        at,bt=(a[0]+dx+5,a[1]-dy),(b[0]+dx-5,b[1]-dy)
        quad(p(*at,-32),p(*bt,-32),p(*b,-32),p(*a,-32),0x142148)
        escada(at,bt,-dx,dy,7)
    for i in [34,44,54,64]:
        a,b=perspectiva(i,41),perspectiva(i+2,41)
        k=i-34
        t,h=k*.85+4,76-k*.59
        blocos(p(a[0]-t,a[1]-h,43),p(b[0]-t,b[1]-h,43),p(*b,-2),p(*a,-2),1,7,cobalto)
    blocos(p(-8,-3,32),p(276,-49,32),p(278,16,43),p(3,60,43),9,5,0x3844a9)
    blocos(p(271,-44,49),p(394,-15,49),p(393,160,1),p(296,81,1),5,9,0x253578)
    blocos(p(-18,-21,60),p(5,-8,60),p(14,134,-2),p(-17,331,-2),2,14,cobalto)
    for a,b in [((296,80),(394,159)),((13,131),(-16,292))]:
        beam(p(*a,-2),p(*b,-2),4,0x354fc1,6)


def estrela(x,y,r,t,c,prof=39):
    def ponto(i):
        a=t+tau*i/10
        d=r*(.46 if i%2 else 1)
        return p(x+cos(a)*d,y+sin(a)*d,prof)
    for i in range(10):
        a,b=ponto(i),ponto(i+1)
        tri(a,b,p(x,y,prof+1.5),tint(c,1.1 if i%2 else .98))
        quad(a,b,(b[0],b[1],b[2]-4),(a[0],a[1],a[2]-4),tint(c,.6))


def noite():
    for x,y,r,c in [(34,11,10,marfim),(84,21,9,0xf8bdde),(117,22,16,mel),
                    (244,9,9,marfim),(300,10,9,menta),(364,4,11,ceu),
                    (308,73,11,0xff8c5d),(368,85,14,0xffc573),(345,98,10,0x59ed92),
                    (2,119,12,mel)]:
        estrela(x,y,r,x*.23,c,37 if x>300 else 46)
    for j in range(3):
        a=p(124,21+j,47)
        for i in range(11):
            b=p(130+(i+1)*7.25,19-2.31*i+.058*i*i+j*(1+i*.45),47)
            beam(a,b,2-j*.13,0xffe25e,7)
            a=b
    # Lua de brinquedo feita de dois arcos unidos por facetas douradas.
    def q(i,r):
        a=i/28*3.93-.98
        x=328+cos(a)*24+6*sin(a)
        y=27+sin(a)*34
        k=sin(i/28*3.14159)
        return p(x-k*r*13.7,y-k*r*17,41-r*1.3)
    for i in range(28):
        quad(q(i,0),q(i+1,0),q(i+1,1),q(i,1),mel)
        beam(q(i,.03),q(i+1,.03),1.1,marfim,6)


def sino():
    # Sino suspenso em viés. A borda baixa não cobre o treinador no vão.
    for i in range(8):
        a,b=i*4,(i+1)*4
        beam(p(173+a*.7,24+a,46),p(173+b*.7,24+b,46),1.3,
             ouro if i%2 else marinho,7)
    def v(angulo,r,t,voz=0):
        a=r*cos(angulo)
        b=r*sin(angulo)
        y=53+t-.36*a+.37*b
        return p(193+t*.38+a,y,max(5-.059*t,76-.753*y)+.094*b+voz*.24)
    def volta(r,t):
        return [v(i*tau/32,r,t) for i in range(32)]
    ant=None
    for r,t,c in [(0,0,azul),(8,1,azul),(14,6,0x2187bc),(16,12,azul),
                  (16,13,verde),(17,16,lima),(17,18,0x982530),(18,28,coral),
                  (21,35,coral),(25,37,ouro),(28,42,mel),(29,44,marinho),
                  (27,46,ouro),(21,45,0xbe5820),(0,44,0x462344)]:
        aro=volta(r,t)
        if ant:faixa(ant,aro,c)
        ant=aro
    for j in range(8):
        a=tau*j/8
        ball(*v(a,26,40,2),1.92,1,2,coral if j%2==0 else menta)
    for r,z,c in [(5.34,19,ouro),(4.15,21,marinho),(2,24,ceu)]:
        ball(*p(195,82,z),r,r*.45,r,c,16,8)
    ball(*p(191,53,42),3,2,3.6,mel)
    shadow(214,149,1.4,43,16,.28)


if __name__=="__main__":
    rng.seed(150)
    palco()
    degraus()
    noite()
    sino()
    salvar("brinquedo7",384,256)
