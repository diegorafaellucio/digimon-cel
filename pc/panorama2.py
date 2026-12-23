"""MIHA02 · Estrada das contenções, descida ao atalho do túnel."""
from panorama1 import *
from panorama4a import contencao


def sarjeta(pontos):
    # Canaleta dupla de basalto na curva. Tampas de inspeção de ferro.
    for (x,y),(xx,yy) in zip(pontos,pontos[1:]):
        dx,dy=xx-x,yy-y
        n=round(hypot(dx,dy)/12)
        p=lambda a,b,z:(x+dx*a/n+b,y+dy*a/n-.32*b,z)
        for i in range(n):
            placa(p,i,-17,1,20,0x776552,.1)
            for k in (-16,-6):
                placa(p,i+.055,k,.94,9,0xcfc2a4,.22)
                placa(p,i+.14,k+1,.71,7,0xe0cba1,.29)
            if i%4==1:
                placa(p,i+.08,-5,.86,6,tinta,.42)
                for j in range(5):placa(p,i+.13+j*.17,-5,.07,6,zinco,.59)


def descida():
    w,h=640,768
    horizonte(w,h,85)
    # Largura da rampa e franja da mata em perspectiva.
    def trilha(x,y):
        l=interp(y,[(0,279),(148,217),(291,163),(387,123),(620,78),(760,10)])
        r=interp(y,[(0,344),(180,418),(286,555),(346,598),(388,451),(589,515),(831,361)])
        v=min(x-l,r-x)
        k=.084*sin(.04*x-.023*y)+.1*cos(.145*x+.067*y)+.06*cos(.18*y)
        return min(.97,max(.011,.64+v/102+k-.47*max(0,(y-646)/149)))
    trilhos(w,h,trilha,lambda x,y:y>53+6*cos(.031*x),True)
    # Dois conjuntos independentes de contenção, separados pelo recuo central.
    parede=[(382,49),(379,110),(424,163),(466,194),(531,228),(594,250),(652,275)]
    cotovelo=[(466,398),(488,455),(514,512),(554,568),(592,622),(634,652)]
    contencao(parede,93,24,0,0xaaa179)
    contencao(cotovelo[:2],84,169,15,0x9f9676)
    contencao(cotovelo[1:],103,93,10,0x9f9676)
    sarjeta(cotovelo)
    sarjeta(parede)
    # Cunha de transição entre os ângulos do muro.
    tri((488,455,0),(657,470,84),(581,465,103),0x877e63)
    tri((581,465,103),(657,470,84),(658,475,116),0x998e6b)
    for k in (0,12,28):beam((581,465,103+k),(657,470,84+k),1.4,ferro)
    # Fundações sombreadas nos intervalos entre as paredes e a rocha.
    for linha in (parede,cotovelo):
        for a,b in zip(linha,linha[1:]):
            quad((*a,-.31),(*b,-.31),(801,b[1],-.31),(801,a[1],-.31),0x52623c)
    paredao([(396,-50),(433,136),(476,150),(560,188),(626,220),(717,248)],
            204,41,-16)
    paredao([(727,273),(692,476),(667,561),(679,708),(486,780),(483,910)],
            164,94,4)
    paredao([(-57,196),(89,173),(137,121),(193,74),(213,41),(195,-34)],97,-53,-9)
    for x,y,r in [(38,125,72),(110,154,63),(132,129,29),(190,106,31),
                  (187,140,28),(51,232,83),(120,174,44),(180,159,21),(20,12,39)]:
        macico(x,y,r,.62*r,1.56*r,0x8d634a)
    floresta([(113,220),(128,284),(89,412),(40,463),(9,560)])
    franja([(128,188),(138,351),(67,512),(12,601)],1.02,1.18)
    franja([(630,470),(581,561),(627,719)])
    tree(66,328,1.53,.87)
    tree(-12,447,1.61,.88)
    tree(666,645,1.93,.87)
    tree(686,787,1.85,.94)
    floresta([(662,382),(631,577),(648,716)],0,1.77)
    # Leito compactado, terraços curtos e sulcos de enxurrada descontínuos.
    for x,y,r in [(14,558,13),(95,396,11),(365,89,6),(99,360,13),
                  (574,467,9),(535,688,23),(508,741,33)]:
        pedra(x,y,.02,r,0x8d6545)
    for x,y in [(85,676),(80,719),(37,612),(442,628),(395,677),(419,730)]:
        for i in range(133):
            dx,dy=u(-38,38),u(-20,20)
            grass(x+dx,y+dy,u(.21,1.06),u(.76,1.13),.04)
    orientacao(276,55,.72)
    salvar('panorama2',w,h)


if __name__=='__main__':
    descida()

