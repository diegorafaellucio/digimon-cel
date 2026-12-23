"""MIHA01 · Cume de Mamemon, vista da costa pelo topo do Monte Panorama."""
from panorama0 import *


def horizonte(w,h,y):
    # Plano atmosférico fora do alcance das sombras projetadas da encosta.
    ceu(w,h,y)
    for off in range(0,len(scene._faces),40):
        for k in (4,16,28):
            py,z=struct.unpack_from('<ff',scene._faces,off+k)
            struct.pack_into('<ff',scene._faces,off+k,py-640,z-800)


def golfo():
    # Enseada em perspectiva. Pequenas ondas se quebram nas praias da savana.
    horizonte(1280,384,56)
    for i,(c,d) in enumerate([(0xded67c,-3),(0x73ac65,0),(0x8eb95d,4),(0xadca61,5)]):
        ant=[]
        for x in range(50,946,6):
            y=112+(x-671)**2*.00027+7*sin(.018*x)+3*cos(.048*x)+d*(1+sin(x*.021)*.48)
            agora=[(x,y-96+2*i,-120+i),(x,307,-120+i)]
            if ant:quad(*ant,*agora[::-1],tint(c,u(.965,1.012)))
            ant=agora
    # Os objetos distantes já estão em projeção reduzida no horizonte.
    for x in range(534,890,18):
        macico(x,126+sin(.024*x)*6,14,5,u(6,13),0x7f7962)
    for x,y in [(454,210),(365,182),(412,171),(527,163),(697,183),(733,200),(625,192)]:
        acacia(x,y,u(.12,.26),0,75)
    for j in range(27):
        x=u(342,759)
        y=u(174,209)
        pedra(x,y,0,u(1.82,6.63),0xb48756)
    for j in range(13):
        x=u(493,576)
        h=u(11,31)
        box(x,138,h*.5,13,9,h,0x80695c)
        box(x,138,h,14,10,2,0x676366)
        for k in range(3):box(x+4*k-4,143,h*.6,1.63,.73,1.96,ouro)
    for x in (507,529,560):
        cylinder(x,124,0,2.8,44,grafite,14,2.02)
        for z in (33,40):cylinder(x,124,z,2.71,2.83,cobre)
    cabo([(574,124,26),(574,124,37),(607,124,51)],1.45,grafite)
    beam((602,124,50),(602,124,32),.44,ferro)


def reliquia(x,y,z,w,h):
    # Trilha de cobre na bancada de placas antigas presa à pedra.
    p=lambda a,b,d:(x+a,y+d,z-b)
    casco(p,0,0,w,h,-12,12,ferro)
    metal(p,1,2,w-2,h-4,0,0x466455,2.3)
    for a in range(6,w-4,4):
        b=u(6,h*.4)
        l=h-b*1.26
        if a+6<w:
            cabo([p(a,b,1.4),p(a,h*.46,1.4),p(a+5,h*.55,1.4),p(a+5,l,1.4)],.72,bronze,5)
        ponto(p(a,b,1.56),1.44,mel)
        ponto(p(a+5,l,1.56),1.37,zinco)
    for a in (3,w-3):
        for b in (5,h-5):ponto(p(a,b,2.33),1.61,zinco)


def cume():
    w,h=1280,384
    golfo()
    def beira(x,y):
        v=interp(x,[(0,290),(198,265),(352,270),(431,255),(547,221),(769,202),(1148,214),(1280,248)])
        return y>v+5*cos(.04*x)
    base=estrada((78,.31,[(727,261),(914,282),(1160,305),(1299,339)]),
                 (65,.56,[(440,411),(505,314),(661,269)]))
    trilhos(w,h,lambda x,y:max(base(x,y),1.6-((x-255)/274)**2-((y-363+.12*(x-222))/59)**2),beira)
    # A crista oeste se afasta do trecho de terra batida antes da bifurcação.
    for x,y,r in [(14,274,95),(64,265,68),(151,272,52),(211,248,63),(291,267,42),
                  (346,264,42),(397,250,29),(514,228,23),(551,219,23)]:
        macico(x,y,r,r*.47,r*1.41,0x91664c)
    paredao([(779,195),(830,203),(955,198),(1081,211),(1173,224),(1234,250),(1343,235)],273,94,1)
    for x,y,z,b,c in [(879,210,211,38,59),(1002,221,238,43,78),(1069,215,242,59,78),
                      (1121,208,123,35,54),(1199,250,161,43,76),(827,192,116,44,54)]:
        reliquia(x,y,z,b,c)
    for a in (864,947,999,1208):
        for j in range(5):bush(a,207,1.05,.79,j*34+31)
    for x,y in [(885,203),(1021,213),(1170,233)]:
        cano([(x,y,-2),(x,y,54),(x+3,y-8,74),(x+33,y-38,84)],12,zinco)
        roldana(x,y,0,14,10,ferro)
    for x in (907,931):boca((x,147,90),(x,213,58),15)
    tree(459,272,.76)
    tree(21,378,1.52)
    tree(1239,227,1.15)
    floresta([(434,291),(487,266)])
    franja([(356,284),(453,283),(503,271)])
    orientacao(389,300,1.27)
    for x,y in ((1207,250),(1256,263)):
        arbusto_orbital(x,y,4,.97)
    salvar('panorama1',w,h)


if __name__=='__main__':
    cume()

