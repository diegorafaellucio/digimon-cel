"""GIAS09 · Mirante de Leomon. Marcos de 83 e 85 junto às duas placas."""
from savana0 import *


def sinal(x,y,w,h,ang,cor):
    def p(a,b,z):return x+a,y+ang*a+z,h-b
    casco(p,-w/2,0,w,h,-5,5,ferro)
    metal(p,-w/2+3,4,w-6,h-7,.3,cor,2)
    for a in (-w/2+2,w/2-2):
        for b in (3,h-4):ponto(p(a,b,1.76),1.48,zinco)
    shadow(x,y,.15,w*.72,6,.51)
    return p


def marcos():
    p=sinal(267,125,58,63,.022,0xe7c878)
    ponto(p(0,19,4),4.1,tinta)
    for a,b in [((-10,25),(10,25)),((0,25),(0,35)),((0,35),(9,46)),((0,35),(-9,46))]:
        beam(p(*a,4),p(*b,4),2.2,ferro)
    cabo([p(19*cos(j*tau/32),31+22*sin(j*tau/32),6) for j in range(33)],2.2,0xc13f38)
    beam(p(13,15,7),p(-13,47,7),2.6,0xc13f38)
    p=sinal(557,251,61,86,.32,grafite)
    for a,c in [(-2,gelo),(-16,ouro)]:
        quad(p(a,13,2),p(a+9,13,2),p(a+28,42,2),p(a+19,42,2),c)
        quad(p(a,72,2),p(a+9,72,2),p(a+28,42,2),p(a+19,42,2),c)
    tri(p(-23,27,2),p(-9,42,2),p(-23,58,2),fogo)
    # Ferragens do marco de pedra atrás das setas.
    for k in range(3):
        box(503+k*6,194+6*k,2.6,76,9,5,0xd4b678,-.21)
        for i in (-1,1):porca(503+k*6+34*i,194+6*k-7*i,5,1.4)
    for x in (477,502):
        box(x,204,6,11,32,6,terra,-.21)
    roldana(440,176,0,9,14,grafite)


def mirante():
    w,h=768,640
    ceu(w,h,88)
    # O céu fica distante para não receber a sombra da copa em primeiro plano.
    for off in range(0,len(scene._faces),40):
        for k in (4,16,28):
            y,z=struct.unpack_from('<ff',scene._faces,off+k)
            struct.pack_into('<ff',scene._faces,off+k,y-160,z-200)
    morros(w,117)
    trilha=estrada((92,.64,[(306,102),(270,222),(369,338),(446,466),(657,536),(798,601)]),
                   (52,.45,[(379,363),(478,298),(541,306)]))
    relva(w,h,trilha,lambda x,y:y>107+.00062*(x-332)**2+5*sin(x*.041))
    acacia(311,115,1.34,-19,111)
    for x,y in [(10,162),(79,139),(175,133),(565,139),(734,148)]:
        acacia(x,y,.26,7,87)
    talude((587,205,84,33,69),(688,258,89,56,88),(774,248,57,68,113),
           (693,311,82,29,31),(748,404,71,57,67),(636,349,52,32,24),
           (790,469,47,45,45),(-9,268,43,44,77),(14,347,32,32,115),
           (-11,471,38,72,143),(42,573,32,31,71),(91,596,61,32,40),
           (29,618,48,49,66),(177,637,41,49,68))
    marcos()
    for x,y,r in [(404,155,6),(411,158,9),(424,149,8),(15,208,18),(638,314,11),(544,333,9)]:
        brita(x,y,r)
    for x,y in [(29,214),(44,208),(15,234),(659,324),(621,316),(614,340),(448,147)]:
        bush(x,y,.71,.96)
    boca((745,213,49),(716,261,96),16)
    cano([(648,213,46),(632,215,96),(609,206,108),(596,201,82)],9.7)
    cano([(682,424,0),(684,421,33),(699,402,54),(749,374,59)],7)
    cano([(161,592,56),(185,594,68),(206,576,62)],8)
    for x in (164,178,188,206,209):barra(x,611,29,x+u(-6,6),610,u(68,85),1.4)
    for x in (82,87,91,214,231):barra(x,606,21,x+8,609,u(61,87),2.33)
    for x in range(-17,229,23):
        for y in range(623,673,18):
            bush(x,y+u(-11,13),u(.79,1.28),u(.86,1.03))
    salvar('savana9',w,h)


if __name__=='__main__':
    mirante()

