"""MAYO04A, patamar do tronco oco e passarela de sucata. python -B pc/mata4a.py.
Ferramentas de vegetação e água compartilhadas pelos demais mapas MAYO.
"""
from canion2 import (inicio, salvar, p, entre, curva, borda, pedra, mix, shp, rng, u, pick,
                     ferro, aco, estanho, bronze, ouro, mel, aceso, escuro, menta, porca,
                     sin, cos, tau, pi, hypot, ceil)
from scene import tri, quad, beam, box, cylinder, ring, ball, shadow, tint
from gramado import grass, flowers
from arvores import tree, bush
from loja2 import tubo

casca=0x72452c
musgo=0x669636
ferrugem=0x9b5737
pedras=[0x705452,0x70503b,0x91715a,0x987a59,0x8e644a]


def quintal(x,y):
    t=.5+.22*sin(x*.049+.026*y+1.3*cos(.053*y))+.15*sin(x*.034-.079*y)+.12*cos(.069*x+.091*y)
    return mix(mix(0x34825f,0x86bc51,t*1.68),0xc1d858,(t-.52)*1.88)


def campo(limites,cor=quintal,z=0,pasto=None,passo=11):
    """O tampo segue o recorte da escarpa até o último vértice."""
    f=shp.Polygon(limites).buffer(0)
    a,b,c,d=f.bounds
    for pol in shp.constrained_delaunay_triangles(f).geoms:
        tri(*[p(x,y,z-.42) for x,y in list(pol.exterior.coords)[:-1]],0x68884b)
    grade=[]
    for j in range(ceil((d-b)/(.65*passo))+4):
        grade.append([(a+(i+u(-.36,.36)-1)*passo,b+(j+u(-.37,.37)-1)*.65*passo)
                      for i in range(ceil((c-a)/passo)+4)])
    blocos=[t for l,g in zip(grade,grade[1:]) for i in range(len(l)-1)
            for t in ((l[i],g[i],l[i+1]),(g[i],g[i+1],l[i+1]))]
    faces=shp.get_parts(shp.intersection(shp.polygons(blocos),f))
    for face in faces:
        if face.geom_type!='Polygon' or face.area<.001:continue
        pts=list(face.exterior.coords)[:-1]
        x,y=face.centroid.coords[0]
        base=tint(cor(x,y),u(.958,1.035))
        for i in range(2,len(pts)):
            tri(*[p(*v,z) for v in (pts[0],pts[i-1],pts[i])],base)
    shp.prepare(f)
    for i in range(int(f.area/77)):
        x,y=u(a,c),u(b,d)
        if not shp.contains_xy(f,x,y):continue
        r=u(1,6)
        t=tint(cor(x,y),pick([1.15,.83,1.21,.92]))
        tri(p(x-r,y,z+.14),p(x+r,y+.35,z+.14),p(x+r*.63,y+r*.41,z+.14),t)
        if pasto and not pasto(x,y):continue
        if rng.random()<.33:
            for _ in range(4):
                grass(x+u(-7,7),y+.8*z+u(-3,3),u(.44,1.04),u(.82,1.11),z+.19)
        elif rng.random()<.033:
            cfl=pick([0xff9458,0xffec80,0xfff8dd,0xc4baff])
            for j in range(5):
                flowers(x+u(-5,5),y+.8*z+u(-3,3),u(.47,.76),cfl,z+.12)


def agua(w,h,z=-17,cor=None,ini=-15):
    # As ondas finas e suas cristas são volumes independentes da margem.
    if cor is None:cor=lambda x,y:mix(0x34bdb3,0x155079,y/h)
    for y in range(ini,h+21,5):
        for x in range(-38,w+29,29):
            def pto(i,j):
                return p(i+6*sin(.12*i+.53*j),j+1.63*sin(.091*i+.21*j),z+.82*sin(.092*i-.29*j))
            quad(pto(x,y),pto(x+29,y),pto(x+29,y+5),pto(x,y+5),tint(cor(x,y),u(.93,1.05)))
    for i in range(int(w*(h-ini)/215)):
        x,y=u(-5,w),u(ini,h)
        r=u(3,17)
        t=mix(cor(x,y),0xdafef7,pick([.1,.12,.16,.23,.37,.66]))
        tri(p(x-r,y,z+1),p(x+r,y+u(-.68,.68),z+1),p(x-r*.2,y+u(.51,1.97),z+1.4),t)


def cano(pts,r,c=ferrugem):
    pontos=[p(*v) for v in pts]
    tubo(pontos,r,c)
    for a,b in zip(pontos,pontos[1:]):
        beam(entre(a,b,.23),entre(a,b,.31),r*1.19,tint(c,.72),12)
        beam(entre(a,b,.27),entre(a,b,.29),r*1.21,tint(c,1.19),12)


def moitas(pontos,s=1,z=0):
    for x,y in pontos:
        bush(x,y+.8*z,u(.73,1.24)*s,u(.77,1.09),z)
        cor=pick([0xe68e4e,0xffcb4b,0xffedaf,0xd696e3])
        for _ in range(8):
            flowers(x+u(-16,16)*s,y+.8*z+u(3,9)*s,u(.62,1.18)*s,cor,z+.17)


def mata(pontos,z=0):
    for x,y,s in pontos:tree(x,y+.8*z,s,u(.79,1.03),z)


def cerca(pts,z=0):
    for x,y in pts:
        cylinder(x,y+.8*z,z,2.65,38,casca,7,2.18)
        cylinder(x,y+.8*z,z+35,2.89,3.4,bronze,8)
    for a,b in zip(pts,pts[1:]):
        for h in (14,29):
            beam((*p(*a,z)[:2],z+h),(*p(*b,z)[:2],z+h),2,casca,7)


