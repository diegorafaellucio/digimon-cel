"""FRZL16. Porto de Whamon congelado. Gerar com python -B pc/baleia16.py.
As bordas dos bancos acompanham as duas ramificações da grade do MAP.
"""
from baleia10 import *


def trinca(x,y,z,r,ang,cor):
    largura=u(.45,1.01)
    for j in range(5):
        a=x+r*u(.11,.26)*cos(ang)
        b=y+r*u(.1,.22)*sin(ang)
        k=largura*(1-j/5.)
        p=(x-sin(ang)*k,y+cos(ang)*k,z)
        tri((x,y,z),p,(a,b,z),cor)
        tri(p,(a,b,z),(a-.5*sin(ang)*k,b+.5*cos(ang)*k,z),0xe8fff8)
        x,y=a,b
        ang+=u(-.54,.54)


def floco(x,y,z,s,c):
    for i in range(3):
        dx=s*cos(i*pi/3);dy=s*sin(i*pi/3)
        tri((x-dx,y-dy,z),(x+dx,y+dy,z),(x-.14*dy,y+.14*dx,z),c)


def banco(pts,z=0,pequeno=False):
    # Icebergue talhado em prismas de três cores. O chanfrado segue
    # a posição do jogador, sem elevar o piso de cada plataforma.
    x0,y0=[sum(s)/len(pts) for s in zip(*pts)]
    def aneis(k,h):
        return [(x0+(x-x0)*k,y0+(y-y0)*k,z+h) for x,y in pts]
    def liga(a,b,cor):
        for j in range(len(a)):
            c=tint(cor,u(.84,1.06))
            tri(a[j-1],a[j],b[j],c)
            tri(a[j-1],b[j],b[j-1],tint(c,u(.83,1.08)))
    a=aneis(.97,-14)
    for k,h,c in [(1.013,-6,0x267491),(1,-2,0x59acbe),(.97,-.48,0xa4d8dd),
                  (.95,.01,0xe8f5ee),(.78,.12,0xb5d8df)]:
        b=aneis(k,h)
        liga(a,b,c)
        a=b
    c=tint(0xbad9df,u(.89,1.04))
    for j in range(len(a)):
        tri(a[j-1],a[j],(x0,y0,z+.14),tint(c,u(.936,1.062)))
    if pequeno:return
    for j,(x,y) in enumerate(pts):
        a,b=pts[j-1]
        d=hypot(a-x,b-y)
        if d<12:continue
        # Cristais esbranquiçados e lascas que quebram a linha de aresta.
        for i in range(4):
            k=u(.03,.88)
            xx,yy=meio((x,y),(a,b),k)
            h=u(.053,.17)
            p=meio((xx,yy),(x0,y0),h)
            q=meio((xx,yy),(x0,y0),h+u(.02,.23))
            r=meio(meio((x,y),(a,b),k+.13),(x0,y0),h)
            tri((*p,z+.21),(*q,z+.21),(*r,z+.21),pick([0xf0ffff,0x8ec0ce,0xb8e6e5]))
        if rng.random()<.41:
            trinca(x0+(x-x0)*.6,y0+(y-y0)*.59,z+.3,min(d*.67,18),u(0,tau),0x79b6c8)
    r=min(max(x for x,y in pts)-x0,max(y for x,y in pts)-y0)
    for i in range(47):
        x=x0+u(-.47,.47)*r;y=y0+u(-.43,.43)*r
        a=u(.66,6.41)
        tri((x-a,y,z+.27),(x+a,y-.41*a,z+.27),(x,y+.55,z+.27),pick([0x8fbfd2,0xe4f5ef]))
    for i in range(8):
        floco(x0+u(-.63,.63)*r,y0+u(-.52,.52)*r,z+.41,u(1.01,3.21),0xf9ffe5)


def porto():
    agua(646,780,-13,True)
    # Lasquinhas boiando ao redor da cadeia de placas maiores.
    for j in range(650):
        x,y=u(-5,651),u(-6,545)
        if y>303+.29*x+u(-49,35):continue
        r=u(1.6,10.24)
        pontos=[(x+r*cos(tau*i/5)*u(.7,1.17),y+r*.68*sin(tau*i/5)) for i in range(5)]
        banco(pontos,-11.64,True)
    # As camadas internas de gelo recebem o piso de jogo, inclusive os
    # estreitos istmos onde os polígonos no TFS parecem se separar.
    for sil in [[(210,-33),(665,-18),(692,134),(589,204),(412,220),
                 (292,146),(171,127)],
                [(212,-26),(376,-20),(250,172),(168,276),(-20,234)],
                [(336,126),(636,135),(619,385),(443,389),(354,215)],
                [(473,282),(566,312),(624,565),(584,714),(477,651),(427,497)]]:
        for a,b in zip(sil[1:],sil[2:]):
            tri((*sil[0],-1.36),(*a,-1.36),(*b,-1.36),0x78b5c6)
    for v in [
        [(187,-16),(300,-11),(257,41),(173,62),(140,53)],
        [(282,-32),(458,-21),(417,37),(340,28)],
        [(414,-24),(561,-17),(510,48),(454,71),(427,37)],
        [(490,47),(547,-6),(690,-6),(648,90),(573,88)],
        [(104,100),(165,32),(242,23),(275,55),(289,121),(237,163),(108,164)],
        [(272,40),(312,16),(431,40),(435,85),(392,119),(290,144)],
        [(430,96),(469,35),(516,43),(535,95),(475,123)],
        [(515,86),(577,71),(659,66),(666,119),(563,159),(512,139)],
        [(348,144),(408,97),(462,105),(483,159),(464,192),(424,221),(376,204)],
        [(476,133),(529,105),(576,173),(537,191),(484,193)],
        [(535,181),(596,116),(660,117),(639,178),(612,235),(539,219)],
        [(-15,235),(13,166),(101,139),(187,148),(218,205),
         (172,261),(122,285),(24,268)],
        [(188,203),(189,155),(239,131),(289,140),(266,177),(214,209)],
        [(272,278),(299,236),(334,233),(369,256),(348,336),(304,374),(286,342)],
        [(70,408),(122,359),(230,333),(278,352),(252,416),(138,461),(78,439)],
        [(175,310),(195,296),(222,314),(211,351),(161,342)],
        [(389,262),(407,208),(464,223),(483,266),(458,359),(414,381),(395,329)],
        [(456,201),(510,185),(607,201),(633,312),(610,399),(551,420),(450,377),(469,288)],
        [(436,429),(489,377),(573,390),(621,474),(583,516),(505,541),(462,500)],
        [(431,489),(463,465),(504,510),(423,542)],
        [(427,543),(493,497),(598,490),(642,544),(625,631),(457,639)],
        [(449,638),(496,621),(564,615),(622,633),(600,711),(572,719),(483,698)],
    ]:banco(v)
    for j in range(8):
        x=35*j-48
        rocha(x,81-.66*x,-25,42,99,pick([0x655868,0x615052,0x875842]))
        banco([(x-26,84-.66*x),(x,65-.66*x),(x+28,74-.66*x),
               (x+18,82-.66*x),(x-14,94-.66*x)],74)
    ondulacao(267,591,-13,130,51)
    ondulacao(264,579,-13,142,56)
    for x,y in [(219,453),(361,529),(212,290),(145,557),(366,352),
                (303,631),(203,591),(467,723),(398,661)]:
        floco(x,y,-12.1,5.74,0x9ae5f1)


if __name__=='__main__':
    rng.seed(13516)
    porto()
    salvar('baleia16',640,768)
