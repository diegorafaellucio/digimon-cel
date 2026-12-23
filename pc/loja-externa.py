"""Loja de ferramentas na praça de File City.

Gerar com python -B pc/loja-externa.py. A fachada ocupa a mesma posição em
TWNB10 a TWNB17. São preservados os dois estados da clínica em TWNB01.
A entrada é a célula 54 da praça de referência, no centro de (216,181).
"""
from math import sin, cos, pi
from pathlib import Path
import struct
import sys

PC=Path(__file__).resolve().parent
MAPAS=PC/'recursos'/'mapas'
sys.path.insert(0,str(PC.parent/'src'/'maps'))
import scene
from scene import ball, beam, box, cylinder, quad, ring, shadow, tint, tri

A=-.223
C,S=cos(A),sin(A)
vermelho=0xb63029
laca=0xda402e
vinho=0x772327
cedro=0x82503b
cobre=0xab532e
bronze=0xce7b37
ouro=0xffc13c
marfim=0xffedbb
ferro=0x364053
marinho=0x1d2839
aco=0x697a89
aluminio=0xc8ccbb
luz=0xffdc6d


def p(u,v,z):
    return 215+u*C-v*S,173+.6*(u*S+v*C),z


def bloco(u,v,z,w,d,h,c):
    box(*p(u,v,z),w,.6*d,h,c,A)


def cano(u,v,z,r,h,c,n=12,topo=None):
    cylinder(*p(u,v,z),r,h,c,n,topo)


def eixo(u,v,z,r,d,c,n=12):
    beam(p(u,v,z),p(u,v+d,z),r,c,n)


def rosca(u,v,z,r):
    eixo(u,v,z,r*1.01,.6,vinho,12)
    eixo(u,v+.6,z,r*.86,1.22,aco,6)
    eixo(u,v+1.82,z,r*.69,.3,aluminio,6)
    bloco(u,v+2.02,z,r*.91,.34,.21*r,ferro)


def tubo(pontos,r,c):
    for a,b in zip(pontos,pontos[1:]):
        beam(p(*a),p(*b),r,c,12)
    for q in pontos[1:-1]:
        ball(*p(*q),r,r*.6,r,c,12,6)


def extrudar(contorno,v,d,c):
    # Seção convexa no plano da fachada.
    a=[p(u,v,z) for u,z in contorno]
    b=[p(u,v-d,z) for u,z in contorno]
    for j in range(len(a)):
        quad(a[j-1],a[j],b[j],b[j-1],c)
    for j in range(1,len(a)-1):
        tri(a[0],a[j],a[j+1],c)
        tri(b[0],b[j],b[j+1],c)


# Letras em alto-relevo na placa, no cavalete e no capacho.
alfabeto={
    'T':(31,31,4,4,4,4,4),'O':(14,27,17,17,17,27,14),
    'L':(16,16,16,16,16,16,31),'S':(15,16,16,14,1,1,30),
    'H':(17,17,17,31,17,17,17),'P':(30,17,17,30,16,16,16),
    'W':(17,17,17,21,21,21,10),'E':(31,16,16,30,16,16,31),
    'R':(30,17,17,30,20,18,17),'N':(17,25,25,21,19,19,17),
    "'":(4,4,4,0,0,0,0),
}


def texto(s,x,y,z,w,h,c,horizontal=False):
    sx=w/(len(s)*6-1);sy=h/7
    for i,ch in enumerate(s):
        for j,bits in enumerate(alfabeto[ch]):
            a=0
            while a<5:
                if not bits & (16>>a):
                    a+=1
                    continue
                b=a+1
                while b<5 and bits & (16>>b):
                    b+=1
                u=x-w*.5+(i*6+(a+b)*.5)*sx
                v=(j-3)*sy
                if horizontal:
                    bloco(u,y+v,z,(b-a+.04)*sx,sy*1.04,.13,c)
                else:
                    bloco(u,y,z-v,(b-a+.07)*sx,.84,sy*1.06,c)
                a=b


def corpo():
    # Caixa esmaltada com ombros chanfrados. O recuo central mantém o
    # piso livre entre as duas ombreiras, sem apagar a calçada existente.
    shadow(*p(0,-53,.58),147,71,.53)
    perfil=[(-110,0),(110,0),(110,138),(67,182),
            (-67,182),(-110,138)]
    extrudar(perfil,-42,112,vinho)
    extrudar([(-110,106),(110,106),(110,138),(67,182),
              (-67,182),(-110,138)],0,44,vermelho)
    for lado in (-1,1):
        bloco(74*lado,-21,53,72,42,106,vermelho)
        bloco(75*lado,-18,6,70,40,12,vinho)
        bloco(75*lado,-17,5,67,42,5,ferro)
        bloco(108*lado,-78,70,7,155,137,laca)
        bloco(109*lado,-78,12,8,155,12,vinho)
        bloco(109*lado,-78,133,9,155,9,vinho)
        for x,z in [(102,22),(103,71),(101,129),(72,157),(55,93), (58,17)]:
            rosca(x*lado,1,z,3.47)
        # Faixas de proteção nos ombros da caixa de ferramentas.
        def alca(dx,z):
            return lado*dx,z
        extrudar([alca(111,129),alca(111,139),alca(68,184),alca(59,184)],
                 1.75,163,0x962223)
        extrudar([alca(113,138),alca(114,142),alca(69,187),alca(64,187)],
                 2.21,163,laca)
        for v in (-16,-113):
            extrudar([alca(114,137),alca(115,144),alca(70,188),alca(62,187)],
                     v,7,ferro)
    # A tampa aberta deixa ver o interior e as ferramentas grandes.
    bloco(0,-69,181,130,152,4,marinho)
    bloco(0,-142,190,139,6,19,vermelho)
    bloco(0,-3,186,139,7,11,laca)
    for lado in [-1,1]:
        bloco(lado*67,-76,184,10,153,7,laca)
    tubo([(-42,-53,181),(-42,-53,210),(-38,-53,214),
          (39,-53,214),(43,-53,210),(43,-53,181)],3.67,ferro)
    beam(p(-31,-53,214),p(31,-53,214),5.3,aco,14)



