"""GCAN07 (42), área de aterrissagem. python -B pc/canion7.py."""
from canion6 import *


def leito():
    norte=[(-20,28),(115,35),(176,58),(237,63),(296,69),(358,98),
           (402,132),(452,165),(498,178),(526,210),(570,257),(601,314),(660,393)]
    sul=[(-19,169),(42,216),(92,232),(80,292),(91,354),(142,390),(192,445),
         (238,453),(321,465),(389,450),(463,425),(524,395),(583,360),(614,321),(690,354)]
    # A rota contorna a reentrância a oeste. O centro arenoso recebe o
    # personagem que caiu de GCAN08 e continua livre para a animação.
    setor(norte,sul,640,512,0xf2c68b)
    for i in range(5):
        x=592+i*21
        pedra(x,248+i*28,-3,u(20,31),23,u(192,289),pick(rochas))
    for i in range(28):
        x=u(291,506)
        y=curva(norte,x)-12
        r=u(8,28)
        pedra(x,y,0,r*1.25,r*.62,r*1.56,pick(rochas))
    for x,y in [(55,82),(381,172),(524,326),(194,377),(398,404)]:
        for j in range(9):
            grass(x+u(-9,9),y+u(-5,5),u(.48,.84),.97,.36)
    # Redemoinhos de areia finos ao vento.
    for j in range(23):
        a,b=u(105,496),u(203,346)
        r=u(21,46)
        for i in range(13):
            t=u(-1,1)
            x=a+r*t
            y=b+sin(t*1.7)*3+u(-2,2)
            tri((x-2,y,.88),(x+u(3,9),y-.44,.88),(x+2,y+.65,.88),pick([0xe7b572,0xfbd296,0xffe1ae]))


if __name__=="__main__":
    inicio(7)
    leito()
    salvar("canion7",640,512)

