"""OMOC08 • Oficina das Surpresas. Gerar com python -B pc/brinquedo8.py."""
from brinquedo6 import (p, interp, faixa, placa, blocos, piso, pino, marinho,
    azul, cobalto, ceu, branco, marfim, ouro, mel, coral, verde, menta, rng,
    ball, beam, tri, quad, box, tint, shadow, mix, tau, cos, sin, salvar, u)
from scene import cylinder, ring
from math import hypot

gelo=0xb3cbd3
folha=0x8ba4b8
chumbo=0x263452
pneu=0x23283e
carvao=0x151934
laranja=0xea4529
turquesa=0x21e4dd
azulclaro=0x3193b0
aco=0x465e79


def lente(x,y):
    z=7343.43365-84.4162207*y
    return 192+46300*(x-50)/z,(8612.95242*y+168895.921)/z


def sala():
    box(191,63,-79,410,560,2,0x172342)
    def pano(a,b,c,d):
        def v(s,t):
            return interp(interp(a,b,s),interp(d,c,s),t)
        for y in range(10):
            n=round(hypot(a[0]-b[0],a[1]-b[1])/32)
            for x in range(n+1):
                i=max(0,(x-(y%2)*.5)/n)
                j=min(1,(x+1-(y%2)*.5)/n)
                if i>=j:continue
                cor=mix(0xc0d3e1,0xe8eef3,u(.14,.96))
                placa(v(i,y/12),v(j,y/12),v(j,(y+1)/12),v(i,(y+1)/12),cor)
        for y,co in [(10,mel),(11,azul)]:
            placa(v(0,y/12),v(1,y/12),v(1,(y+1)/12),v(0,(y+1)/12),co)
    pano(p(43,-17,74),p(341,-17,74),p(321,116,-3),p(60,116,-3))
    pano(p(-16,16,66),p(45,-17,74),p(61,116,-3),p(-16,243,-7))
    pano(p(339,-17,74),p(399,16,66),p(399,244,-7),p(319,116,-3))
    for x,y in ((98,101),(278,75)):
        beam(p(x,-10,79),p(x,y,38),2.24,tint(folha,.78),5)
    # Três marcas de tinta vermelha na parede direita.
    for j in range(3):
        x,y=342+j*12,53+j*9
        for i in range(3):
            tri(p(x+i*3,y+i*.8,52),p(x+i*3+3,y-3,52),
                p(x+i*3-4,y+27-4*i,34),tint(coral,.83+i*.095))
    for i in (0,1):
        x,y=7+i*25,68+i*5
        placa(p(x-12,y,42),p(x+9,y-13,42),p(x+9,y-1,42),p(x-12,y+14,42),chumbo)
    # Fileiras vazadas em cinza e duas peças azuis sob o brinquedo quebrado.
    def cor(i,j):
        if j<36 and not 36<=i<64:return None
        if j>=62 and not 44<=i<56:return None
        if 60<=j<62 and not 42<=i<58:return None
        if (j<=43 and i<=41) or (54<=j<58 and 56<=i):return cobalto
        return mix(folha,gelo,u(.14,.61))
    piso(lente,range(33,67),range(33,66),cor,True)
    for i,j,f in [(33,60,42),(58,60,67),(42,62,44),(56,62,58)]:
        for x in range(i,f):
            a,b=lente(x,j),lente(x+1,j)
            placa(p(*a,-1.2),p(*b,-1.2),(*b,-18),(*a,-18),0x577290)


def pneu_plano(x,y,z,r):
    # Pneus de borracha empilhados e frisos em chevron.
    cylinder(x,y,z-8,r-2,15,pneu,28)
    ring(x,y,z,r-5,6,pneu,24)
    for i in range(28):
        a=tau*i/28
        def v(f,h):
            return (x+r*cos(a+f),y+.56*r*sin(a+f),z+h)
        for j in [-1,1]:
            beam(v(0,0),v(.067,5*j),.85,chumbo,5)
    ring(x,y,z+6,r-5,1.4,chumbo,24)
    cylinder(x,y,z+7,r-10,.51,carvao,24)


