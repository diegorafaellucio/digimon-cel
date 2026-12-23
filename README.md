# Digimon World no PC

Projeto pessoal de fã para Windows de 64 bits. A implementação nativa fica em [pc/](pc/). O projeto também preserva os estudos anteriores de cel shading, animação, cenários e interface.

Este repositório privado guarda o código-fonte, os geradores e os testes. **Um clone precisa dos recursos da instalação local para compilar.** A imagem do disco, os recursos do jogo, as partidas salvas e os executáveis ficam fora do Git.

## Onde começar

| Caminho | Conteúdo |
| --- | --- |
| [pc/src/main.rs](pc/src/main.rs) | Entrada da versão nativa em Rust |
| [pc/LEIA-ME.md](pc/LEIA-ME.md) | Controles, mecânicas e histórico de validação da prévia |
| [pc/testes/](pc/testes/) | Medições usadas nos testes e índices das galerias |
| [src/](src/) | Ferramentas de modelagem, mapas, menus, áudio e patches das prévias anteriores |
| [LEIA-ME.md](LEIA-ME.md) | Documentação das prévias Cel e dos visores |
| [licencas/](licencas/) | Licenças e créditos dos componentes de terceiros |

As galerias e alguns links dos documentos antigos apontam para capturas, relatórios e mídias que só existem no ambiente de desenvolvimento.

## Restaurar o ambiente da versão nativa

Guarde uma cópia local dos arquivos abaixo junto à versão correspondente do código. Em um clone novo, restaure-os nos mesmos caminhos antes de executar o Cargo.

- `pc/recursos/` contém os arquivos que o Rust incorpora durante a compilação e os que o jogo lê durante a partida.
- `pc/src/*.in` contém as tabelas locais de efeitos, poses e iluminação. Nesta revisão são 29 arquivos.
- `pc/src/origem_estatica.rs` é um módulo gerado por `pc/origem-estatica.mjs`.

Os arquivos `.in` são incluídos como fonte Rust. Use apenas a cópia local de confiança. Para preservar seu progresso, faça backup separado de `pc/cartao*.json` e `pc/progresso.json`. Os saves são opcionais para a compilação.

Com Rust e as ferramentas de compilação do Windows instalados, execute na raiz em PowerShell.

```powershell
cargo check --manifest-path pc/Cargo.toml --release --locked --tests
cargo test --manifest-path pc/Cargo.toml --release --locked
```

Para instalar uma nova compilação em `pc/Digimon World PC.exe`, use `.\pc\COMPILAR.ps1`. A opção `-Testar` executa também os testes de módulos e o percurso de validação. A opção `-Offline` requer as dependências já disponíveis no cache. O script reconhece a instalação de Rust em `local/cargo` e `local/rustup`, quando presente.

## Ferramentas e dados locais

Os geradores de poses em `pc/origem-*.mjs` aceitam `--verificar` para comparar os dados locais sem regravá-los. Exigem a mídia de trabalho em `local/disc/` e os dados auxiliares da instalação. Os oito arquivos `pc/src/*_efeito.in` devem ser preservados junto com os recursos. O repositório não contém uma rotina para recriar todos os recursos do zero.

Os estudos antigos em `src/` usam ferramentas de Python e Node.js. Alguns módulos procuram Three.js 0.180.0 e esbuild 0.25.11 em `local/vale-do-vento/node_modules/`. A prévia Cel 4 usa o [Re:Compiled v1.13.11](https://github.com/Jack-The-Gamer/DigimonWorldsReCompiled/tree/v1.13.11) com [o patch local](src/digimon-cel-4.patch). A árvore desse motor é mantida separadamente.

Antes de enviar alterações, confira `git status --short` e `git diff --cached --stat`. A raiz e `pc/` também recebem arquivos da instalação. Por isso, o [arquivo de exclusões](.gitignore) seleciona explicitamente os tipos de arquivo e as pastas que entram no Git nesses dois locais.