def porta():
    bloco(0,-42,53,81,3,107,0x101625)
    for j in range(9):
        c=tint(0x79747b,.32+j*.072)
        elev=max(0,5.2-j*.91)
        bloco(0,-38+j*4.64,.46+elev*.5,76,4.55,1+elev,c)
    for lado in (-1,1):
        for i in range(4):
            v=-38+i*10
            bloco(38*lado,v,48,4.1,4.23,94,tint(ferro,.81+.109*i))
            bloco(38*lado,v,9,6,4.24,7,aco)
        bloco(41*lado,1,39,8.87,12,78,vinho)
        bloco(40.5*lado,8,39,5.25,5,78,0x875045)
        for j in range(4):
            z=10+j*21
            extrudar([(lado*36,z-5),(lado*46,z-7),(lado*47,z+6),(lado*36,z+5)],
                     11,14,aluminio)
            rosca(43*lado,11,z,1.56)
    for i in range(7):
        a=i*pi/7
        b=(i+1)*pi/7
        def arco(t,k):
            return 40*k*cos(t),78+26*k*sin(t)
        extrudar([arco(a,.89),arco(a,1.28),arco(b,1.28),arco(b,.89)],
                 10,15,cobre if i%2 else vinho)
        extrudar([arco(a+.096,.85),arco(a+.096,1.31),arco(b-.096,1.31),arco(b-.096,.85)],
                 11,16,aluminio)
    for i in range(5):
        v=-37+8*i
        bloco(0,v,95,67,1.4,2.7,tint(ferro,.62+.11*i))
    # Capacho na posição do gatilho, com a etiqueta da loja do disco.
    for z,w,d,c in [(.91,57,32,ferro),(1.11,54,29,ouro),(1.33,52,27,marfim)]:
        bloco(2,4,z,w,d,.27,c)
    bloco(-14,4,1.55,17,24,.31,marinho)
    texto('TOOL',11, -1.73,1.74,25,7.68,marinho,True)
    texto('SHOP',11, 9.56,1.74,25,7.68,marinho,True)
    # Símbolo miúdo de chave fixa, aplicado em baixo-relevo.
    beam(p(-18,11,2),p(-11,-1,2),1.15,ouro,7)
    for lado in (-1,1):
        beam(p(-11,0,2),p(-10+3.6*lado,-3+lado,2),1.41,ouro,7)
    ring(*p(-18,11,2),1.93,.68,marfim,10)


def rotulos():
    # O letreiro original é uma serra de mão. A lâmina forma a placa de
    # fundo, a empunhadura roxa fica à direita.
    bloco(-9,8,135,79,10,27,vinho)
    extrudar([(-46,126),(-45,150),(31,154),(34,120)],
             16,4,aco)
    extrudar([(-43,128),(-42,147),(30,149),(30,124)],
             16.41,1.18,0x34455a)
    for j in range(10):
        x=-44+j*7.5
        z=126-.081*(x+46)
        extrudar([(x,z+1),(x+4,z-4.7),(x+7,z+1)],16.55,4,aluminio)
    texto('TOOL',-9,17.13,136.56,54,15.76,0x612d1d)
    texto('TOOL',-10,18,138,54,15.76,ouro)
    for x in [23,33]:
        rosca(x,17.21,138,2.21)
    tubo([(31,19,151),(40,19,150),(42,19,147.5),(42,19,124),
          (39,19,121),(32,19,121),(29,19,124),(29,19,148),(31,19,151)],3.32,0x593a9f)
    # Cavalete aberto, firmado na calçada.
    for dx in [-95,-68]:
        cano(dx,10,0,1.8,44,cedro,8)
        for z in (12,39):
            cano(dx,10,z,2.12,2.11,ouro,8)
    bloco(-81,12,30,41,3,34,ferro)
    bloco(-81,13.53,30,39,1.14,32,marfim)
    texto("WE'RE",-81,14.28,38,31,9,marinho)
    texto('OPEN',-81,14.28,24.41,33,13,0xb52223)
    for dx in (-98,-64):
        for z in (16,44):
            eixo(dx,14.1,z,.92,.62,bronze,6)



