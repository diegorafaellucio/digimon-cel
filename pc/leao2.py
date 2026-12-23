"""Galeria do santuário, LEOM02. Gerar com python -B pc/leao2.py."""
from leao1 import (abismo,pedra_antiga,cristal,ferro,musgo,jade,calcario,
                   escuro,osso,peltre,ouro,luz,marfim,p,inicio,salvar,u,pick)
from canion2 import borda,pedra,chao
from scene import box,beam,ball,shadow,tint,quad,tri
from math import sin,cos,tau
import scene, struct


def parede(perfil):
    borda(perfil,279,0x243634,True,9)
    for i in range(len(perfil)-1):
        a,b=perfil[i],perfil[i+1]
        for j in range(3):
            x=a[0]+(b[0]-a[0])*j/3
            y=a[1]+(b[1]-a[1])*j/3
            c=tint(pick((0x344844,0x345746,0x274637,0x29343d)),u(.61,1.14))
            r=u(8,19)
            pedra(x,y-8,.41,r,r*.53,u(31,92),c)
            shadow(x,y,.2,r*1.31,r*.66,.51)
            for k in range(5):
                t=u(1.73,5.37)
                pedra(x+u(-8,8),y+u(-3,6),.4,t,t*.7,t*.83,c)
        if i%2:
            for j in range(12):
                x=a[0]+u(-17,17)
                cristal(x,a[1]-6,u(92,159),u(2.04,8),u(32,84),
                        pick((0x079459,0x349f45,0x27ce6a)),True)


def leao2():
    inicio(114)
    abismo(640,256)
    # O estrangulamento entre a borda viva e o vazio é o corredor
    # de volta à escultura. A saída 111 acompanha o recuo à esquerda.
    perfil=[(-11,31),(54,39),(92,53),(73,73),(49,86),(116,108),
            (146,101),(174,86),(244,78),(325,98),(393,92),(554,149),
            (510,184),(439,211),(364,265),(292,238),(241,217),(202,226),
            (158,214),(115,184),(48,164),(56,139),(5,126),(-9,111)]
    tracos=[[(60,99),(106,115),(168,122),(181,141),(209,150),(237,151)],
            [(85,116),(129,137),(174,145),(191,169),(254,181)],
            [(212,93),(229,111),(262,121),(276,137),(356,155),(387,189)],
            [(242,101),(260,114),(347,124),(367,137),(435,155),(453,148)]]
    for j in range(4):
        tracos.append([(239-11*j,206),(276-11*j,172),(331-11*j,173),
                       (355-11*j,193),(405-11*j,198)])
        tracos.append([(174+8*j,191),(220+8*j,141),(262+8*j,144),
                       (327+8*j,176),(373+8*j,177)])
    pedra_antiga(perfil,0xa4996e,tracos,16)
    # A rocha sob o patamar desce até a névoa e tem cristais próprios.
    for i in (15,24,42,57,81,95,112,125,144,158,172,181,198,221):
        if i<61:y=112+i*.43
        else:y=116+i*.48
        for k in range(3):
            cristal(i+u(-4,4),y+u(12,20),-2,u(3,8),u(25,84),0x15a85b,True)
    tunel=[(338,110),(408,65),(434,29),(524,18),(589,118),
           (557,158),(481,166),(404,156)]
    corte=len(scene._faces)
    chao(tunel,0x9f612e,17)
    for i in range(corte,len(scene._faces),40):
        for k in (8,20,32):
            z=struct.unpack_from('<f',scene._faces,i+k)[0]
            struct.pack_into('<f',scene._faces,i+k,z+1.21)
    # Dos dois lados do túnel o limite escuro preserva o vão útil da
    # célula 110 e as chegadas de (476,114) e (108,130).
    parede([(224,75),(257,87),(278,92),(334,109),(382,91),(419,61),(445,18)])
    parede([(538,19),(570,28),(601,56),(581,134),(633,175),(680,184)])
    for x,y in [(275,78),(311,87),(238,74),(368,84),(556,139),(591,148)]:
        for i in range(6):
            a=i*tau/6
            cristal(x+8*cos(a),y+4*sin(a),1,u(2,5),u(7,26),pick((jade,0x17bf69)))
    # Paredão na frente do plano da câmara. Altura negativa evita
    # cobrir Drimogemon e o objeto de cena em (192,204).
    borda([(355,262),(418,203),(494,172),(560,157),(611,171),(679,192)],
          271,0x233539,False,9)
    for x in range(383,696,17):
        y=max(228,373-(x-340)*.84)
        pedra(*p(x,y,-80),u(21,44),21,u(12,54),pick((0x18312d,0x3d4843,0x304436)))
    for x in range(32,185,7):
        y=138+x*.5
        cristal(x,y+4,0,u(2.7,6),u(18,42),0x28d46f,True)
    salvar('leao2',640,256)


if __name__=='__main__':
    leao2()

