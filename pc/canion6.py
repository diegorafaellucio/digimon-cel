"""GCAN06, estação baixa do cânion (41). python -B pc/canion6.py."""
from canion2 import *


def falha(pts):
    for a,b in zip(pts,pts[1:]):
        beam((*a,.26),(*b,.26),1.46,vinho,5)
        beam((a[0]+2,a[1],.39),(b[0]+2,b[1],.39),.54,areia,4)
    for x,y in pts[2:-1:2]:
        beam((x-9,y+2,.78),(x+9,y-2,.78),1.38,aco,5)
        for i in [-7,7]:cylinder(x+i,y-.28*i,1,1.95,1.03,ferro,8)


def setor(norte,sul,w,h,cor):
    fundo(w,h)
    chao(norte+list(reversed(sul)),cor,22)
    borda(norte,382,0xb4603a,True)
    borda(sul,310,0xb9673c)
    for x in range(-24,w+44,30):
        y=curva(norte,x)
        pedra(x,y-28,0,u(18,33),21,u(101,294),pick(rochas))
        shadow(x,y,.45,u(27,39),9,.54)
    for _ in range(w//2):
        x=u(0,w)
        y=curva(norte,x)
        q=u(1,6.43)
        pedra(x,y+u(-7,6),0,q*1.4,q*.79,q*.81,pick(rochas))


def estacao():
    norte=[(-24,268),(47,186),(87,179),(139,168),(207,171),(267,160),
           (298,146),(343,139),(389,134),(431,131),(460,165),(506,177),
           (536,232),(589,254),(626,244),(672,225),(793,227)]
    sul=[(-22,690),(301,670),(327,592),(305,502),(363,471),(409,419),
         (454,425),(502,453),(639,482),(722,473),(795,476)]
    setor(norte,sul,768,640,0xd69958)
    borda([(-6,226),(12,304),(30,438),(48,556),(21,640)],114,0x83442f,True)
    for j in range(11):
        y=293+j*36
        pedra(4,y,0,u(19,44),u(13,26),u(45,81),pick(rochas))
    # Desabamento junto ao caminho oriental; a pedrinha retirada pelo
    # evento 81 não é parte permanente da moldura do elevador.
    for _ in range(102):
        x=u(490,618)
        y=curva(norte,x)+u(-11,9)
        s=u(3,16)
        pedra(x,y,0,s*1.41,s*.82,s*1.21,pick(rochas))
    for x,y in [(540,241),(504,186),(608,259),(185,158),(168,173)]:
        box(x,y,16,31,18,32,0xa66442,.64)
        porca(x,y+11,19,2.61)
    elevador(339,145,.98,-.14)
    for j in [-1,1]:
        x=337+44*j
        beam((x,139,2),(x,139,156),4.22,ferro,9)
        beam((x,139,154),(x+38*j,129,269),4.22,ferro,9)
        for z in (15,110,147):cylinder(x,139,z,5.58,4.6,bronze)
    for i in range(7):
        box(352,157+3.5*i,.54,53,3.57,.61,0x8f7c6d,-.27)
    for x in [334,347,360,373]:
        cylinder(x,168-(x-353)*.18,.91,1.7,.49,aco,7)
    falha([(106,182),(119,209),(140,224),(151,245),(164,267),(155,299),(159,323),(133,351),(87,389)])
    falha([(38,233),(93,285),(119,322),(133,351)])
    for x,y in [(180,189),(310,157),(457,211),(523,279),(611,273),(699,256),(408,399),
                (297,547),(119,512),(154,403)]:
        for i in range(14):
            grass(x+u(-12,12),y+u(-7,7),u(.41,.9),1,.19)


if __name__=="__main__":
    inicio(6)
    estacao()
    salvar("canion6",768,640)

