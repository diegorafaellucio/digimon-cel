"""Travessia de Shellmon. Gerar GCAN04 e GCAN04_2 com python -B pc/canion4.py."""
from canion2 import *
from arvores import _tuft


def ilha(alta):
    # A plataforma sobe junto com o contrapeso. O lado nordeste ganha
    # um recorte para deixar visíveis as células 51 da ponte superior.
    if alta:
        perfil=[(7,169),(53,107),(116,71),(177,60),(201,67),(208,115),(240,148),
                (297,182),(326,254),(296,316),(224,342),(156,331),(98,342),(26,293)]
        cx,cy=152,182
        rx,ry=54,34
    else:
        perfil=[(51,291),(77,243),(139,198),(220,180),(276,189),(319,231),(346,318),
                (338,390),(260,424),(178,423),(106,413),(76,374)]
        cx,cy=189,288
        rx,ry=45,28
    borda([*perfil,perfil[0]],389,0xad6737,False,11)
    chao(perfil,0x94b344,17)
    area=shp.Polygon(perfil)
    shp.prepare(area)
    for _ in range(6320):
        x,y=u(0,355),u(42,435)
        if not shp.contains_xy(area,x,y):continue
        r=hypot((x-cx)/rx,(y-cy)/ry)
        if r<1.18 or alta and hypot(x-93,y-199)<22:continue
        grass(x,y,u(1.1,2.6),u(.75,1.21),.29)
        if rng.random()<.046:flowers(x,y,u(.65,1.12),pick([0xffeb8b,0xfffae1,0xffbb48]),.32)
    for _ in range(218):
        x,y=u(0,355),u(42,435)
        if not shp.contains_xy(area,x,y) or area.exterior.distance(shp.Point(x,y))>12:continue
        if alta and (x>185 and y<177 or hypot(x-93,y-199)<25):continue
        s=u(4,11)
        _tuft(x,y,s*.69,s,s*.7,s,pick([0x72ae38,0x70b041,0x518f37]),.54,True)
    # Borda de calcário e poças concêntricas em profundidade crescente.
    fase=[u(.94,1.08) for _ in range(39)]
    for j,(r,c) in enumerate([(1.17,0xd7b854),(1.08,0xf1cd82),(1,0x7cdec6),(.89,0x3dc4bb),
                               (.75,0x229baf),(.54,0x2181a1),(.34,0x286f8c)]):
        z=.89+j*.093
        def v(i):
            a=tau*i/39
            return cx+rx*r*cos(a)*fase[i],cy+ry*r*sin(a)*fase[i],z
        for i in range(39):
            tri(v(i-1),v(i),(cx,cy,z),tint(c,u(.91,1.08)))
    for i in range(89):
        a=u(0,tau)
        k=u(.15,.96)
        x,y=cx+rx*cos(a)*k,cy+ry*sin(a)*k
        tri((x-3,y,1.66),(x+4,y-.21,1.66),(x+.53,y+.67,1.66),pick([0x7ae7ce,0xbeeecf,0x55c3c8]))
    for j in range(13):
        x,y=cx+rx*cos(j*.5)*1.08,cy+ry*sin(j*.5)*1.08
        if not alta or x>116:pedra(x,y,.84,4.91,2.34,2.13,0xd6b065)


def gerar(alta):
    inicio(4)
    fundo(640,768)
    # Colunas distantes, com uma garganta vertical atrás da ponte longa.
    for i in range(5):
        x=456+41*i
        z=-131-16*i
        y=124+31*i
        pedra(*p(x,y,z),49,45,139,pick(rochas))
    ilha(alta)
    # A rocha e as placas dos corredores permanecem idênticas após o resgate.
    rng.seed(39127)
    savana5.rng.seed(12739)
    gramado._rng.seed(471)
    mesa([(208,73),(222,43),(275,20),(358,14),(383,48),(402,92),(396,136),
          (364,163),(293,171),(237,128),(210,100)],0xebbe7a,18)
    mesa([(374,331),(401,293),(455,272),(527,270),(572,298),(596,331),
          (610,385),(595,418),(597,472),(568,499),(491,505),(432,482),
          (396,454),(370,405)],0xe6aa65,19)
    mesa([(128,429),(213,429),(267,453),(311,475),(328,502),(301,578),(269,637),
          (223,685),(181,712),(108,726),(54,687),(54,617),(63,581),(44,514),(81,466)],
         0xeab471,21)
    ponte((294,31),(355,34),(380,-19),(316,-21),11)
    ponte((288,140),(359,103),(492,285),(419,312),32)
    ponte((256,464),(299,544),(466,464),(419,385),24,.96)
    ponte((63,667),(168,686),(116,813),(10,794),16)
    for x,y in [(227,77),(381,112),(532,294),(390,382),(539,477),(163,447),(70,618),(251,537)]:
        for i in range(14):
            grass(x+u(-8,8),y+u(-5,6),u(.48,.94),.94,.31)
    salvar("canion4" if alta else "canion4b",640,768)


if __name__=="__main__":
    gerar(True)
    gerar(False)

