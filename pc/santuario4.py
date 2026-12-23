"""ICSA04, ponte do abismo. Gerar com python -B pc/santuario4.py.

A trilha marcada muda de direção três vezes sobre o desfiladeiro.
A entrada inferior 51 e a escada superior 52 ficam no mesmo plano.
"""
from santuario import *


def ponte():
    abismo(640,768)
    # Paredões independentes cortados pela fenda. Os degraus azuis são
    # estratos das paredes, abaixo da lâmina da passarela.
    for q,z,c in [
        ([(-34,-40),(628,-34),(584,45),(235,242),(126,377),(-14,385)],-8,lago),
        ([(-16,-20),(543,-20),(186,155),(218,219),(84,288),(-12,297)],78,gelo),
        ([(-44,213),(83,153),(109,296),(36,435),(-45,444)],-57,lago),
        ([(-21,291),(49,266),(78,328),(39,411),(-25,477)],2,bruma),
        ([(656,164),(689,656),(550,605),(508,457),(540,337),(508,291)],-73,placa),
        ([(656,312),(668,532),(580,463),(548,371)],-21,gelo),
        ([(364,801),(598,568),(681,657),(683,823)],-7,gelo)]:
        laje(q,c,z,590,passo=21)
    for x,y,z,s in [(185,108,78,1.29),(117,124,78,.82),(80,206,78,.61),
                    (121,367,-8,.84),(591,406,-21,1.36),(645,397,-21,1.7),
                    (627,688,-7,1.63),(552,683,-7,.81),(637,305,-73,1.38)]:
        geodo(x,y,z,s)
    q=[(8,566),(299,371),(229,323),(365,248),(313,214),(577,77),
       (641,99),(441,218),(510,250),(396,332),(456,372),(100,662)]
    via(q,c=0x659dbc)
    rota=[(62,601),(372,373),(314,330),(433,250),(379,216),(593,94)]
    for a,b in zip(rota,rota[1:]):
        faixa(a,b,.61,26,0x85b9ca)
        faixa(a,b,.68,21,0x6395b4)
        faixa(a,b,.71,1.3,aura)
        comprimento=hypot(a[0]-b[0],a[1]-b[1])
        for j in range(1,int(comprimento/22)):
            x,y=entre(a,b,22*j/comprimento)
            disco(x,y,.84,2.57,1.47,neve,8)
    for x,y in rota[1:-1]:
        disco(x,y,.87,16,10,placa,8)
        floco(x,y,14,neve,.92)
    for x,y in [(89,571),(587,98)]:anel(x,y,.8,26,2,mel)
    degraus((570,77),(630,96),4,-5.5,13,4.5)
    # Os espigões nascem abaixo do vão, sem invadir a rota nem os
    # encontros de Hyogamon e Gururumon.
    for x,y,z,r,h in [(75,429,-81,13,62),(52,445,-91,26,105),
                      (203,283,-110,17,92),(221,287,-120,24,124),
                      (510,413,-99,22,87),(504,500,-81,16,105),(468,617,-117,24,157)]:
        cylinder(x,y,z-322,r*1.21,330,0x324873,7,r*.89)
        cristal(x,y,z,r,h,.28*r,pick([gelo,lago,violeta]))
    salvar("santuario4",640,768)


if __name__=="__main__":
    ponte()