def torneira():
    # Volante de latão, união sextavada e bica cromada.
    x=87
    eixo(x,0,90,10,5,ferro)
    eixo(x,5,90,8.29,5,bronze,8)
    tubo([(x,9,90),(x,29,90),(x,34,88),(x,37,85),(x,37,70)],4.55,aluminio)
    eixo(x,21,90,6.61,7,aco,6)
    cano(x,20,91,5.13,7,bronze,8)
    cano(x,20,98,2.26,8,aluminio,10)
    beam(p(x-11,20,104),p(x+11,20,104),2.25,ouro,10)
    for lado in (-1,1):
        ball(*p(x+11*lado,20,104),2.77,1.63,2.87,bronze)
    cano(x,37,67,6.02,5,aco,12)
    cano(x,37,67,5.81,1.5,aluminio,12)
    # Luz de aviso atrás de uma gaiola metálica.
    eixo(69,0,52,10,5.3,vinho)
    eixo(69,4,52,8.6,4,ferro)
    ball(*p(69,8,52),7.41,5.77,9.22,0xf79021,12,8)
    ball(*p(69,11,54),5.1,3.88,6.28,0xffdb56,9,6)
    for j in range(3):
        h=45+j*6.5
        tubo([(61,7,h),(63,13,h),(75,13,h),(77,7,h)],.57,ferro)
    for dx in (-4,4):
        cano(69+dx,14,44,.54,16,ferro,7)


def tomada():
    x=-80
    bloco(x,3,100,36,7,36,vinho)
    bloco(x,7,100,32,5,32,ferro)
    eixo(x,9.55,100,13,2.9,0x345560,16)
    eixo(x,12.31,100,11.4,1.08,marinho,16)
    for dx,h in [(-4,103),(4,103),(0,95)]:
        eixo(x+dx,13.3,h,2.12,.84,0x0e0f18)
    for dx in [-13,13]:
        for h in [87,113]:
            rosca(x+dx,9,h,1.33)
    # Cabo de alimentação que emerge do chão à esquerda do prédio.
    tubo([(-135,-8,1),(-135,-8,39),(-129,-8,46),(-110,-8,46)],3.41,ferro)
    bloco(-135,-8,6,12,13,12,aco)
    cano(-135,-8,12,4.9,5,bronze)


def ferramentas():
    # Chave de boca saliente junto ao beiral.
    beam(p(-90,22,131),p(-55,22,175),6.13,aco,9)
    beam(p(-89,26,132),p(-55,26,174),2.8,aluminio,8)
    eixo(-90,15,131,13,11,aco,12)
    eixo(-90,26,131,9.16,1,ferro,6)
    rosca(-90,27,131,7.6)
    def q(t,d):
        return -55+.62*t-.785*d,175+.785*t+.62*d
    extrudar([q(-11,-6),q(-6,-13),q(5,-15),q(5,15),q(-6,13),q(-11,6)],29,12,aco)
    for lado in (-1,1):
        extrudar([q(5,15*lado),q(14,13*lado),q(20,8*lado),q(20,7*lado),q(5,7*lado)],
                 29,12,aluminio)
    # Alicate aberto sobre a aba da caixa e martelo à direita.
    tubo([(-37,9,193),(-26,9,197),(-19,10,192),(-12,11,187),(9,11,185)],2.96,aco)
    tubo([(-37,9,186),(-26,9,187),(-19,10,192),(-12,11,197),(8,11,199)],2.96,aco)
    for a,b,c in [(187,185,0xea3925),(197,199,0x159466)]:
        beam(p(-10,12,a),p(9,12,b),4.33,c,10)
        ball(*p(9,12,b),4.3,2.6,4.3,c,10,5)
    eixo(-19,10,192,5.51,3.42,ferro)
    rosca(-19,13.46,192,3.31)
    beam(p(44,-38,178),p(58,0,164),3.76,bronze,9)
    tubo([(58,0,164),(59,10,163),(57,22,165)],5.38,aco)
    eixo(57,21,165,7.77,5.13,aluminio,9)
    rosca(57,26,165,4.18)


corpo()
porta()
rotulos()
torneira()
tomada()
ferramentas()


def gerar(base,nome):
    origem=(MAPAS/(base+'.mesh')).read_bytes()
    tag,w,h,n,s=struct.unpack_from('<4s4I',origem)
    assert (tag,w,h)==(b'DWC2',768,640) and len(origem)==20+40*n+24*s
    f,sombras=scene._faces,scene._shadows
    corte=20+40*n
    nf,ns=n+len(f)//40,s+len(sombras)//24
    assert nf<=500000 and ns<=30000
    saida=struct.pack('<4s4I',tag,w,h,nf,ns)+origem[20:corte]+f+origem[corte:]+sombras
    (MAPAS/(nome+'.mesh')).write_bytes(saida)
    print(f'{nome} {w}x{h}, {nf} faces e {ns} sombras')


gerar('hub','praca-loja')
gerar('praca-clinica','praca-loja-clinica')

