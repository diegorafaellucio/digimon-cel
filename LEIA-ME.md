# Digimon World Cel

## Versão nativa para Windows

Abra [Digimon World PC.exe](pc/Digimon%20World%20PC.exe). O programa usa os recursos da pasta `pc` e grava um progresso próprio. A campanha desta prévia é curta. Para conhecer os controles, as áreas disponíveis e as diferenças em relação ao original, consulte [o guia de PC](pc/LEIA-ME.md).

[Antes e depois](pc/Comparar.html) · [Progresso por região](pc/Comparar.html#progresso) · [Combate em tempo real](pc/testes/combate-ilha.png) · [Academia Verde](pc/testes/academia.png) · [Escala no visor](pc/testes/porte-38.png)

## Prévia 4 para uso local

Salve seu progresso e feche a versão anterior. Abra [Digimon World Cel 4 - Previa.exe](Digimon%20World%20Cel%204%20-%20Previa.exe) nesta pasta. A prévia lê o mesmo disco e os mesmos cartões da versão 3. Para voltar, feche a prévia e abra a versão 3. Cada executável carrega o seu arquivo de personagens, `atores4.bin` ou `atores.bin`.

[Comparar os três lotes](Revisao.html#novos) · [Agumon no visor](Estudo.html#3) · [MetalGreymon azul](Estudo.html#12) · [Seadramon gigante](Estudo.html#134) · [Agumon na partida](previas/estudo/Agumon-partida.png)

### O que mudou nesta prévia

- **[Abertura](Abertura.html)**. O título e os botões usam [SVGs](src/abertura-svg/titulo.svg) rasterizados antes da compilação para a saída de 1280 × 960. O motor lê a seleção e as cores da transição antes de desenhar a interface. [Antes e depois da transição](previas/abertura/transicao.png). As linhas 1 e 3 mostram o problema, as linhas 2 e 4 mostram a correção. O intervalo preto durante o carregamento do disco continua presente.
- **[Cenários](Cenarios.html)**. A margem do lago, a costa, a clareira e a academia se somam às quatro áreas anteriores. Use **Só 3D**. Há oito modelos próprios em nove fundos, pois a abertura reutiliza a área da cidade. Os outros 233 fundos do catálogo têm relevo. A [academia](previas/malhas/treino-jogo.png) e a [margem](previas/malhas/margem-jogo.png) foram verificadas em partida. A costa e a clareira foram conferidas no renderizador sem personagens.
- **[Som](Som.html)**. F9 alterna entre a reprodução original e a aprimorada. O ajuste da saída estéreo afeta tanto a música quanto os efeitos, mantendo a duração e a afinação. A preferência fica salva na configuração da prévia. No comparador, use A e B para alternar entre as duas versões no mesmo instante.

**Uso local.** O ZIP da versão 3 inclui o disco em BIN/CUE. Os visores Modelos e Estudo incorporam os modelos e as texturas do disco. Os dados em cenarios também contêm material derivado do jogo. Mantenha os arquivos locais até obter as autorizações necessárias para distribuir conteúdo de terceiros. A prévia 4 não criou outro pacote com o disco.

## Versão 3

No Windows, abra **Digimon World Cel 3.exe**. O cel shading já vem ligado. Use **F8** para alternar com o visual original sem reiniciar a partida.

[Abertura](Abertura.html) · [Menus](Menus.html) · [Cenários](Cenarios.html) · [Comparar dez cenas](Comparar.html) · [Ver o vídeo lado a lado](previas/Em-movimento.mp4) · [Catálogo dos Digimon](Catalogo.html) · [Explorar os modelos 3D](Modelos.html)

## Visor e redesenho da versão 4

A [revisão dos modelos](Revisao.html) contém seis vistas por registro, métricas de geometria e links para as referências. O [visor experimental](Estudo.html) abre o Greymon. Use **Pose inicial** e **Ver malha** para inspecioná-lo. **Cor sem luz**, **Normais**, **Volumes** e **Grade UV** separam os componentes do desenho. O controle de inspeção afeta o lado direito.

As 175 fichas são registros do disco, incluindo repetições. Há 135 correspondências no [índice de Time Stranger](https://digimon-story.mtwildwood.net/digimon/stats/) e 40 fontes alternativas. O registro 149 corresponde ao MetalMamemon. A variante azul do MetalGreymon aparece em 12, 136 e 179. A arte do [Golemon do PlayStation](https://wikimon.net/Golemon_%28PS%29) tem referência separada.

Nesta etapa, 79 de 175 registros receberam desenho individual, contando variantes e repetições de 54 nomes. Faltam 96 registros (54,9%). O filtro **Redesenhados na versão 4** os separa na revisão. No visor, escolha **Comparar com a versão 3** e **Próximo redesenhado**. Use a mesma câmera nos dois lados para conferir as mudanças. O jogo usa o nível intermediário da malha e luz própria. Algumas expressões, detalhes de material e a pose da cauda do Greymon podem variar entre o visor e a partida. As vistas pertencem aos modelos gerados aqui, sem importar malhas ou texturas de outro jogo. A topologia exata e as áreas ocultas não podem ser determinadas pelas imagens do site.

Os testes do estudo encontraram zero índices inválidos, normais fora do comprimento esperado e coordenadas UV fora da faixa. Há faces sem área em 14 registros, inclusive extremidades de mechas, tampas de superfícies e partes animadas. A incidência aparece em cada ficha para orientar a revisão individual. Resultados em [diagnóstico da versão 3](local/modelos/diagnostico.json) e [diagnóstico do estudo](local/modelos/diagnostico4.json).

Nas 175 fichas, o diagnóstico amostrou 14.375 poses de 4.794 clipes. Nos 79 registros com redesenho individual, são 6.466 poses em 2.156 clipes. Uma pose pode ter interseções locais, como na barba e no colar do Leomon, mesmo com o teste de geometria aprovado. A validação em partida cobre o início até o primeiro combate. A campanha completa e todos os encontros ainda precisam de revisão.

### Gerar a prévia no ambiente local

As [alterações da versão 4 no motor](src/digimon-cel-4.patch) partem do mesmo código-base da versão 3. O motor local já está atualizado. Para recompilar o lote, execute `node src/partida.mjs --estudo` e depois `.\src\compilar.ps1` no PowerShell. Para atualizar o visor e o catálogo, rode na ordem `node src/estudo/diagnostico.mjs`, `node src/estudo/gerar.mjs`, `node src/estudo/vistas.mjs`, `node src/estudo/fichas.mjs` e `node src/estudo/testar.mjs`.

Para regenerar a folha de vetores, rode `python -B src/vetores.py` com Pillow, fontTools e resvg-py. O gerador cria os SVGs e o arquivo local `menu.vet`. Confira as transições com `python -B src/testar-piscada.py` e o comparador de som com `node src/verificar-som.mjs`. Os geradores em `src/maps` para as quatro áreas novas são `margem.py`, `costa.py`, `clareira.py` e `treino.py`. Execute cada um em um processo separado antes de recompilar a prévia.

## Controles

| Ação | Tecla |
|---|---|
| Andar e navegar | Setas |
| Confirmar e interagir (✕) | X |
| Abrir o menu do jogo ou voltar (△) | S |
| Círculo e quadrado | C e Z |
| Start e Select | Enter e Backspace |
| L1 e R1 | A e D |
| L2 e R2 | Q e E |
| Pausar ou continuar | Esc |
| Alternar o visual | F8 |
| Alternar entre som original e aprimorado na prévia 4 | F9 |
| Gerenciar mods | F10 |
| Tela cheia | F11 |
| Capturar imagem | F12 |

## Instalação portátil e progresso

O jogo funciona sem internet. Para jogá-lo em outra pasta, extraia [o pacote portátil](Digimon%20World%20Cel%203.zip) inteiro. O pacote inclui o disco local, o executável, os cenários e as licenças. Não inclui cartões de memória, configurações pessoais nem o código do projeto. Se você já está jogando uma versão anterior, salve e feche a partida antes de trocar o executável. Os executáveis desta pasta compartilham os mesmos cartões. Mantenha o BIN e o CUE do disco juntos em `local/disc`. O arquivo `cenarios/atores.bin` reúne as malhas 3D usadas na partida e deve permanecer na pasta `cenarios`.

Salve pelo próprio jogo. Os cartões de memória ficam em `data/saves/dw1` e as capturas em `data/screenshots`. Para guardar o progresso, feche o jogo e copie a pasta `data`.

## O que mudou na partida da versão 3

- O jogo usa os modelos refinados do visor quando a pose e a câmera correspondem ao personagem na tela. As cenas compatíveis passam de 320 × 240 para 1280 × 960, com contornos, luz em faixas suaves e sombras coloridas. As animações e a câmera vêm do jogo.
- Na versão 3, o exterior e o interior da casa de Jijimon, a praça de File City e a área do primeiro combate na floresta foram refeitos em 3D. Nos demais cenários indexados, o motor usa uma malha de relevo calculada sobre a pintura do disco. A projeção é fixa e as luzes acompanham as paletas do jogo. Os 242 fundos do [catálogo](Cenarios.html) incluem variações e MGEN17, sem ID correspondente na tabela da versão americana. TWNA01 e TOPN01 usam a mesma área modelada em 3D na partida. Se uma malha falhar na leitura ou a câmera divergir do tamanho esperado, o motor aproveita a imagem do disco.
- O título e o menu principal têm uma nova pintura da ilha. Os menus de arquivo usam a versão noturna. As duas pinturas foram criadas com a ferramenta integrada imagegen. Consulte as [instruções para a arte diurna](previas/abertura/Ilha-dia.txt) e [noturna](previas/abertura/Ilha-noite.txt).
- O teclado, o relógio, o inventário, os perfis, o treino e parte das conversas e indicadores de combate ganharam uma interface com Nunito Sans. O jogo continua em inglês. A pausa está em português. Os exemplos de inventário cheio foram preparados em memória na sessão de teste, sem gravar seus cartões.
- O retrato do parceiro usa a nova malha quando a projeção confere com o modelo. Os vídeos e sprites que preservam a arte do disco recebem tratamento de bordas em telas compatíveis. A grade de edição das técnicas, miniaturas da coleção e telas não identificadas podem conservar a aparência original. Use **F8** para comparar ou contornar falhas visuais.

## Galeria e visor 3D da versão 3

Em [Comparar.html](Comparar.html), use as setas ou as teclas **1 a 9** e **0** para escolher a cena. Pressione **D** para arrastar o divisor ou **L** para ver as imagens lado a lado.

No [catálogo](Catalogo.html), busque pelo nome ou número e clique na miniatura para abrir o modelo. O filtro separa 14 registros com escultura própria e 161 com a malha original refinada. O total inclui versões repetidas. As setas **←** e **→** trocam o modelo no visor. **Só o novo** amplia a versão atualizada e **Comparar** recupera a visão lado a lado.

Abra [Modelos.html](Modelos.html) em um navegador com WebGL 2. Há **178 modelos e 4.843 clipes de animação**. Arraste para girar, use a roda do mouse para aproximar e pressione **Espaço** para pausar. Ajuste **Detalhe** e use **Ver malha** para examinar os triângulos.

**Cartoon 3D** vem ligado. Os 175 registros de Digimon recebem materiais e detalhes de olhos conforme a espécie. As 14 malhas esculpidas à mão incluem [oito bebês](previas/Bebes.png), [Drimogemon](previas/Drimogemon-360.mp4) (38 e 158), [NiseDrimogemon](previas/NiseDrimogemon.png) (79), [Patamon e Tsukaimon](previas/Asas.png) (31 e 151 para Patamon, 96 para Tsukaimon).

[Agumon e SnowAgumon](previas/Agumon-cartoon.png) preservam o formato da primeira versão com nova pintura e olhos redesenhados. Cada um usa 44.160 triângulos no detalhe máximo do visor e 11.040 [na partida](previas/Agumon-partida.png).

[Gabumon e Psychemon](previas/Gabumon.png) ganharam novos detalhes no emblema, no chifre e nas garras. Durante a partida, o emblema pode se deslocar um pouco nas torções fortes do tronco.

**Escala com treinador** mostra a altura da pose inicial em porcentagem da altura do treinador. A comparação usa unidades do jogo, sem conversão para metros. Os links externos exigem internet e priorizam as referências visuais de *Time Stranger* quando disponíveis.

## Testes e créditos

O teste de geometria verificou os três níveis de detalhe. No nível intermediário, foram amostradas 14.522 poses ao longo dos 4.843 clipes dos 178 modelos. Os resultados por modelo ficam em `local/modelos/validacao.json`.

Em 16 pontos da abertura ao primeiro combate, os estados do console e os comandos da GPU coincidiram byte a byte com os da versão de referência. O teste incluiu exploração, menus e perfis. Três testes do renderizador verificaram a projeção, a pintura de Agumon e a rejeição de dados inválidos. Ainda falta conferir todos os modelos em movimento na partida, as evoluções e o restante da campanha.

A base é [Digimon Worlds Re:Compiled v1.13.11](https://github.com/Jack-The-Gamer/DigimonWorldsReCompiled/releases/tag/v1.13.11), com OpenBIOS do projeto PCSX-Redux. O visor usa Three.js. Consulte as [licenças](licencas/), as [alterações no motor](src/digimon-cel.patch), a [direção de arte](src/modelos/DIRECAO-DE-ARTE.md) e os [scripts de geração e testes](src/).