def pneus():
    for j in range(3):
        pneu_plano(128+j*3,107-j*3,8+j*17,30)
    def v(i,r,z):
        a=i*tau/36
        return p(170+r*24*cos(a)+6*sin(a),97+r*28*sin(a),
                 z+32*(1-sin(a))*.5)
    for i in range(36):
        quad(v(i,1,16),v(i+1,1,16),v(i+1,.61,17),v(i,.61,17),pneu)
        quad(v(i,1,16),v(i+1,1,16),v(i+1,1,5),v(i,1,5),chumbo)
        quad(v(i,.61,17),v(i+1,.61,17),v(i+1,.61,4),v(i,.61,4),carvao)
        beam(v(i,.88,17),v(i+1,.88,17),1.32,chumbo,6)
    # Pernas de uma cadeira virada ao lado das rodas.
    for j in [0,1]:
        for i in [0,1]:
            beam(p(193+i*16,94+j*4,26),p(184+i*28,117+j*12,9),1.6,chumbo)
        beam(p(178+j*17,95,23),p(183+j*17,62+j*9,47),1.3,carvao)
    box(*p(199,95,28),37,14,4,azul,-.27)
    shadow(150,128,2,70,19,.52)


def pergunta(coord,c,co):
    # Curva contínua do ponto de interrogação nas duas faces do cubo.
    def f(x,y,h=0):
        a,b,z=coord(x,y)
        return p(a,b,z+h)
    siga=[]
    for i in range(26):
        a=2.36+4.98*i/25
        siga.append((.485+.259*cos(a),.313+.26*sin(a)))
    siga.extend([(.55,.59),(.491,.637),(.491,.674)])
    def disco(x,y,r,k,h):
        for i in range(20):
            def v(n):
                return f(x+r*cos(tau*n/20),y+r*sin(tau*n/20),h)
            tri(f(x,y,h),v(i),v(i+1),k)
    for k,r,h in [(co,.079,.27),(c,.066,.43)]:
        for (x,y),(a,b) in zip(siga,siga[1:]):
            d=hypot(x-a,y-b)
            w,t=(b-y)*r/d,(x-a)*r/d
            quad(f(x-w,y-t,h),f(x+w,y+t,h),f(a+w,b+t,h),f(a-w,b-t,h),k)
        for x,y in siga:
            disco(x,y,r,k,h)
        disco(.49,.848,1.24*r,k,h)
    disco(.461,.819,.022,branco,.51)


def caixa(x,y,w,co,cor,tinta):
    # Na arte do disco os atores podem passar diante dos dois cubos.
    # O relevo da face frontal recua até o piso onde o MAP permite andar.
    lado=1 if x<192 else -1
    def frente(i,j):
        return x+(i-.5)*w*(.99-.09*j),y-w*.80*(1-j),5.42-2.34*j
    def tampa(i,j):
        return x+(i-.5)*w*(.91+.16*j)+lado*(1-j)*4,y-w*(1.2-j*.33),(51-39*j if x>192 else 22-14*j)
    def v(f,i,j):
        return p(*f(i,j))
    placa(v(frente,0,0),v(frente,1,0),v(frente,1,1),v(frente,0,1),co,.024)
    placa(v(tampa,0,0),v(tampa,1,0),v(tampa,1,1),v(tampa,0,1),tint(co,1.25),.024)
    a,b=v(tampa,0,1),v(tampa,1,1)
    placa(a,b,p(b[0]-1,y-.73*w,6.2),p(a[0]+1,y-.73*w,6.2),tint(co,.81))
    pergunta(frente,cor,tinta)
    pergunta(tampa,cor,marfim)
    shadow(x,y,1,w*.64,w*.16,.55)


