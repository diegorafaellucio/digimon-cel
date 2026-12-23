"""MAYO11. Terraço do Túnel da Broca sobre o pesqueiro."""
from mata10 import *


def escavacao():
    # A entrada 111 chega pela esquerda, com o trilho alinhado aos pés.
    fundo=0x242035
    for x,y,z,w,d,h,c in [(113,281,34,153,32,165,fundo),(121,304,151,147,13,64,ferro),
                           (121,311,152,138,4,55,0x182839),(35,303,78,13,22,161,aco),
                           (202,303,78,13,22,161,aco),(127,293,205,53,16,43,aco)]:
        box(x,y,z,w,d,h,c)
    for j in range(5):box(127,302,191+j*7,48,3,3,ferro)
    for i in range(12):
        # Desbaste em perspectiva até a soleira, à frente do arenito.
        x=44+i*12
        y=316-9*sin(i*.25)
        quad(p(x,y,67),p(x+12,y,67),p(x+12,223,115),p(x,223,115),tint(fundo,u(.85,1.08)))
    for i in range(6):
        beam(p(48+2*i,312-i*6,72),p(182-2*i,304-i*5,74),1,0x3e3643)
    for j in (0,1):
        beam((54,351+j*19,1),(187,299+j*19,1),1.81,aco)
        for i in range(8):
            box(68+16*i,355-6*i,.45,3,24,.8,casca,-.27)
    for i in range(8):box(122,295+i*3,4+i*2,138-4*i,4,1.7,0x423948)
    # Símbolo da broca e setas na caixa luminosa.
    def v(x,y):return (x,315,(315-y)/.8)
    tri(v(74,178),v(74,208),v(123,192),0xc0ed68)
    for i in (0,1,2):
        beam(v(79+i*11,181+i*3),v(85+i*11,206-i*4),1.83,0x41663e)
    for j in (0,1):
        x=138+j*22
        beam(v(x,180),v(x-12,193),3.17,menta)
        beam(v(x-12,193),v(x,204),3.17,menta)
    for j in (-1,1):
        porca(119+62*j,315,133,2.8)
        porca(119+62*j,315,171,2.8)
    beam((200,308,0),(200,308,95),3.62,ferro)
    box(200,310,74,14,9,29,escuro)
    for i in (0,1):
        ball(200,316,66+i*14,4.9,3,5,[0x9a3032,0x7bffa5][i],9,4)
    for i in range(3):cylinder(120,310,93+i*4,3+i*2,5,aceso)
    # Área isolada do desabamento. O caixote está atrás da célula 51.
    quad(p(345,329,114),p(526,340,114),p(504,252,188),p(372,246,188),fundo)
    for i in range(7):
        pedra(375+21*i,309,0,u(14,24),12,u(8,30),pick(pedras))
    for i in (382,474):
        cano([(i,326,128),(i+21,266,205),(i+57,259,212)],11,aco)
    for i in [361,443,526]:
        cylinder(i,336+112,140,2.4,42,bronze)
        ball(i,336+112,182,3.4,2,3.4,ouro)
    for x in [361,443]:
        for j in range(10):
            def v1(k):return x+8.2*k,336+112,182-14*sin(k*pi/10)
            beam(v1(j),v1(j+1),1.55,mel,6)
    box(407,447,171,48,22,42,casca)
    for i in (-1,1):box(407+19*i,447,172,3,24,46,ferro)
    box(407,459,178,12,1,10,ouro)


def tunel():
    campo([(-14,591),(155,511),(340,556),(798,624),(798,680),(-14,680)],
          lambda x,y:mix(0xf6df9f,quintal(x,y),(x+sin(.038*y)*15-127)/110),z=-53)
    base=[(-22,448),(85,403),(185,407),(222,412),(310,425),(407,452),(594,480),(692,514),(796,528)]
    sul=[(-25,356),(85,303),(188,304),(286,318),(364,325),(514,346),(575,368),(693,375),(801,363)]
    campo(base+sul[::-1])
    borda(base,362,0x94614a)
    borda(sul,502,0x8b6548,True)
    alto=[(207,168),(337,178),(465,181),(585,202),(710,208)]
    campo(alto+[(741,133),(284,99)],z=205)
    for x in range(233,709,24):
        pedra(*p(x,curva(alto,x)+107,49),u(22,40),17,107,0x896047)
    mata([(332,149,.77),(442,156,.81)],205)
    moitas([(269,157),(379,158),(497,179),(521,177)],.92,205)
    for x,y in [(349,304),(377,301),(494,303),(551,329),(605,349),(689,348),(748,345)]:
        pedra(x,y,0,41,20,u(51,133),pick(pedras))
    mata([(752,355,1.17),(-22,267,1.11)])
    moitas([(256,301),(673,354),(716,356),(763,348)])
    escavacao()
    # Faixa inferior em perspectiva, como na vista seguinte do MAP.
    posto(283,561,-43)
    placa(612,615,-43)
    cano([(244,527,-43),(249,425,-22),(297,410,-14)],8)
    cano([(423,472,-32),(380,487,-26),(363,579,-39)],5,aco)


if __name__=="__main__":
    inicio(11)
    tunel()
    salvar("mata11",768,640)