def morada(baixo=False):
    # O enquadramento muda no pé do penhasco. A boca da árvore sobe para
    # (398,39) no segundo plano e o chão dos dois patamares troca de cota.
    def xy(x,y):return (x*.747+57,y*.82-2) if baixo else (x,y)
    def linha(pts):return [xy(*v) for v in pts]
    z=-111 if baixo else 0
    s=.753 if baixo else 1
    def v(x,y,h):return p(*xy(x,y),z+h*s)
    agua(768,640,-473)
    base=[(458,291),(634,281),(712,320),(782,420),(806,682),(346,682)]
    if baixo:base=[(344,677),(462,622),(548,535),(592,435),(569,376),(583,327),(712,316),(782,419),(806,682)]
    campo(base,z=0 if baixo else -342)
    # Garganta com cabos e detritos, fora da passarela.
    for j in range(11):
        x=236+16*j
        pedra(*v(x,535+u(-50,146),-128),u(21,54),22,u(32,115),pick(pedras))
    for d,c in [(0,0xe24a35),(48,0x294495),(74,0x3ab387)]:
        cano([v0 for v0 in [(*xy(191,413+d),z-98),(*xy(262,454+d),z-107),
                                (*xy(300,448+d),z-115),(*xy(369,401+d),z-181)]],4,c)
    esq=[(209,277),(168,317),(190,416),(233,522),(194,585),(223,828)]
    dir=[(209,277),(207,306),(252,389),(253,454),(378,472),(520,482),(635,463),
         (683,423),(711,391),(761,346),(793,255),(817,186),(772,86),(662,-30)]
    if baixo:
        dir=[(289,272),(234,318),(307,430),(423,497),(516,503),(659,460),(703,373),
             (771,313),(863,253),(858,232),(796,181),(764,133),(756,-20)]
        esq=[(289,272),(203,330),(286,534),(266,605),(346,858)]
    def tampo(pts):
        if not baixo:borda(pts,372,0x86634e)
        else:
            for a,b in zip(pts,pts[1:]):
                for i in range(9):
                    aa,bb=entre(a,b,i/9),entre(a,b,(i+1)/9)
                    d,e=u(-12,13),u(82,150)
                    quad(p(*aa,z),p(*bb,z),p(bb[0]-23+d,bb[1]+147,z-e),
                         p(aa[0]-28+d,aa[1]+147,z-e),tint(0x66514a,u(.61,1.13)))
    if baixo:
        for x in range(207,575,26):
            pedra(*p(x,613+u(-17,42),-312),u(21,32),18,u(68,175),pick(pedras))
    else:
        quad(*[p(x,y,-394) for x,y in [(-19,-2),(583,-2),(541,704),(-19,704)]],escuro)
    tampo(linha(esq));tampo(linha(dir))
    campo(linha([(-126,-30),(-126,885),(279,885)]+esq[::-1]+dir[1:]),z=z)
    for x,y in [(624,461),(549,484),(516,475),(365,460)]:
        cano([(*xy(x,y),z-38),(*xy(x+12,y+108),z-141),(*xy(x-22,y+282),z-263)],10,bronze)
    # Passarela de tábuas, chapa rebitada e tubulações.
    cano([(*xy(115,441),z-43),(*xy(130,466),z-25),(*xy(275,431),z-11)],8)
    for i in range(8):
        x,y=xy(191+i*6,339+i*13)
        box(x,y+.8*z,z+.81,208*s,12*s,1.43,0x966442 if i%2 else 0x87543d,-.39)
    for a,b,w,c in [(183,401,66,0x899694),(239,385,22,bronze),(282,380,43,0x655e55)]:
        x,y=xy(a,b)
        box(x,y+.8*z,z+1.98,w*s,114*s,1.38,c,-.412)
        for dx in [-1,1]:
            for dy in [-1,1]:
                cylinder(x+dx*w*.36*s+dy*32*s,y+.8*z+dy*45*s-dx*4*s,z+2.63,2.15*s,.62,ferro,8)
    # A toca em arco é formada por duas raízes e uma série de anéis de casca.
    for i in range(19):
        a,b=i*pi/19,(i+1)*pi/19
        def arco(t,r,h):return v(440+r*cos(t),58-r*sin(t),h)
        quad(arco(a,35,12),arco(b,35,12),arco(b,85,15),arco(a,85,15),tint(casca,u(.69,1.26)))
        tri(arco(a,36,9),arco(b,36,9),v(440,59,10),0x142126)
    for lado in [-1,1]:
        for j in range(5):
            x=440+lado*(48+16*j)
            beam(v(x,20,27),v(x+lado*24,69-j*5,18),16*s,pick([casca,0x845b36]),9,9*s)
            if j<3:beam(v(x+lado*24,69-j*5,18),v(x+lado*44,82+9*j,1),9*s,casca,9,1.2*s)
    mata([(*xy(x,y),r*s)for x,y,r in [(-28,54,1.11),(314,33,1.27),(587,74,1.34),(646,61,1.29),
        (30,289,.82),(95,302,.68),(157,282,.59),(374,641,1.21),(492,659,1.42)]],z)
    moitas(linha([(330,33),(348,52),(553,57),(638,82),(56,303),(113,295),(147,297)]),s,z)
    if baixo:
        mata([(29,632,1.4),(114,659,1.52),(211,653,1.4),(351,704,1.37),(504,642,1.14),(574,683,1.13)])
    else:mata([(13,727,1.11),(110,735,1.03),(681,722,1.17)],-91)
    cerca(linha([(675,39),(721,99),(757,172),(759,249),(729,336),(679,408),(550,448),(470,462)]),z)


if __name__=="__main__":
    inicio(4)
    morada()
    salvar("mata4a",768,640)
