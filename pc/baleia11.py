"""OGRE11, salão de Ogremon. Gerar com python -B pc/baleia11.py."""
from baleia10 import *


def aquario():
    # O vidro do aquário é indicado pelas quinas, nível de água e reflexos.
    def p(x,y,z):return (x,110+.292*(x-440)+y,z)
    casco(p,445,-88,224,88,0,33,ferro)
    casco(p,442,-91,227,94,30,4,grafite)
    casco(p,445,-88,224,88,34,8,0x34767b)
    for x in [446,565,663]:
        casco(p,x,-2,3,4,34,102,cromo)
        casco(p,x-.4,.1,1.1,3,35,100,0x61ded2)
    for i in (-90,0):
        casco(p,442,i,225,4,127,5.66,tinta)
        casco(p,442,i,225,4,104,1.46,0x69ffc9)
        casco(p,444,i,223,3,37,3,zinco)
    for z in (37,104,126):
        casco(p,444,-88,4,91,z,2,zinco)
    for j in range(6):
        x=450+j*36
        casco(p,x,-41,37,1.7,37,94,0x226480)
        for k in range(4):
            a=p(x+u(1,31),-38,125)
            b=(a[0]-14,a[1]+2,84)
            c=(a[0]+5,a[1],129)
            tri(a,b,c,0x4ab0b3)
    for j in range(6):
        x,y,z=p(471+j*32,-20,41)
        rocha(x,y,z,16,17,0x3e7c83)
    for j in range(13):
        x,y,z=p(u(460,645),u(-21,-1),41)
        for i in range(4):
            dx=u(-11,11)
            cabo([(x,y,z),(x+dx,y-4,z+11),(x+dx+4,y+2,z+u(14,32))],1.17,0x58b779,6)
    for j in range(6):
        x,y,z=p(476+29*j,-14,u(74,96))
        s=1 if j%3 else -1
        c=pick([0xffb238,0x48c7e7,0xe98a47,0xffcf67])
        ball(x,y,z,8,2.31,4.51,c)
        tri((x-s*5,y,z),(x-s*13,y,z+4.73),(x-s*13,y,z-4.6),c)
        ponto((x+s*4.2,y+2.2,z+1.4),1.08,tinta)
        beam((x-s*1.9,y+2,z-3.9),(x,y+2,z+4.32),.91,marfim)
        for a in range(5):
            ponto((x+9*s+u(-2.46,2.71),y,z+4.6*a),u(.45,1.31),0xb1efd9)
    for j in range(10):
        x=449+j*24
        tri(p(x,1,103.7),p(x+11,1,105),p(x+16,1,104),0xccfff1)
        tri(p(x,-8,41),p(x+18,-13,41),p(x+8,-9,41),menta)
    # Tomada na parede e cabo de alimentação.
    box(405,97,37,18,15,41,zinco)
    box(405,105,40,15,2,16,ferro)
    for x in (401,408):box(x,106,40,1.96,2,7,tinta)
    cabo([(405,107,25),(405,119,6),(420,120,2),(451,111,6)],1.76,tinta)


def porrete():
    # Clava com dentes de metal e empunhadura trançada.
    a=(146,366,8);b=(272,358,12)
    beam(a,b,6.3,mogno,12)
    beam(a,meio(a,b,.48),17,zinco,17,7)
    for i in range(10):
        t=tau*i/10
        p=meio(a,b,.08+i%2*.11)
        q=(p[0]-8,p[1]+19*cos(t),p[2]+32*sin(t))
        beam(p,q,6.1,cromo,7,.34)
    for i in range(9):
        j=.55+i*.05
        beam(meio(a,b,j),meio(a,b,j+.035),7.1,cobre,10)
    ponto(b,8.25,cromo)


def sala():
    piso(False)
    faixa_ogre(52,112,95)
    for x,c in [(111,0xcf7292),(136,0x9481e9),(161,0x5cc5bc),(184,0x43bbad),
                (211,0x82c580),(246,0xf58188),(278,0xae8cd6),(305,0x45dfc0),(357,0xdb7397)]:
        coral(x,u(109,121),u(.81,1.52),c)
    aquario()
    barril(421,123,r=14,h=26,madeira=False)
    barril(449,129,r=13,h=27,madeira=False)
    # Reservas a oeste, fora da faixa de entrada e do início da batalha.
    for x,y in [(91,349),(137,351),(185,368),(8,356)]:
        barril(x,y,r=21,h=31,madeira=False)
    barril(227,374,r=18,h=23)
    caixote(34,382,0,51)
    caixote(109,389,0,36)
    porrete()
    # Tecidos, poltrona e mesa do esconderijo.
    box(512,335,0,227,92,1.71,0x9d293d)
    box(512,335,1.01,218,86,.51,0xd69951)
    box(512,335,1.47,211,83,.47,0x8e2334)
    for i in range(17):
        x=414+12*i
        for y in (298,372):
            quad((x-4,y,1.77),(x,y-3,1.77),(x+4,y,1.77),(x,y+3,1.77),ouro)
    for x,y,z in [(612,268,0),(613,268,37),(614,326,0),(584,364,0),(630,371,0)]:
        caixote(x,y,z,45)
    for x in (468,517):caixote(x,311,0,35,0xc99759)
    barril(613,249,75,20,38)
    box(456,341,11,48,45,20,0x674138)
    box(444,341,24,13,47,45,0x568382)
    box(460,341,20,38,38,8.41,0xadba92)
    for dy in (-19,19):
        box(458,341+dy,17,43,8,30,0x45706c)
        beam((437,341+dy,31),(478,341+dy,31),4.2,0xbebd94,10)
    for x in (503,549):
        for y in (330,352):
            cylinder(x,y,1.78,2.8,17,mogno)
    box(526,340,19.24,60,33,4.5,louro)
    for x in range(499,557,5):box(x,340,21.61,4.78,33,.71,tint(louro,u(.79,1.06)))
    cylinder(514,346,22,4.8,8,marfim)
    cylinder(514,346,30,3.72,.33,mogno)
    cylinder(528,333,22,5,10,turquesa)
    cylinder(528,333,32,2.1,7,turquesa)
    box(540,343,22.51,11,8,1.2,marfim,.36)
    # Cofre com fecho de latão.
    box(363,378,12,32,18,18,mogno)
    beam((347,378,21),(379,378,21),10,0x452837,12)
    for x in (350,374):beam((x,378,21),(x+2,378,21),10.66,ouro,12)
    box(364,384,20,5,4,5,ouro)


if __name__=='__main__':
    rng.seed(14311)
    sala()
    salvar('baleia11',640,384)
