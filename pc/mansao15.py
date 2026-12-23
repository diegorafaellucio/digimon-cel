"""YAKA15 · Antecâmara do banheiro. Gerar com python -B pc/mansao15.py."""
from mansao13 import *


def banheiro():
    # 120 ocupa todo o acesso até a porta do corredor. O lavatório e a
    # bacia ficam no recuo revestido, atrás do plano dos pés do treinador.
    a,b=(122,260),(203,225)
    p,w=face(a,b)
    base=0x286876
    placa(p,0,0,w,138,0x184154,0)
    for i in range(9):
        for j in range(9):
            c=pick((0x398f93,0x51aeb1,0x6cbdb0,0x519c9a))
            metal(p,i*w/9,j*15,w/9-.39,14.63,.17,tint(c,.64+.33*sin(j*.34)),.84)
    quad((120,259,.2),(202,225,.2),(211,247,.2),(139,283,.2),base)
    for x,y in [a,b]:
        box(x,y,215,10,7,430,nogueira)
        box(x+2,y+2,215,6,6,430,ocre)
    placa(p,3,122,w-5,295,marfim,4)
    casco(p,0,119,w,13,3,8,nogueira)
    placa(p,0,123,w,7,ocre,11.5)
    x,y=166,252
    shadow(x,y,.84,19,10,.52)
    for h,k,r,r2 in [(0,3,10,10),(3,9,7,5),(12,8,6,13),(20,4,13,14)]:
        cylinder(x,y,h,r,k,porcelana,20,r2)
    cylinder(x,y,24,13,.71,0x176068,20)
    ring(x,y,25.7,13.21,1.71,0xfffdd9,24)
    box(x-7,y-9,27,21,7,23,porcelana,-.67)
    box(x-7,y-9,40,23,8,3,0xfae9ca,-.67)
    ponto((157,236,36),1.74,zinco)
    # Placa com pictograma de vaso no lintel.
    placa(p,28,137,46,33,petroleo,5)
    placa(p,32,140,38,27,base,6)
    placa(p,38,157,9,7,gelo,7)
    placa(p,38,153,24,4,gelo,7)
    quad(p(41,153,7),p(61,153,7),p(55,147,7),p(45,147,7),gelo)
    placa(p,44,144,11,4,gelo,7)


def cabos(pts,n):
    for j in range(n):
        ant=None
        for i in range(30):
            f=i/29.
            a,b,c=pts
            m=meio(meio(a,b,f),meio(b,c,f),f)
            p=m[0]+2*sin(i*.27+j),m[1]+j*.64,m[2]+5*sin(i*.22+j*1.77)
            if ant:beam(ant,p,1.31,[tinta,nogueira,breu,ferro][j%4],6)
            ant=p


def sala():
    vazio(640,640)
    piso((45,320),(256,204),(607,338),(432,536),29,
         lambda x,y:1.02+.36*cos(x*.02+y*.005),0xae6d39)
    for a,b,c,d in [((205,409),(259,420),(251,469),(194,435)),((515,412),(558,371),(583,418),(547,465))]:
        p=plano(a,b,c,d)
        placa(p,0,0,1,1,carvalho,-1.7)
        for i in range(7):
            placa(p,i/7,0,.138,1,tint(carvalho,u(.84,1.16)),-1.6)
    parede((45,321),(122,260),462,0xe1bc83)
    parede((203,225),(256,206),423,0xe1bc83)
    p,w=parede((256,206),(607,339),462,0xe3bf8b,0,False,[(68,72,97,True)])
    banheiro()
    barril(249,233,17,39)
    barril(377,490,19,39)
    barril(415,511,20,41)
    # Torneira de ferro e tubulação de descarga.
    cabo([(97,315,1),(97,315,16),(81,308,19),(81,308,37)],2.46,ferro)
    cylinder(82,308,28,5,8,grafite,15,14)
    ring(82,308,36,13,1.68,zinco)
    cabo([(71,299,34),(71,299,46),(81,303,47),(81,303,41)],1.76,bronze)
    for k in (67,77):ponto((k,300,42),2,zinco)
    cabos([(231,222,258),(109,231,35),(264,225,92)],3)
    beam((260,221,94),(263,225,94),14,tinta,16)
    cabos([(403,260,261),(514,386,190),(670,371,288)],4)
    cabos([(492,299,262),(534,395,154),(671,376,225)],3)
    cabos([(614,321,493),(597,368,215),(569,353,88)],2)
    for x in (559,577):
        box(x,351,44,5,6,88,ferro)
    box(568,351,88,23,6,5,grafite)
    salvar("mansao15",640,640)


porcelana=0xe3f1e5
petroleo=0x103249

if __name__=="__main__":
    sala()
