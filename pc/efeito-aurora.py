"""Aurora Freeze (22). Executar python -B efeito-aurora.py [--verificar].

Lê os 9 MMD e os bancos SL/VBALL/SB da edição americana. O único PCM
adicional é SB 33, associado à idade da raiz no mixer. DW_AURORA_BASE
pode apontar para a versão de PC que contém os recursos reutilizados.
"""
from pathlib import Path
import argparse
import hashlib
import os
import runpy
import json
import re
import numpy as np

pc=Path(__file__).resolve().parent
base=Path(os.environ.get('DW_AURORA_BASE',pc)).resolve()
audio=runpy.run_path(str(base/'efeito-estatua.py'))
canion=audio['canion']
unpack=audio['unpack']

def nomes_mixer():
    texto=(pc/'src/som.rs').read_text(encoding='utf8')
    ordem='EFEITOS GINASIO ESTATUA MEGALO ODOR AGUA MAGMA PERFUME TOSS NUVEM GIGA GIGA_EFE INVERNO VENTO GIRO AGULHA MERGULHO FEIXE FURACAO LASER ESTATICA VENENO TEMPESTADE TREMAR LAGRIMA ARREMESSO AURORA'
    nomes=[]
    for grupo in ordem.split():
        bloco=texto.split('const '+grupo+': ',1)[1].split('];',1)[0]
        nomes.extend(re.findall(r'"([^"]+)"',bloco))
    assert nomes[339]=='veneno-efe-7' and nomes[342]=='tempestade-efe-30'
    assert nomes[351]=='aurora-efe-33'
    return nomes


