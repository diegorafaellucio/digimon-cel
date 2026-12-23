"""MIHA04A · Encosta do túnel fechado. Mesma clareira de MIHA04B."""
from panorama0 import *


def contencao(linha,h,dx,dy,c=0xb3a481):
    # Sapatas, vãos de concreto, marcas de escoamento e arame nas cabeceiras.
    for j,(a,b) in enumerate(zip(linha,linha[1:])):
        x,y=a
        vx,vy=b[0]-x,b[1]-y
        def p(k,t,s=0):
            return x+vx*k+dx*t-s,y+vy*k+dy*t+s*.15,h*t
        for z0,z1,k in [(0,.08,.62),(.08,.16,.79),(.16,.64,.91),
                        (.64,.67,.69),(.67,.97,1.09),(.97,1,1.21)]:
            quad(p(0,z0),p(1,z0),p(1,z1),p(0,z1),tint(c,k))
        quad(p(0,1),p(1,1),p(1,1,-14),p(0,1,-14),tint(c,1.12))
        for t in (0,1):
            quad(p(t,1),p(t,1,-14),p(t,0,-14),p(t,0),0x655344)
            beam(p(t,0,.5),p(t,1,.5),1.4,0x55493f)
        for k in (.21,.77):
            boca(p(k,.43,-2),p(k,.43,2),2.48,0x887449)
            tri(p(k-.043,.42,.4),p(k+.04,.42,.4),p(k-.017,.07,.4),0x6a782e)
        for _ in range(16):
            k,r=u(.06,.94),u(.06,.91)
            tri(p(k,r,.23),p(k+.032,r,.23),p(k+.019,r+.04,.23),tint(c,u(.58,1.19)))
        for t in (0,1):
            beam(p(t,1,-4),p(t,1+36/h,-4),2.72,ferro)
            ponto(p(t,1+36/h,-4),3.06,cobre)
        for z in (9,20,29):beam(p(0,1+z/h,-4),p(1,1+z/h,-4),.56,grafite)
        for i in range(8):
            ax,ay,z=p(u(.08,.92),1,-7)
            grass(ax,ay,u(1,1.42),.87,z)
        if j%2==0:
            ax,ay,z=p(.54,1,-8)
            bush(ax,ay,.72,.98,z)
        shadow(x,y,.21,18,16,.46)


def abrigo():
    # O sanitário é visto de lado, com a frente apontando para a clareira.
    p=lambda a,b,z:(34+a-.18*b,295+b+.13*a,z)
    casco(p,-93,0,108,123,0,4,grafite)
    for k in (0,113):
        casco(p,-97,k,115,9,0,102,0x958878)
        casco(p,11,k-1,8,11,0,102,zinco)
        casco(p,8,k-3,14,15,0,11,ferrugem)
        for z in (15,56,85):ponto(p(19,k+4,z),1.3,ouro)
    casco(p,-98,-8,125,138,102,6,ferrugem)
    for k in range(0,119,16):
        casco(p,-97,k-3,116,15,108,2,0xac9a78)
        casco(p,-97,k,116,2,110,.62,0xe1c492)
    for a in (13,22):
        for b in (4,112):porca(*p(a,b,111),1.98)
    x,y,_=p(-12,65,0)
    cylinder(x,y,5,13,21,cromo,18,21)
    ball(x,y,29,23,15,5,0xfff3d7,21,6)
    # Fila de azulejos junto ao gatilho de acesso 120.
    for i in range(7):
        placa(p,22,i*15+10,15,14,0xbebf98,.32)
        placa(p,23,i*15+11,12,11,0xe3d6a6,.41)


