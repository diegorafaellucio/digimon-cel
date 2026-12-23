"""Meltdown (7). Executar python -B efeito-meltdown.py [--verificar].

Confere as marcas dos 11 MMD e os sons de EFE 263 na edição americana.
Somente SB 22 acrescenta um PCM. DW_MELTDOWN_BASE pode apontar para o
diretório da versão de PC com os recursos reutilizados e os leitores.
"""
from pathlib import Path
import argparse
import hashlib
import os
import runpy
import json
import re

pc=Path(__file__).resolve().parent
base=Path(os.environ.get('DW_MELTDOWN_BASE',pc)).resolve()
audio=runpy.run_path(str(base/'efeito-estatua.py'))
canion=audio['canion']
unpack=audio['unpack']

def nomes_mixer():
    texto=(pc/'src/som.rs').read_text(encoding='utf8')
    ordem='EFEITOS GINASIO ESTATUA MEGALO ODOR AGUA MAGMA PERFUME TOSS NUVEM GIGA GIGA_EFE INVERNO VENTO GIRO AGULHA MERGULHO FEIXE FURACAO LASER ESTATICA VENENO TEMPESTADE TREMAR LAGRIMA ARREMESSO AURORA MELTDOWN'
    nomes=[]
    for grupo in ordem.split():
        bloco=texto.split('const '+grupo+': ',1)[1].split('];',1)[0]
        nomes.extend(re.findall(r'"([^"]+)"',bloco))
    assert nomes[318]=='giro-efe-2' and nomes[326]=='mergulho-efe-6'
    assert nomes[352]=='meltdown-efe-22'
    return nomes


def conferir_vozes(disco,exe,g,nomes):
    fichas=json.loads((base/'recursos/dados/combate.json').read_bytes())['especies']
    bancos={1:disco['SOUND/VHB/SL.VHB'],4:disco['SOUND/VHB/VBALL.VHB']}
    slots={(1,0,72):26, (1,0,73):16, (1,0,75):9, (1,1,60):10, (1,1,64):38,
           (4,5,54):286, (4,12,54):196, (4,12,55):197, (4,19,54):288,
           (4,32,54):328, (4,41,55):329, (4,50,54):206, (4,53,54):290, (4,53,55):272}
    clipes=[]
    eventos={}
    usados=set()
    for ator,ficha in enumerate(fichas):
        if 7 not in ficha['golpes']:
            continue
        clipe=46+ficha['golpes'].index(7)
        cod=exe[0xa3b44+ator*8:0xa3b44+(ator+1)*8].rstrip(bytes(1)).decode()
        ossos,=unpack('I',exe,0x9ceb4+52*ator+20)
        mmd=disco[f'CHDAT/MMD{ator//30}/{cod}.MMD']
        p,=unpack('I',mmd,4)
        n=unpack('H',mmd,p+unpack('I',mmd,p+4*clipe)[0])[0]&0x7fff
        clipes.append([ator,clipe,n])
        eventos[ator]=[]
        for q,som in audio['efeitos'](mmd,ossos,clipe):
            assert 1<=q<=n and som in (268,269,271,272,276,1078,1079)
            chave=canion['voz'](exe,ator,som) if som>=1024 else (1,som%256//16,60+som%16)
            eventos[ator].append((q,slots[chave]))
            usados.add(chave)
    assert clipes==[[5,52,57],[12,48,61],[21,52,61],[36,52,49],[47,50,61],
                    [56,53,86],[59,50,74],[88,49,61],[113,47,49],[136,47,61],[174,46,86]]
    assert sum(n for _,_,n in clipes)==706
    assert eventos=={
        5:[(21,286)], 12:[(10,196),(41,197),(58,16)], 21:[(37,288),(42,9)],
        36:[(17,328),(43,38)], 47:[(41,329),(51,16),(57,16)],
        56:[(13,206),(42,26),(45,26),(47,26),(78,10)],
        59:[(8,9),(10,290),(39,272),(50,9)], 88:eventos[47], 113:[],
        136:eventos[12], 174:eventos[56]}
    assert usados==set(slots) and sum(map(len,eventos.values()))==31
    for chave,slot in slots.items():
        timbre=audio['converter'](exe,bancos,g,chave)
        assert timbre==(base/'recursos/som'/(nomes[slot]+'.pcm')).read_bytes(),slot
    print('Meltdown, 11 fichas, 31 marcas MMD e 14 timbres conferidos.')


def conferir_agenda(efe):
    # A chamada de criação em +974 antecede o primeiro passo do filho.
    eventos=runpy.run_path(str(base/'verificar-impactos.py'))['eventos']
    assert unpack('I',efe,0x30)==(263,)
    assert unpack('I',efe,0)[0]+52==0x884
    assert unpack('HiH',efe,0x974)==(0xCD0A,22,0x1C0E)
    for q in range(1,8):
        chamadas,fim=eventos(efe,0x920,q)
        assert fim==(q==7)
        assert [c for c in chamadas if c[1]==0x94c]==([(0x936,0x94c)] if fim else [])
    sons=[(q,22)]
    for idade in range(1,42):
        chamadas,fim=eventos(efe,0x97e,idade)
        assert fim==(idade==41)
        for p,api in chamadas:
            if api==0x1c:
                op,codigo,chamada=unpack('HiH',efe,p-6)
                assert op==0xcd0a and chamada==0x1c0e
                sons.append((q+idade-1,codigo))
    assert sons==[(7,22),(23,2),(27,22),(31,6)]
    print('EFE 263, chamadas SB por ciclo',sons)


def gerar(verificar):
    with audio['DISC'].open('rb') as f:
        disc=audio['Disc'](f)
        exe=disc['SLUS_010.32']
        sb=disc['SOUND/VHB/SB.VHB']
        conferir_agenda(disc['ETCHI/EFEDAT.EFE'][7*20480:8*20480])
        nomes=nomes_mixer()
        g=canion['gauss']()
        conferir_vozes(disc,exe,g,nomes)
        for cod,slot in [(2,318),(6,326)]:
            atual=audio['converter'](exe,{8:sb},g,(8,cod//16,60+cod%16))
            assert atual==(base/'recursos/som'/(nomes[slot]+'.pcm')).read_bytes()
        som=audio['converter'](exe,{8:sb},g,(8,1,66))
        assert unpack('4s2I',som,0)==(b'PCM1',32000,0)
        assert len(som)==12+4*61763
        assert hashlib.sha256(som).hexdigest()=='4854726eafb80e9f7fdb74b8aa32e0367764c28c2303131415cdeb277aede853'
    arq=pc/'recursos/som/meltdown-efe-22.pcm'
    if verificar:
        assert som==arq.read_bytes()
    else:
        arq.parent.mkdir(exist_ok=True,parents=True)
        arq.write_bytes(som)
    print('Meltdown, SB 2 e 6 reaproveitados, SB 22 com 61763 quadros.',hashlib.sha256(som).hexdigest())


if __name__=='__main__':
    arg=argparse.ArgumentParser()
    arg.add_argument('--verificar',action='store_true')
    gerar(arg.parse_args().verificar)