def brinquedos():
    # Peças de construção soltas no fundo.
    for x,y,z,k in [(62,130,7,1),(88,123,8,1),(336,137,3,-1)]:
        for a in [0,1]:
            for b in [0,1,2]:
                pt=p(x+(a-.5)*11+k*(b-1)*8,y-(b-1)*8+(a-.5)*6,z)
                box(*pt,14,10,12,branco,-.55*k)
                cylinder(pt[0],pt[1],z+5,4,3,gelo,10)
                cylinder(pt[0],pt[1],z+8,2.3,.2,chumbo,10)
    for x,y,d in [(47,253,1),(330,249,-1)]:
        # Dois mecanismos de corda entre rodas e peças plásticas.
        shadow(x,y+4,2,36,17,.62)
        a,b,z=p(x,y,2)
        box(a,b,z,39,19,4,folha,.46*d)
        for r,k in [(13,pneu),(10,chumbo),(4,gelo),(2,ouro)]:
            cylinder(a-d*13,b,z,r,6-r*.27,k,16)
        for j in (0,1):
            beam(p(x-16*d,y-8*j,5),p(x+d*16,y-j*8-12,5),2.74,coral)
        beam(p(x,y,7),p(x-d*4,y-14,10),3,carvao)
        ball(*p(x-d*4,y-14,10),7,5,6,aco,11,6)
    # O arco e a chapa vermelha à direita estão apoiados de lado.
    beam(p(325,236,4),p(349,221,4),8,ouro,6)
    beam(p(346,225,4),p(374,216,4),6.6,coral,5)
    beam(p(370,217,4),p(399,239,4),6,coral,6)
    for k in range(13):
        def v(a):return p(356+16*cos(a),252-18*sin(a),8)
        beam(v(k*tau/24),v((k+1)*tau/24),4,pneu,7)


def letreiro():
    # Letras angulares pintadas no piso da oficina.
    letras={
        'E':[[(1,.04),(.09,0),(0,1),(1,.95)],[(.03,.5),(.8,.49)]],
        'V':[[(0,0),(.4,1),(1,0)]],
        'I':[[(.06,0),(.96,0)],[(.54,.02),(.44,1)],[(.08,1),(.89,1)]],
        'L':[[(.02,.02),(.09,1),(1,.97)]],
        'B':[[(.08,1),(.08,.01),(.54,.0),(.83,.12),(.78,.34),(.5,.47),
              (.86,.55),(.99,.75),(.74,.95),(.05,1)],[(.52,.47),(.1,.49)]],
        'A':[[(0,1),(.4,0),(.58,0),(1,1)],[(.17,.63),(.79,.6)]],
        'R':[[(.06,1),(.08,.04),(.65,.01),(.92,.2),(.73,.45),(.07,.51)],[(.49,.52),(1.01,1)]],
    }
    for palavra,x,y,w,h in [('EVIL',103,194,38,32),('BEAR',69,241,55,52)]:
        for camada,r,z in [(0,9.12,2.19),(1,7.48,2.44),(2,4.49,2.72)]:
            for i,k in enumerate(palavra):
                cor=[marfim,carvao,([0xf93255,0xce2396,0xa948c9,0xf95542] if y<210 else
                    [mel,0xff9c22,0xff9626,mel])[i]][camada]
                def v(a,b):
                    f=i+a*.81
                    return x+w*f+(f-2)*(b-.5)*7,y+h*b+sin(i*6.4+b*2)*3+cos(8*i)*4
                for linha in letras[k]:
                    for a,b in zip(linha,linha[1:]):
                        x1,y1=v(*a)
                        x2,y2=v(*b)
                        t=hypot(x2-x1,y2-y1)
                        dx,dy=(y2-y1)*r/t,(x1-x2)*r/t
                        quad(p(x1+dx,y1+dy,z),p(x1-dx,y1-dy,z),p(x2-dx,y2-dy,z),p(x2+dx,y2+dy,z),cor)
                    for a,b in linha:
                        cylinder(*p(*v(a,b),z),r,.041,cor,9)


if __name__=="__main__":
    rng.seed(151)
    sala()
    pneus()
    brinquedos()
    caixa(134,176,55,azulclaro,coral,marinho)
    caixa(264,183,89,laranja,turquesa,marinho)
    letreiro()
    salvar("brinquedo8",384,384)