def escavacao():
    # Lintel diagonal. A passagem em si fica plana desde a área 51 até a 112.
    p=lambda a,b,z:(706+z+b*.19,409+a*1.05+b*.12,b)
    casco(p,-7,0,110,102,1,48,tinta)
    metal(p,2,5,89,89,-3,ferro,6)
    placa(p,6,4,81,83,breu,-5)
    for a in (-14,96):
        casco(p,a,0,12,118,-12,34,0x89452f)
        for b in (6,37,68,97):ponto(p(a+5,b,-13),2.65,zinco)
    casco(p,-16,100,127,14,-14,51,cobre)
    for a in range(-11,108,14):placa(p,a,99,6,16,ouro,-15)
    for d in range(6):
        a=8+d*13
        placa(p,a,81,8,7,lima,-10)
        tri(p(a,78,-11),p(a+10,78,-11),p(a+5,70,-11),verde)
    for i in range(7):
        placa(p,5+i*12,0,11,.7,zinco,-11)
        box(667,423+12*i,.55,41,11,.87,grafite)
        for x in (655,668,681):box(x,423+12*i,1.03,2,9,.25,tinta)
    cano([(752,463,32),(729,431,81),(699,415,118),(674,390,140),(632,346,133)],12,zinco)
    cano([(768,523,94),(709,546,78),(697,548,47),(723,536,17)],14,0x816056)
    for y in (411,501):
        tubo(699,y,1,7,49,ferro)
        for z,c in ((0,zinco),(9,lima),(19,zinco),(41,lima),(48,ouro)):
            cylinder(699,y,z,7.7,3,c,15)
    for a in (-19,104):boca(p(a,101,15),p(a,100,-12),7)


def encosta(aberta=False):
    w,h=768,640
    base=estrada((61,.37,[(66,-28),(129,107),(303,211),(405,396),(490,444)]),
                 (69,.44,[(220,386),(305,263),(489,176),(717,8)]))
    def caminho(x,y):
        v=max(base(x,y),1.45-((x-708)/109)**2-((y-5)/83)**2)
        if aberta:v=max(v,1.41-((x-673)/177)**2-((y-452)/58)**2+.09*cos(.18*x))
        return v
    trilhos(w,h,caminho)
    # Duas trilhas do norte permanecem ligadas antes e depois das escavações.
    for x,y,s in [(324,36,1.12),(395,42,1.33),(497,25,1.12),(7,177,.95),(3,231,.99),
                  (786,462,1.16),(-44,666,1.25)]:
        tree(x,y,s,.86)
    floresta([(253,37),(318,55),(371,81),(488,51),(551,10)])
    floresta([(0,135),(41,163),(35,233)])
    floresta([(28,613),(103,611),(192,584),(298,561),(496,578),(559,551)])
    franja([(207,17),(312,60),(381,85),(496,53),(555,22)])
    franja([(50,591),(91,591),(217,555),(347,541),(494,539)])
    for x,y,r in [(3,35,13),(6,89,18),(175,12,19),(216,14,14),(535,343,16),
                  (552,328,26),(591,266,26),(497,361,8),(102,606,18)]:
        pedra(x,y,0,r,0x845742)
    contencao([(601,235),(639,194),(671,149),(706,122),(778,77)],65,81,22)
    paredao([(836,352),(738,356),(682,320),(624,317),(590,312),
              (580,337),(595,368),(650,388),(707,401),(807,411)],169,88,0)
    paredao([(919,626),(817,637),(744,650),(661,685),(579,727),(543,819)],224,46,2)
    for x,y,s in [(579,272,.94),(519,319,.87),(550,372,.63),
                  (546,294,.94),(581,400,.84),(729,203,1.48),(786,101,1.45)]:
        bush(x,y,s,.88)
    abrigo()
    # O paredão abre espaço para os tubos apenas na versão B.
    if aberta:
        paredao([(594,591),(692,582),(763,559),(841,553)],41,64,0)
        escavacao()
    else:
        paredao([(713,694),(602,599),(591,517),(614,415),(591,361),(746,303),(834,277)],198,46,6)
        macico(737,516,94,83,106,0x8b5842)
        macico(675,482,49,53,102,0x8c6549)
        franja([(578,443),(588,481),(555,530)])
    salvar('panorama4b' if aberta else 'panorama4a',w,h)


if __name__=='__main__':
    encosta()

