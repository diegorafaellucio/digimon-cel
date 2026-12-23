# Digimon World Cel previews

[Project overview](README.md) · [Native PC guide](pc/README.md) · [Art direction](src/modelos/ART-DIRECTION.md)

This guide covers local builds and experiments. The executables, galleries and recordings named here live in the original development environment. The repository contains the source and tools. Names and counts below describe each preview at the time it was tested.

## Native Windows preview

Run `pc/Digimon World PC.exe` with the resources in the `pc` directory. The native application keeps its own save data. The early preview covered a short campaign route. See the [PC manual](pc/LEIA-ME.md) for controls, available areas and differences from the original.

Open [the comparison gallery](pc/Comparar.html) locally to see [progress by region](pc/Comparar.html#progresso). The local images for real-time combat, Green Gym and viewer scale are `pc/testes/combate-ilha.png`, `pc/testes/academia.png` and `pc/testes/porte-38.png`.

## Cel 4

Save your progress and close the previous build. Run `Digimon World Cel 4 - Previa.exe` from the project root. This preview uses the same disc and memory cards as Cel 3. To switch back, close Cel 4 and open Cel 3. Each executable loads its own character file, `atores4.bin` or `atores.bin`.

In the local gallery, use `Revisao.html#novos` to compare the three batches. The study viewer opens Agumon at `Estudo.html#3`, blue MetalGreymon at `Estudo.html#12` and giant Seadramon at `Estudo.html#134`. The gameplay comparison for Agumon is `previas/estudo/Agumon-partida.png`.

### Changes in this preview

- **Opening sequence.** In `Abertura.html`, the title and buttons use [SVG artwork](src/abertura-svg/titulo.svg) rasterized before compilation for 1280 × 960 output. The engine reads the current selection and transition colors before drawing the interface. In `previas/abertura/transicao.png`, rows 1 and 3 show the old transition and rows 2 and 4 show the fix. A black interval remains while the disc loads.
- **Environments.** The lakeshore, coast, clearing and gym join the previous four areas. Select the 3D-only filter in `Cenarios.html`. Eight custom models cover nine backgrounds because the opening reuses the city. The other 233 backgrounds use relief meshes. The gym and lakeshore were checked in gameplay, as shown in `previas/malhas/treino-jogo.png` and `previas/malhas/margem-jogo.png`. The coast and clearing were checked in the renderer without characters.
- **Sound.** Press **F9** to switch between original and enhanced playback. The stereo adjustment affects music and effects while preserving pitch and duration. The preview saves the setting. In `Som.html`, use **A** and **B** to compare the same point in both versions.

Keep the local files private. The Cel 3 archive contains the BIN/CUE disc image. The model and study viewers embed models and textures from the disc, and `cenarios/` includes game-derived material. Cel 4 did not create another archive containing the disc.

### Reviewing the models

The local review page, `Revisao.html`, presents six views per entry, geometry metrics and reference links. The experimental viewer, `Estudo.html`, opens on Greymon. Use the initial pose and wireframe controls to inspect the mesh. Unlit color, normals, volumes and the UV grid isolate different aspects of the design. The inspection control affects the right side.

The 175 records include duplicate disc entries. Of these, 135 match the [Time Stranger index](https://digimon-story.mtwildwood.net/digimon/stats/) and 40 use other sources. Entry 149 is MetalMamemon. Blue MetalGreymon appears at 12, 136 and 179. [PlayStation Golemon](https://wikimon.net/Golemon_%28PS%29) has a separate art reference.

At this stage, 79 of 175 entries had individual redesigns, including variants and duplicates across 54 names. The remaining 96 entries accounted for 54.9%. Use the Cel 4 redesign filter in the review. In the viewer, compare with Cel 3 and step through the redesigned models. Match the cameras on both sides. The game uses the intermediate mesh and its own lighting, so facial expressions, material details and Greymon's tail pose may differ from the viewer. The views show locally generated models. No meshes or textures were imported from another game. Reference images cannot establish exact topology or hidden surfaces.

The study found no invalid indices, out-of-range UV coordinates or normals of unexpected length. Fourteen records had zero-area faces, including hair tips, surface caps and animated parts. Each entry lists these findings for individual review. See the local reports `local/modelos/diagnostico.json` and `local/modelos/diagnostico4.json`.

The diagnostic sampled 14,375 poses across 4,794 clips for all 175 entries. The 79 individually redesigned entries accounted for 6,466 poses across 2,156 clips. Geometry checks can pass even when parts intersect, as with Leomon's beard and collar. Gameplay validation for this preview ran from the opening through the first battle. The full campaign and all encounters still needed review.

### Regenerating Cel 4 locally

The [Cel 4 engine patch](src/digimon-cel-4.patch) uses the same base revision as Cel 3. With the patched engine and local resources in place, rebuild the batch in PowerShell, then refresh the viewer and catalog in this order.

```powershell
node src/partida.mjs --estudo
.\src\compilar.ps1
node src/estudo/diagnostico.mjs
node src/estudo/gerar.mjs
node src/estudo/vistas.mjs
node src/estudo/fichas.mjs
node src/estudo/testar.mjs
```

To regenerate the vector sheet, install Pillow, fontTools and resvg-py, then run `python -B src/vetores.py`. The generator writes SVG files and the local `menu.vet`. Check transitions with `python -B src/testar-piscada.py` and the audio comparison with `node src/verificar-som.mjs`. For the four new environments, run `margem.py`, `costa.py`, `clareira.py` and `treino.py` from [src/maps](src/maps/) in separate processes before recompiling.

## Cel 3

On Windows, launch `Digimon World Cel 3.exe`. Cel shading is on by default. Press **F8** to switch to the original visuals during play.

Local references include the opening (`Abertura.html`), menus (`Menus.html`), environments (`Cenarios.html`), ten comparison scenes (`Comparar.html`), side-by-side video (`previas/Em-movimento.mp4`), character catalog (`Catalogo.html`) and 3D viewer (`Modelos.html`).

### Cel preview controls

| Action | Key |
| --- | --- |
| Move and navigate | Arrow keys |
| Confirm or interact (✕) | X |
| Open the game menu or go back (△) | S |
| Circle and square | C and Z |
| Start and Select | Enter and Backspace |
| L1 and R1 | A and D |
| L2 and R2 | Q and E |
| Pause or resume | Esc |
| Toggle graphics | F8 |
| Switch between original and enhanced sound in Cel 4 | F9 |
| Manage mods | F10 |
| Full screen | F11 |
| Screenshot | F12 |

### Portable installation and saves

The local build works offline. To use another folder, extract the entire personal `Digimon World Cel 3.zip` archive. It contains the local disc, executable, environments and licenses. It omits memory cards, personal settings and project source. Save and exit before switching executables. The Cel builds in this folder share the same memory cards. Keep the BIN and CUE together in `local/disc/` and the gameplay mesh file `cenarios/atores.bin` in `cenarios/`.

Save through the game. Memory cards are stored in `data/saves/dw1` and screenshots in `data/screenshots`. Close the game and copy `data/` to back up your progress.

### Gameplay changes in Cel 3

- The game uses refined viewer models when the pose and camera match the on-screen character. Supported scenes scale from 320 × 240 to 1280 × 960, with outlines, soft bands of light and colored shadows. Animation and camera movement come from the game.
- Jijimon's house interior and exterior, File City square and the first forest battle area were rebuilt in 3D. Elsewhere the engine calculates a relief mesh from the painted disc background. Projection is fixed and lighting follows the game palettes. The catalog's 242 backgrounds include variants and MGEN17, which lacks a matching ID in the US table. TWNA01 and TOPN01 share a 3D environment. If a mesh fails to load or the camera dimensions differ from the expected size, the engine falls back to the disc image.
- The title and main menu use a new island painting. File menus use the night version. The two paintings were created with the integrated image generation tool. The local prompts are in `previas/abertura/Ilha-dia.txt` and `previas/abertura/Ilha-noite.txt`.
- The keyboard, clock, inventory, profiles, training screens and some dialogue and combat indicators use a new interface with Nunito Sans. The game stays in English and the pause screen uses Portuguese. The full-inventory examples were set up in memory during testing without writing to memory cards.
- The partner portrait uses the new mesh when the projection matches. Videos and sprites that retain disc artwork receive edge treatment on supported screens. The technique editor grid, collection thumbnails and unrecognized screens may retain the original appearance. Use **F8** to compare or work around visual defects.

### Gallery and 3D viewer

In `Comparar.html`, use the arrow keys or **1–9** and **0** to choose a scene. Press **D** to drag the divider or **L** to view the images side by side.

In `Catalogo.html`, search by name or number and click a thumbnail to open the model. The filter separates 14 custom sculpts from 161 refined original meshes. These counts include duplicates. Use **←** and **→** to switch models. The single-model view enlarges the updated version. Comparison mode restores the side-by-side view.

Open `Modelos.html` in a WebGL 2 browser. It contains **178 models and 4,843 animation clips**. Drag to rotate, use the mouse wheel to zoom, and press **Space** to pause. Change the detail level and enable wireframe to inspect the triangles.

Cartoon 3D is enabled by default. All 175 Digimon entries receive species-specific materials and eye details. The 14 hand-sculpted meshes include eight baby Digimon, Drimogemon (38 and 158), NiseDrimogemon (79), Patamon (31 and 151) and Tsukaimon (96). Local examples are `previas/Bebes.png`, `previas/Drimogemon-360.mp4`, `previas/NiseDrimogemon.png` and `previas/Asas.png`.

Agumon and SnowAgumon keep the first version's shape with new colors and redesigned eyes. Each uses 44,160 triangles at maximum viewer detail and 11,040 in gameplay. See `previas/Agumon-cartoon.png` and `previas/Agumon-partida.png`.

Gabumon and Psychemon have new emblem, horn and claw details. The emblem may shift slightly during strong torso twists. See `previas/Gabumon.png`.

The tamer scale view shows the initial pose's height as a percentage of the tamer's height. The comparison uses in-game units. External references require internet access and prioritize *Time Stranger* views where available.

### Validation and credits

Geometry checks covered all three detail levels. At intermediate detail, the tests sampled 14,522 poses across 4,843 clips for 178 models. Per-model results are in `local/modelos/validacao.json`.

At 16 checkpoints from the opening to the first battle, console state and GPU commands matched the reference version byte for byte. The route included exploration, menus and profiles. Three renderer tests checked projection, Agumon's coloring and rejection of invalid input. At that stage, motion for all models, evolutions and the rest of the campaign still needed verification.

Cel 3 uses [Digimon Worlds Re:Compiled v1.13.11](https://github.com/Jack-The-Gamer/DigimonWorldsReCompiled/releases/tag/v1.13.11) with OpenBIOS from PCSX-Redux. The viewer uses Three.js. See the [component licenses](licencas/), [engine changes](src/digimon-cel.patch), [art direction](src/modelos/ART-DIRECTION.md) and [generation and test scripts](src/).
