"""GIAS02 · Portão da Cidade Fatorial, área de Elecmon."""
from savana0 import *


def torre(x,y,w,h):
    for j in (-1,1):
        for a in (x-w/2,x+w/2):
            b=y+j*11
            box(a,b,3,14,11,6,ferro)
            box(a,b,7,11,9,2,bronze)
            box(a,b,h/2,6,6,h,0x82443d)
            box(a-2,b+3,h/2,1.5,1,h,cobre)
            for z in range(9,h,38):
                box(a,b,z,8,8,3,zinco)
                beam((a,b,z),(a,y-j*11,z+38),1.8,ferro)
    for j,z in enumerate(range(9,h,38)):
        box(x,y,z,w+2,26,3.4,0x854233)
        for d in (-1,1):
            c=(1 if j%2==0 else -1)*w*.5
            beam((x-c,y+d*11,z),(x+c,y+d*11,z+38),2.9,cobre)
            for a in (x-w/2,x+w/2):ponto((a,y+d*14,z),1.44,ouro)


def galpao(x,y,w,d,h,c):
    # Beiral de zinco. Telha corrugada em duas águas, venezianas e frisos.
    box(x,y-d*.5,h*.5,w,d,h,c)
    shadow(x+4,y,.21,w*.59,12,.45)
    for i in range(4,int(w-1),6):
        box(x-w/2+i,y+1,h/2,1.71,1.8,h,tint(c,.72))
    for a in (x-w*.5+2,x+w*.5-2):
        box(a,y+3,h*.49,5,5,h,ferro)
        for z in range(8,int(h),17):ponto((a,y+6,z),1.34,zinco)
    for z in (6,h-2):box(x,y+2,z,w+3,4,4,ferro)
    for k in (-1,1):
        def p(a,b,z):return (a,y-d*.5+b*k,h+d*.33-.52*b+z)
        for j in range(int(-w*.5-5),int(w*.5+6),7):
            placa(p,x+j,0,7.1,d*.5+5,tint(c,u(.94,1.24)),0)
            beam(p(x+j,0,1),p(x+j,d*.5+5,1),.82,zinco,5)
        beam(p(x-w*.5-5,d*.5+5,0),p(x+w*.5+7,d*.5+5,0),2.41,cobre)
    beam((x-w*.5-6,y-d/2,h+d*.33),(x+w*.5+6,y-d/2,h+d*.33),2.76,ferro)
    p=lambda a,b,z:(x+a,y+3+z,b)
    for a in range(-int(w/2)+9,int(w/2)-30,37):
        if h>67:grelha(p,a,h-34,29,22,6)


def portao(x,y,w,h):
    p=lambda a,b,z:(x-w/2+a,y+z,h-b)
    box(x,y-24,h*.5,w+21,43,h,tinta)
    for j in (-1,1):
        box(x+w*.52*j,y,h*.5,11,13,h,grafite)
        box(x+w*.52*j,y+7,h*.5,5,2,h,zinco)
    for i in range(2):
        a=i*w*.5
        metal(p,a,1,w*.5,h-1,0,grafite,3)
        for j in range(2):
            metal(p,a+6,7+(h*.5-4)*j,w*.5-12,h*.5-10,2,0x674e46,3)
            metal(p,a+9,10+(h*.5-4)*j,w*.5-18,h*.5-16,3.4,0x905636,2)
        for b in (6,h-7):
            for d in (6,w*.5-7):ponto(p(a+d,b,5),1.82,zinco)
        for b in range(12,h-4,14):placa(p,a+w*.5-4,b,3,7,ouro,4)
    box(x,y+2,h+6,w+25,21,16,ferro)
    for j in range(int(w/12)):
        a=12*j
        quad(p(a,-13,14),p(a+6,-13,14),p(a+14,-1,14),p(a+8,-1,14),ouro)
    for a in (-6,w+6):
        box(x-w/2+a,y+10,h-10,9,6,17,tinta)
        for j,c in enumerate((fogo,ouro,menta)):ponto(p(a,5+5*j,14),2.2,c)
    for j in range(-3,4):
        box(x+j*16,y+6,.41,15.8,16,.72,grafite)
        for d in range(-4,5,4):box(x+j*16+d,y+6,.82,1,12,.15,tinta)


def muralha():
    galpao(177,133,226,133,131,0x64576a)
    galpao(460,111,384,126,164,0x6f4942)
    galpao(590,141,119,46,114,0x71433a)
    portao(462,135,130,124)
    torre(196,121,58,196)
    torre(585,143,83,204)
    for x in (96,111,124):
        cano([(x,163,-99),(x,163,27),(x,154,44),(x,119,44)],5,zinco)
    for x in (296,325,360):
        cano([(x,146,-5),(x,146,65),(x,135,78),(x,93,78)],10.5,zinco)
        roldana(x,146,0,13,8,ferro)
    for z in (94,108,124):
        cano([(258,129,z),(384,129,z),(405,114,z+9)],6.3,ferro)
    for i in range(4):
        tubo(584,133,i*56,22,54,zinco)
        cylinder(584,133,i*56,24,5.4,ferro,24)


def entrada():
    w,h=640,768
    ceu(w,h,27)
    trilha=estrada((86,.64,[(319,798),(288,614),(342,448),(319,341),(454,168),(462,130)]),
                   (49,.68,[(364,310),(486,226),(663,212)]))
    # Subsolo sob o gramado irregular, inclusive na margem da grade.
    quad((142,0,-.65),(w,0,-.65),(w,h,-.65),(142,h,-.65),0x91b243)
    relva(w,h,trilha,lambda x,y:x>min(119,84-(y-205)*.93)+11*cos(.036*y))
    muralha()
    acacia(160,326,1.12,-58,102)
    talude((8,372,47,32,61),(11,472,59,47,75),(42,555,73,59,52),
           (40,642,94,55,92),(4,729,91,62,138),(554,611,67,67,76),
           (630,571,71,87,129),(615,795,65,67,132),(625,423,37,53,79),
           (655,358,54,41,78),(621,299,26,27,42),(670,314,59,35,67),
           (558,296,25,16,33))
    for x,y,d in [(0,715,1),(518,580,1),(615,547,1),(578,300,1),(69,728,-1),(22,443,-1)]:
        cano([(x,y,8),(x+7*d,y,39),(x+19*d,y,52),(x+47*d,y-7,63)],5.2,0x6d4951)
    for x,y in [(545,296),(641,286),(615,520),(39,579),(39,659)]:
        cabo([(x,y,16),(x,y,54),(x-14,y,58),(x-17,y,69)],2.6,ferro)
    for i in range(12):brita(u(112,154),u(131,152),u(4,13))
    salvar('savana2',w,h)


if __name__=='__main__':
    entrada()

