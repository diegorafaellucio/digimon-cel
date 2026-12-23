"""Gera pacote pessoal sem cartões, configurações ou outros dados do jogador."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from hashlib import sha256
from os import replace

base=Path(__file__).resolve().parents[1]
nome='Digimon World Cel 3'
exe=base/(nome+'.exe')
assert exe.read_bytes()==(base/'local/engine/target/release/DigimonWorldsReCompiled.exe').read_bytes()
arquivos=[exe,base/'portable.txt']
arquivos.extend(sorted((base/'licencas').glob('*')))
arquivos.extend(sorted((base/'cenarios').glob('*.mesh')))
arquivos.extend(sorted((base/'cenarios').glob('*.rgba')))
arquivos.append(base/'cenarios/atores.bin')
mapas=sorted((base/'cenarios/mapas').glob('*.cel'))
assert len(mapas)==242
arquivos.extend(mapas)
arquivos.extend(base/'local/disc'/('Digimon World (USA).'+s) for s in ['cue','bin'])
alvo=base/(nome+'.zip')
tmp=base/'local'/('pacote-v3.tmp')
with ZipFile(tmp,'w',ZIP_DEFLATED,compresslevel=2) as f:
    for p in arquivos:
        assert p.is_file() and p.stat().st_size>0,p
        f.write(p,nome+'/'+p.relative_to(base).as_posix())
    f.writestr(nome+'/INICIAR.txt',"""Extraia a pasta completa e abra Digimon World Cel 3.exe.
Setas para andar. X confirma. S abre o menu. Enter inicia.
F8 alterna o visual. F11 abre a tela cheia. Esc pausa.
Para preservar seu progresso, guarde a pasta data criada no primeiro uso.
Este pacote de uso local inclui o disco fornecido pelo jogador.
""")
with ZipFile(tmp) as f:
    assert f.testzip() is None
    assert not any('/data/' in s for s in f.namelist())
    print(len(f.namelist()),'arquivos verificados')
replace(tmp,alvo)
with alvo.open('rb') as fp:
    total=sha256()
    for bloco in iter(lambda:fp.read(1024*1024),b''):total.update(bloco)
print(alvo,total.hexdigest())
alvo.with_suffix('.zip.sha256').write_text(total.hexdigest()+'  '+alvo.name+'\n')