def conferir_vozes(disco,exe,g,nomes):
    fichas=json.loads((base/'recursos/dados/combate.json').read_bytes())['especies']
    bancos={1:disco['SOUND/VHB/SL.VHB'],4:disco['SOUND/VHB/VBALL.VHB']}
    slots={(1,0,72):26, (1,0,75):9, (4,21,54):304, (4,22,54):71,
           (4,31,54):262, (4,31,55):263, (4,46,54):305, (4,48,55):191,
           (4,55,54):307, (4,55,55):265, (4,69,54):309, (4,69,55):313}
    clipes=[]
    eventos={}
    usados=set()
    for ator,ficha in enumerate(fichas):
        if 22 not in ficha['golpes']:
            continue
        clipe=46+ficha['golpes'].index(22)
        cod=exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(bytes(1)).decode()
        ossos,=unpack('I',exe,0x9ceb4+52*ator+20)
        mmd=disco[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p,=unpack('I',mmd,4)
        n=unpack('H',mmd,p+unpack('I',mmd,p+4*clipe)[0])[0]&0x7fff
        clipes.append([ator,clipe,n])
        eventos[ator]=[]
        for q,som in audio['efeitos'](mmd,ossos,clipe):
            assert 1<=q<=n and som in (268,271,1078,1079)
            chave=canion['voz'](exe,ator,som) if som>=1024 else (1,0,60+som%256)
            eventos[ator].append((q,slots[chave]))
            usados.add(chave)
    assert clipes==[[23,54,63],[24,54,63],[35,54,71],[52,52,61],[61,52,65],
                    [66,50,71],[108,51,63],[112,47,65],[115,49,71]]
    indice=pc/'recursos/dados/clipes-aurora.json'
    if indice.exists():
        assert json.loads(indice.read_bytes())==clipes
    assert eventos=={
        23:[(30,304)], 24:[(5,71),(31,71)], 35:[(11,263),(31,262)],
        52:[(1,305),(40,9),(48,9),(57,9)], 61:[(11,265),(31,307)],
        66:[(7,26),(7,9),(35,9)], 108:[(30,304)], 112:[(11,313),(31,309)],
        115:[(9,191),(31,191)]}
    assert usados==set(slots) and sum(map(len,eventos.values()))==19
    for chave,slot in slots.items():
        timbre=audio['converter'](exe,bancos,g,chave)
        assert timbre==(base/'recursos/som'/(nomes[slot]+'.pcm')).read_bytes(),slot
    print('Aurora Freeze, 9 fichas, 19 marcas MMD e 12 timbres conferidos.')


def timbre_longo(exe,sb,g):
    # Banco 8, programa 2, nota 61. O instrumento se repete entre os
    # blocos 2 e 36. Não reiniciar a predição ADPCM ou o passo de leitura.
    h,dados,fim=unpack('3I',sb,0)
    assert sb[h:h+4]==b'pBAV' and fim==len(sb)
    tabela=unpack('256H',sb,dados-512)
    p=h+0x820+2*512+32
    voz=sb[p:p+32]
    assert voz[2:8]==bytes((116,64,107,0,61,61))
    assert (sb[h+33+2*16],sb[h+36+2*16])==(127,64)
    assert unpack('H',voz,22)==(30,)
    inicio=dados+8*sum(tabela[1:30])
    assert inicio==128460 and tabela[30]*8==592
    vag=sb[inicio:inicio+592]
    assert hashlib.sha256(vag).hexdigest()=='d6536c48d9f393af51c3b90f7ff944a1813d82cf2eb5ab81c41672f9d6e0a0fe'
    assert vag[1::16]==bytes([0,2,6]+[2]*33+[3])
    nota=voz[6]
    oitava,semitom=divmod(nota-voz[4],12)
    passo=unpack('H',exe,0x128864-0x90000+32*semitom)[0] >> -oitava
    assert passo==287
    pcm,repetir=audio['amostra'](vag)
    assert repetir==56 and len(pcm)==1037
    # q1 até o início de q56 = 55 ciclos a 20 Hz. Guardar uma única
    # voz de duração limitada. Em caso de corte, o mixer encerra antes.
    n=55*32000//20
    def renderizar(voltas):
        extendido=bytearray(vag[:32]+vag[32:]*voltas)
        for k in range(voltas):
            extendido[32+560*k+1]=6 if k==0 else 2
            extendido[32+560*k+545]=3 if k==voltas-1 else 2
        amostras,inicio=audio['amostra'](extendido)
        assert inicio==56 and len(amostras)==57+980*voltas
        assert np.array_equal(amostras[:1036],pcm[:-1])
        assert not np.array_equal(amostras[1036:1064],pcm[56:84])
        convertido=canion['converter'](g,amostras[:-1],passo,voz[2]/127)
        assert len(convertido)>12+4*n
        return convertido[:12+4*n]
    # Uma repetição suplementar não pode alterar o trecho tocado.
    saida=renderizar(9)
    assert saida==renderizar(10)
    assert unpack('4s2I',saida,0)==(b'PCM1',32000,0)
    voz_pcm=np.frombuffer(saida[12:],dtype='<i2').reshape(n,2)
    assert np.array_equal(voz_pcm[:,0],voz_pcm[:,1])
    assert np.all(np.max(np.abs(voz_pcm[:,0].reshape(55,1600)),axis=1)>100)
    return saida

def gerar(verificar):
    with audio['DISC'].open('rb') as f:
        disc=audio['Disc'](f)
        exe=disc['SLUS_010.32']
        bt=disc['BTL_REL.BIN']
        sb=disc['SOUND/VHB/SB.VHB']
        efe=disc['ETCHI/EFEDAT.EFE'][22*20480:23*20480]
        assert unpack('I',efe,0x30)==(278,)
        for p,codigo in ((0xF6C,33),(0x1088,30),(0x1180,7)):
            assert unpack('HiH',efe,p)==(0xCD0A,codigo,0x1C0E)
        assert unpack('I',bt,0x19420)==(0x24010021,)
        assert unpack('II',bt,0x19438)==(0x0c0318dd,0x24040008)
        # SB 33 é associado à raiz por BTL_REL. Quando ela fica
        # inativa, a rotina de limpeza encerra o canal antes do fim do PCM.
        assert unpack('I',bt,0x19468)==(0x0c031926,)
        assert unpack('I',bt,0x121bc)==(0x0c031936,)
        nomes=nomes_mixer()
        g=canion['gauss']()
        conferir_vozes(disc,exe,g,nomes)
        for cod,nome in [(30,'tempestade-efe-30'),(7,'veneno-efe-7')]:
            atual=audio['converter'](exe,{8:sb},g,(8,cod//16,60+cod%16))
            assert atual==(base/'recursos/som'/(nome+'.pcm')).read_bytes()
        som=timbre_longo(exe,sb,g)
        assert hashlib.sha256(som).hexdigest()=='404b5cb9997d514bb3dd72d0a336dcdc0a809ba3bfc196e5f26b23ece1728091'
    arq=pc/'recursos/som/aurora-efe-33.pcm'
    if verificar:
        assert som==arq.read_bytes()
    else:
        arq.parent.mkdir(exist_ok=True,parents=True)
        arq.write_bytes(som)
    print('Aurora Freeze, SB 30 e 7 reaproveitados, SB 33 com laço por 55 ciclos, 88000 quadros.',hashlib.sha256(som).hexdigest())

if __name__=='__main__':
    arg=argparse.ArgumentParser()
    arg.add_argument('--verificar',action='store_true')
    gerar(arg.parse_args().verificar)
