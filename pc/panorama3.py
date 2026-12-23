"""MIHA03 · Jardim das esferas, bifurcação de Centarumon e Unimon."""
from panorama0 import *


def tampa(x,y,r):
    shadow(x+1,y+.3,.09,r*1.3,r*.85,.36)
    cylinder(x,y,.16,r,.52,ferro,25)
    cylinder(x,y,.69,r*.92,.21,0xad7351,25)
    ring(x,y,1,r*.87,.8,bronze,24)
    for j in range(5):
        a=tau*j/5
        def p(a,r):return x+cos(a)*r,y+.68*sin(a)*r,1.02
        quad(p(a+.09,r*.19),p(a+.54,r*.79),p(a+1.75,r*.79),p(a+1.25,r*.19),0xc99165)
        porca(*p(a+.52,r*.62),.84)
    porca(x,y,1.14,2.34)


def jardim():
    w,h=768,640
    manchas=[(268,152,72,54,.11),(319,202,99,59,.61),(396,225,90,62,.06),
             (390,323,85,136,.21),(407,436,51,143,-.32),(431,501,47,55,.41)]
    def solo(x,y):
        f=max(1.29-((x-a)/rx)**2-((y-b-k*(x-a))/ry)**2 for a,b,rx,ry,k in manchas)
        f+=.12*sin(.113*x+.028*y)+.16*cos(.045*x-.072*y)
        return min(1,max(.02,f))
    trilhos(w,h,solo)
    # Interseção do paredão mais baixo com a estrada de terra. A pequena
    # placa antecede as duas saídas. Ambos os lados permanecem abertos.
    paredao([(231,-34),(314,49),(389,86),(491,21),(531,-24)],72,17,-4)
    paredao([(-29,160),(12,155),(36,114),(84,37),(128,-32)],139,-35,-4)
    orientacao(408,111,.69)
    tomada(351,302,1.27,-.48)
    tampa(310,422,21)
    # Duas ilhas no centro, frutos em forma de esfera na borda escarpada,
    # com as raízes expostas apoiadas acima da clareira.
    linhas=[[(398,76),(477,45),(532,20)],[(751,21),(725,88),(672,132),(748,167)],
            [(785,358),(684,376),(613,443)],[(-18,224),(-29,274),(39,387),(66,484)],
            [(50,497),(102,542),(228,551),(276,649)]]
    for linha in linhas:
        franja(linha,1.46,1.14)
        for a,b in zip(linha,linha[1:]):
            n=max(1,round(hypot(a[0]-b[0],a[1]-b[1])/47))
            for j in range(n):
                x,y=entre(a,b,j/n)
                arbusto_orbital(x,y,rng.randint(2,4),u(.91,1.42))
    for x,y in [(415,92),(672,127),(754,127),(596,421),(72,452),(197,581)]:
        esporo(x,y,45,13,0xe18abd)
        broto(x+11,y,1.08)
    for x,y in [(145,582),(-3,236),(748,83),(655,394)]:
        orbita(x,y,33,22,0x6b4261,True)
    for x,y,s in [(641,604,1.43),(745,535,1.65),(785,698,1.79),
                  (536,690,1.11),(660,778,1.77),(-14,709,1.55)]:
        tree(x,y,s,u(.76,1.01))
    for i in range(5):
        d=i*27
        floresta([(496+d,587),(595+d,483),(729+d,398)],d*.12,1.43)
    floresta([(111,631),(193,622),(253,660)],0,1.49)
    franja([(569,434),(521,536),(480,621)])
    salvar('panorama3',w,h)


if __name__=='__main__':
    jardim()

