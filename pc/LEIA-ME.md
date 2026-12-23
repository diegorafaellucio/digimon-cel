# Digimon World PC · Local Windows preview

Run `Digimon World PC.exe` with the `recursos` folder next to it. The game runs natively on 64-bit Windows. To resume a **save from the previous preview**, press **F4** on the title screen and choose **Continue**.

[Installed build progress and estimates](Progresso.html) · [Before and after](Comparar.html) · [PS1 and PC menus](Comparar.html#menus) · [Mt. Infinity](Comparar.html#monte) · [Ending](Comparar.html#desfecho) · [Secret dimension](Comparar.html#copias) · [Nanimon](Comparar.html#nanimon) · [Grey Lord's Mansion in Overdell](Comparar.html#mansao) · [Monochromon's Shop](Comparar.html#mapa-GCAN11) · [Freezeland](Comparar.html#gelo) · [Curling](Comparar.html#curling) · [File City](Comparar.html#mapa-TWNA13) · [Swamp and fog](Comparar.html#pantano) · [Greymon's Arena](Comparar.html#arena) · [Beetle Cup](Comparar.html#copa) · [Express](Comparar.html#expresso) · [Plaza and restaurant](Comparar.html#restaurante) · [Jukebox](Comparar.html#vitrola) · [Progress by region](Comparar.html#progresso) · Environment report (`testes/progresso.txt`) · Map list (`testes/cenarios.tsv`)

[PC guide](README.md) · [Build instructions](../README.md#building-the-native-preview) · [Controls](#controls) · [Coverage and limitations](#coverage-and-limitations)

The following notes cover several builds. Each comparison refers to its own test run. Open the HTML dashboards locally with their corresponding media. Paths in backticks identify files in the local setup.

## Power Crane

Compare Andromon's attack (`testes/guindaste-4BF4E170.mp4`) and [try out the claw's reach](Progresso.html#guindaste). A punch that makes Andromon flinch on tick 21 can still prevent the launch. By tick 22, the claw moves independently. The base cost for a partner is 126 MP before discounts. At close range, the claw can close without extending a single chain link. See the 12-link test (`testes/corrente-24-4BF4E170.png`).

Testing nine character profiles in eight directions (`testes/rumos-24-4BF4E170.tsv`) produced 28 contacts at the center and 44 at the tip. The claw looks for the first available target on each attempt. An ally can intercept the attack. The silent video plays at one-third speed. Only the demo guarantees a hit.

The comparison draws on 54 trials with the original disc. Some used controlled positions, techniques or reactions. Testing the quest version of Giromon required a separate trial with the technique equipped in memory. The normal encounter remains unchanged. The PC renderer shades the metal separately. Sparks use a random sequence independent of the AI.

## Meltdown

Compare the two versions (`testes/meltdown-C2A84BA7.mp4`) and [change the timing of Agumon's punch](Progresso.html#meltdown). If Greymon flinches on or before tick 7, the explosion never starts. By tick 8, it has already separated from Greymon. Its center stays at the position of Greymon's feet on tick 7. The game checks range on tick 47 and updates HP on tick 48.

The 11 profiles tested in eight directions (`testes/rumos-07-C2A84BA7.tsv`) include poses and voice cues from Mt. Infinity. The silent video plays at one-third speed and guarantees both a hit and paralysis. In normal play, paralysis has a base chance of 24%. The partner pays 318 MP before discounts. Opponents keep their MP in three quest encounters.

The original disc tests cover 35 scenarios. Some prescribe attacks or reactions to isolate a particular rule. On PC, particles follow a reference sequence from Greymon and use a new color palette. We still need to compare how often the AI makes each choice and verify the full sequence of random draws for every group.

## Aurora Freeze

Watch Frigimon face Agumon (`testes/aurora-0C26C832.mp4`) or [compare the nine profiles and eight disc trials](Progresso.html#aurora). The ice field follows the attacker's body through tick 56. The looping sound stops, but the field remains. The game checks for contact on tick 64 and applies damage on tick 65. A hit reaction through tick 36 cancels the attack. After that, the field stays at its last recorded center if interrupted.

The demo guarantees a hit and the flat status effect for comparison. In normal play, the base chance of being flattened is 24%. Agumon must finish reacting to the damage before changing shape. The audio uses voice cues from the animation clips and the loop measured on the original disc. We tested the sound with the offline mixer. The graphics use the offsets from one Frigimon attack as a reference for other profiles, with new colors and lighting on PC.

During Whamon's rescue, WaruSeadramon can hit allies and keeps its MP. Rockmon spends 258 MP on Mt. Infinity. See the 72 controlled attacks on PC (`testes/rumos-22-0C26C832.tsv`). We verified the positions of seven of the nine characters in duels on the original disc. For Myotismon and Machinedramon, we checked only the data table, animation clips and PC test. The final encounter retains the original move list.

## Poop Spd Toss

Watch Numemon's throw before and after the update (`testes/arremesso-546E7077.mp4`) or [compare eight trials and four characters](Progresso.html#arremesso). The throw costs 96 MP before discounts. Interrupting the attacker on tick 21 still prevents the launch. By tick 22, the projectile follows its initial heading and can hit a different opponent.

We forced a hit and poisoning in the demo to show the effect. Agumon loses 140 HP on frame 38 and another 18 on frame 187. In normal play, the base chance of poisoning is 11%. Bubbles appear next to the target even in battles with multiple opponents.

Against a stationary Agumon, Sukamon hits first, followed by Nanimon, then Numemon and Geremon. See all 32 throws (`testes/rumos-50-546E7077.tsv`). The 48 disc trials (`testes/ps1-50-provas.tsv`) include moving targets, blocks and interruptions.

## Tear Drop

Watch Palmon before and after the update (`testes/lagrima-4BBAB3F5.mp4`) or [compare the falling drop and eight disc trials](Progresso.html#lagrima). The drop tracks its target through tick 12. Interrupting the move on that tick prevents the launch. By tick 13 it is too late. The drop's center continues to descend even if the opponent moves out from under it.

In the comparison, we guaranteed both the hit and the status effect. The attack costs 42 MP on the first frame. Agumon loses 102 HP on frame 35 and starts changing shape after reacting. In the fight against Otamamon in STIC02, the menu disables escape and the opponent keeps its MP. At night in STIC01, Gekomon spends 42 MP. Review the five measurements (`testes/ps1-23-fuga.tsv`).

We tested all 13 profiles in eight directions on PC. Two special measurements for MoriShellmon on the original disc temporarily replaced the technique in one slot. All seven of its field encounters retain the original choices in the campaign.

## Tremar

Compare Drimogemon's attack (`testes/tremar-720D2F5A.mp4`) or [review eight battles on the original disc and 25 PC profiles](Progresso.html#tremar). The attacker spends 168 MP at the start. An interruption on tick 23 prevents the launch. By tick 24, the ring is on the ground. Tick 25 creates six rocks around the ring and one per target. A rock can hit one of the attacker's allies. Agumon can block two rocks on consecutive ticks.

The comparison video guarantees a hit. Agumon loses 202 HP on frame 41. On the original disc, 47 trials covered 19 profiles. We checked the remaining six against the data and PC test battles. We still need to reproduce how the game selects certain inactive entities. See the campaign test run (`testes/campanha-720D2F5A.txt`).

## Confused Storm

Compare Patamon's attack (`testes/tempestade-A10248E6.mp4`) or [review eight battles and the poses for 18 profiles](Progresso.html#tempestade). The attack costs 216 MP up front. A hit that makes the fighter flinch on tick 25 prevents the launch. By tick 26, the storm continues even after an interruption. The game determines contacts on tick 48 and applies reactions on tick 49. Protection prevents confusion, but the partner can still lose HP.

The ring appears on tick 10. Its center stops moving on tick 25, and the dust follows the body from tick 38. Stars appear on ticks 60, 61 and 62. The center disappears on tick 88, and the last particles can linger until tick 106. The spin and dust distribution are approximate. The video guarantees both a hit and confusion. The 61 measurements on the original disc cover 13 profiles. We tested the other five only on PC. Against Digitamamon, the automated player now requests the finishing move as soon as the partner accepts the command. It previously waited five seconds. Follow the test run (`testes/campanha-A10248E6.txt`).

## Poison Powder

Watch the previous and current versions (`testes/veneno-3C3159B7.mp4`) or [compare eight trials and the poses for all 18 profiles](Progresso.html#veneno). The technique releases up to three clouds on ticks 11, 21 and 31. An interruption can prevent later releases. The attack checks targets on tick 60 and applies the result on tick 61. In group battles, even an ally can take a hit. Protection still allows some HP loss.

The disc trials cover 16 profiles. Palmon 164 uses its own clip 47, and Kuwagamon 169 reuses the clip from Kuwagamon 51. The PC version adds up the damage from individual poison ticks in a single calculation. The comparison guarantees a hit and poisoning, so the video cannot establish their probabilities.

In the test run, the automated player waits until frame 990 to request the finishing move against Palmon. That leaves two healing items for the encounter with Kunemon. This adjustment applies only to the test. See the run (`testes/campanha-3C3159B7.txt`).

## Static Elect

Betamon before and after (`testes/estatica-BD9452DD.mp4`) · [Compare eight scenarios](Progresso.html#estatica) · View all 21 profiles (`testes/poses-12-BD9452DD.png`)

Betamon spends 45 MP at the start of the attack. It tracks the opponent's direction through tick 10 and attempts to hit on ticks 12 through 14. The first contact ends the search. An ally in the way can also take the discharge. A block may still let some damage through.

We checked 47 combat scenarios on the original disc and 168 attacks on PC. Profiles 128, 140 and 152 still need a direct comparison with the console. We forced paralysis on PC to test the effect. It did not trigger in any of the 34 contacts observed on the disc. If the attack is interrupted, the final sparks use its last pose.

## Heat Laser

Greymon before and after (`testes/laser-49C8F469.mp4`) · [Review seven trials](Progresso.html#laser) · Enlarge the poses (`testes/poses-5-49C8F469.png`)

The red flash appears on tick 21 and the gold flash on tick 24. Both start at the same point. A hit reaction before firing cancels the technique. Once emitted, the light persists even if the attacker takes a hit. The game checks each target on tick 35 and applies the reaction on tick 36. Even an ally can take the hit.

The disc comparison covers 17 profiles and 38 trials. We also tested eight directions per profile on PC. Flash sizes use Greymon's reference camera. Other camera angles still need review. In the tunnel battle, the game disables escape and Meramon keeps its MP. We still need to check this rule in other scripted encounters.

## Hurricane

Airdramon before and after (`testes/furacao-B4B978D9.mp4`) · [Review seven scenarios](Progresso.html#furacao) · Check all 19 profiles (`testes/poses-15-B4B978D9.png`)

The whirlwind forms at the attacker's feet on tick 24 and stays centered there. From ticks 54 through 58, it can hit several targets at once, including allies. Blocking the first contact allows the whirlwind to try again. A punch that causes a flinch can interrupt the whirlwind. Fugamon finishes its animation before the wind hits.

The eight-direction test on PC covered 19 profiles with guaranteed hits. Two sets of trials on the disc covered 46 scenarios across 14 profiles, including a group of three targets. In one trial, a SandYanmamon hit another SandYanmamon in its own group while Agumon blocked. The dust uses approximate positions without affecting the battle's random draws. The visuals still need review beyond the contact tests.

## Prominence Beam

Greymon before and after (`testes/feixe-55520D66.mp4`) · [Review seven reactions](Progresso.html#feixe) · Check all 17 profiles (`testes/poses-1-55520D66.png`)

The attacker can adjust its aim through tick 27. On tick 28, the tip of the beam checks for fighters ahead and advances if the path is clear. The beam travels independently of the attacker and can hit an ally. Contact stops its advance. The target reacts on the next tick as the beam's tail shrinks. If nobody crosses its path, contact checks end on tick 57.

The 136 test shots on PC cover 17 profiles in eight directions, with Agumon stationary and hits guaranteed. Combat measurements on the original disc cover 11 profiles. We still need to measure profiles 60, 88, 104, 106, 141 and 143. Movement tests use the blocks recorded on the disc to isolate the calculation. Visual alignment for individual profiles and particle behavior remain under review.

## Buster Dive

Garurumon before and after (`testes/mergulho-3FEA9845.mp4`) · [Explore eight scenarios](Progresso.html#mergulho) · Compare 33 profiles (`testes/poses-47-3FEA9845.png`)

The charge follows a fixed direction from the start. On ticks 23 through 33, the game checks for fighters between the attacker's feet and the leading edge of the strike. A block can lead to another contact on the next tick. If a fighter already has protection, the check passes to the next participant in map order.

In all 264 PC trials with Agumon stationary, contact occurred between ticks 23 and 28. Replaying the disc recordings produced 86 blocks from 108 contacts. We checked all 1,852 movement steps using the recorded blocks. Tankmon's voice cue on tick 23 fell silent because the sound bank lacked the corresponding note.

## Ice Needle

Frigimon before and after (`testes/agulha-3E28CE7E.mp4`) · [Explore eight scenarios](Progresso.html#agulha) · Compare 17 profiles (`testes/poses-19-3E28CE7E.png`)

The crystal launches on tick 13 using the position and direction stored at the end of tick 12. It flies straight for up to 20 steps. If a previous reaction already protects an opponent, the shot passes through. If the opponent blocks on contact, the crystal disappears. Flakes can still appear for a few ticks. The PC animation uses its own lighting and outlines.

In 136 PC trials with Agumon stationary, contact occurred between ticks 15 and 18. Replaying the recorded positions from the disc covered nine species and 39 control cases. We have yet to start a battle with MegaSeadramon successfully on the original disc.

## Spinning Shot

Greymon before and after (`testes/giro-5B086670.mp4`) · [Explore six battles](Progresso.html#giro) · Compare 25 profiles (`testes/poses-9-5B086670.png`)

Two side shots begin curving on tick 24. The third shot fires straight ahead on tick 27. Interrupting the windup cancels only the shots that have yet to fire. The target can block each one independently. In 200 PC trials with a stationary target, first contact occurred between ticks 33 and 35. Replaying positions from the disc reproduced 2,584 steps across 52 control cases.

Training profile 169 uses the other Kuwagamon's battle animation. Two voice cues had no matching note and fell silent. The review covers trajectories and reactions under controlled conditions. We still need to compare other tactical decisions and full battles.

## Wind Cutter

Birdramon before and after (`testes/vento-066E7F46.mp4`) · [Watch the flight and interceptions](Progresso.html#vento) · Compare 20 profiles (`testes/poses-13-066E7F46.png`)

The blade launches on tick 14 and starts moving on tick 15, correcting its direction at each step. It can hit through tick 72. After touching a fighter, it slows down for ten ticks. If the first fighter has protection, contact can pass to another participant in the same area. If everyone has protection, the blade loses its force.

In 160 PC trials with stationary targets, contact occurred between ticks 16 and 22. We replayed the original flight paths using fighter positions and protection flags from the disc captures. This covered 890 steps, 31 contacts and 28 block or damage records. More battles with opponents moving freely still need comparison. Two audio cues had no matching note in the instruments we checked and remained silent.

## Winter Blast

Frigimon before and after (`testes/inverno-74FEDB38.mp4`) · [See how each target reacts](Progresso.html#inverno) · Check the poses (`testes/poses-18-74FEDB38.png`)

The attack costs 165 MP up front. From tick 10 onward, the blizzard continues even if a punch interrupts the animation. Contact occurs once, on tick 56. Every other living fighter without a protection flag can take damage or block on tick 57. The blizzard remains visible through tick 74.

The 176 PC trials cover 22 profiles in eight directions. We replayed 40 sequences from the disc to check contacts and all available positions. Decisions in free combat still need comparison. The local video guarantees a hit. To verify the data, run the commands below from the game folder with the private reference files in place.

```text
python -B verificar-impactos.py
node exportar-ancoras.mjs --conferir
node exportar-inverno.mjs --verificar
python -B efeito-inverno.py --verificar
```

## Giga Freeze

Devimon before and after (`testes/giga-62663449.mp4`) · [Compare blocks and impacts](Progresso.html#giga) · View all 31 profiles (`testes/poses-16-62663449.png`)

A full blast costs 120 MP and releases 18 particles between ticks 27 and 41. Ten of them check for contact. Each particle keeps its initial direction. A blast can hit multiple fighters, including the opponent's allies. A punch on tick 26 cancels the whole attack. On tick 27 it leaves mist behind. By tick 28 the first shard is already in flight. The last shard can still hit on tick 59.

In the PC video, Agumon stood still and the hit was guaranteed. The 452 HP loss moved from frame 13 in the previous version to frame 44. Replaying 38 disc trials checks positions and contacts using the same movement and random inputs. The chart shows how 31 contacts against a guard can yield a single HP loss. We still need to compare more autonomous decisions, campaign outcomes and target changes in free combat.

To check the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-giga.mjs --verificar`, `node origem-giga.mjs --verificar`, `python -B efeito-giga.py --verificar`, and `python -B som-giga-efe.py --verificar`.

## Electric Cloud

Monzaemon before and after (`testes/nuvem-3EBA6905.mp4`) · [Explore launch height and all 21 profiles](Progresso.html#nuvem) · View the 168 duels (`testes/rumos-10-3EBA6905.tsv`)

The attack costs 69 MP and fixes its origin on the first tick. A punch can interrupt the charge through tick 20. The orb launches on tick 21 and tracks the selected target through tick 39. On tick 40, a reaction to another attack can prevent contact. A hit on tick 41 deals damage and can cause paralysis. A protection disk prevents paralysis. Monzaemon finishes its animation before firing, and Unimon moves during the attack.

The video compares builds 3210D1E6 and 3EBA6905 with the target stationary and hits guaranteed. All 776 positions matched when we replayed the target readings from the disc. We compared positions in the original battles for 10 of the 21 profiles. For the other 11, we checked disc clips and PC trials. The PC version redraws the sparks. We still need to compare duels with unrestricted decisions and review individual animations.

To check the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-nuvem.mjs --verificar`, `node origem-nuvem.mjs --verificar`, and `python -B efeito-nuvem.py --verificar`.

## Rnd Spd Toss

Compare Nanimon's attack (`testes/toss-3210D1E6.mp4`) · See the five attackers (`testes/poses-54-3210D1E6.png`) · [Explore contacts](Progresso.html#toss)

The move costs 216 MP. At 20 ticks per second, a punch queued on tick 35 interrupts the windup. On tick 36, all five projectiles launch together. They keep moving even if the attacker recoils, can hit allies and fall on tick 55 if nobody crosses their path first. Each ball targets the first eligible fighter it encounters. A block can lead to another block on the next tick. A damage reaction prevents a second HP deduction.

In the video, the target stands still and the hit is guaranteed. The 139 HP loss shifts from frame 13 to frame 58. All 2,696 positions and 33 contacts matched the disc with the same fighter positions, blocks and reference random draws. These tests leave the fighters' autonomous choices untested. We still need to run duels with Numemon and Sukamon on the disc and observe a hit that causes poisoning in the original game.

To check the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-toss.mjs --verificar`, `node origem-toss.mjs --verificar`, and `python -B efeito-toss.py --verificar`.

## Charm Perfume

Drimogemon before and after (`testes/perfume-20EDF553.mp4`) · Compare 20 profiles (`testes/poses-36-20EDF553.png`) · [Review the trials](Progresso.html#perfume)

The perfume costs 210 MP. Particles appear from tick 6 through tick 21. Once the ring appears, interrupting the animation can no longer stop the wave. Contact occurs on tick 36. Even allies can take damage or become confused on tick 37.

The video uses a stationary target and a guaranteed hit. With the same foot positions and facing directions as on the disc, all 191 launch positions matched. Target contact coordinates still differ in independent battles. We need to compare opponent movement, blocking, confusion rates and damage under identical stats.

To verify the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-perfume.mjs --verificar`, `node origem-perfume.mjs --verificar`, and `python -B efeito-perfume.py --verificar`.

## Magma Bomb

Agumon before and after (`testes/magma-48F279F3.mp4`) · Compare 23 launches (`testes/poses-04-48F279F3.png`) · [Review the trials](Progresso.html#magma)

The bomb costs 132 MP. A hit can interrupt the windup on tick 26. From tick 27 onward, the bomb keeps traveling even if the attacker recoils. It tracks its target for 19 ticks, arrives on tick 46 and triggers a reaction on tick 47. The explosion lasts 18 ticks and deals no extra damage to other fighters.

The video uses a stationary target and a guaranteed hit. Recordings from the disc confirm the trajectory for four attackers with different movement patterns. We still need to compare blocks and damage under identical stats, measure how often status effects occur and check what happens if the attacker falls before the bomb arrives.

To verify the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-magma.mjs --verificar`, `node origem-magma.mjs --verificar`, and `python -B efeito-magma.py --verificar`.

## Water Blit

Frigimon before and after (`testes/agua-8109A90F.mp4`) · View 20 profiles (`testes/segundo-20-8109A90F.png`) · [Compare the four duels](Progresso.html#agua)

Each use costs 102 MP. The shot launches on the 20th animation update. The water advances immediately and can touch an opponent through tick 48. The shot ends on the first collision with an eligible opponent, even if they block. Recoil does not remove water already in flight.

The plaza trial checked launch and contact positions against the disc for four shots, two from Frigimon, one from Seadramon and one from Coelamon. In the eight-direction tests, all 20 attackers hit a stationary Agumon. Damage, blocking, both sides moving at once and the attacker's defeat remain under review.

To verify the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-agua.mjs --verificar`, `node origem-agua.mjs --verificar`, and `python -B efeito-agua.py --verificar`.

## Odor Spray

Watch Nanimon's attack (`testes/odor-7900514E.mp4`) · Compare six profiles (`testes/poses-49-7900514E.png`) · [Check the timing on the dashboard](Progresso.html#odor)

The attack costs 75 MP. From ticks 15 through 35, the attacker can release a cloud every other tick. A punch stops further releases once the attacker reacts. Existing clouds stay on the field and can damage each opponent once. In the plaza test, Nanimon's animation ended on tick 50. In the late-return control case, a cloud could still reach Agumon on tick 53.

The approach matched the disc at all five distances. First contact matched at three. The PC version uses its own random draws for dispersion. In a separate trial using the 55 initial velocities measured on PS1, all 166 contacts (`testes/pares-49-7900514E.tsv`) occurred on the same ticks and at the same coordinates as in the original. The test with measured vectors reproduced a guard lasting 32 contacts and the last tick when a cloud could hit. We still need to synchronize the random sequence, compare damage under identical stats and check what happens when the attacker dies or the target reenters the area after reacting.

To verify the data against the local disc, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-odor.mjs --verificar`, `node origem-odor.mjs --verificar`, and `python -B efeito-odor.py --verificar`.

## Megalo Spark

Watch Greymon's attack (`testes/megalo-60632BB2.mp4`) · Compare 26 profiles (`testes/poses-11-60632BB2.png`) · [Check the timing on the dashboard](Progresso.html#megalo)

The move costs 174 MP. A punch can prevent the shot if the attacker reacts on or before tick 16. After that, the electric orb maintains its launch height and direction even if the attacker recoils. It checks for contact from tick 17 through tick 49, stops at the first valid target and can cause paralysis.

The 26 profiles use 858 poses and 32 audio cues. The plaza test compared two shots from Greymon and one from Kokatorimon with the timing on the disc. Trials across all 26 profiles use guaranteed hits and a stationary target. We still need to compare damage under identical stats and random draws and measure the remaining durations for each profile on the disc.

To check the files against the local disc, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-megalo.mjs --verificar`, `node origem-megalo.mjs --verificar`, and `python -B efeito-megalo.py --verificar`. The local installation already includes the generated data.

## Ice Statue

Watch Garurumon's attack (`testes/estatua-5C790158.mp4`) · Compare 18 profiles (`testes/poses-17-5C790158.png`) · [Check the timing on the dashboard](Progresso.html#ice-statue)

The projectile appears on tick 16 and advances up to ten steps. It costs 186 MP even if the opponent escapes. Interrupting the attacker makes the projectile disappear. If contact has already occurred, the game can still apply damage. Crystals mark the projectile's path. Paralysis depends on a random roll.

The 18 profiles use 621 poses and 27 audio cues. We measured duration and contact for Garurumon, Frigimon and Devimon in battles on the original disc. The other profiles use the same duration rule pending individual measurements. We still need to compare damage under identical stats and random draws.

To check the data against the local disc, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, `node exportar-estatua.mjs --verificar`, and `python -B efeito-estatua.py --verificar`. The game uses the resources already present in the installation.

## Megaton Punch

Compare Devimon's attack (`testes/megaton-8359CF7D.mp4`) · View 16 profiles (`testes/poses-46-8359CF7D.png`) · [Compare reaction times](Progresso.html#megaton)

The move costs 186 MP and can hit an opponent on ticks 11 through 14. Against Agumon's Sonic Jab, starting the counterattack one tick earlier or later can change which fighter interrupts the other. On a hit, the technique has a 9% chance of causing paralysis according to its data.

Each of the 49 entries for the move uses its own profile's animation. We also measured cost and duration in battle on the disc for six of them. The other 43 still need this check. For Andromon, the contact height differs by three units on the first tick measured. The arc of light is a visual approximation.

To verify the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, and `node exportar-megaton.mjs --verificar`. Normal play uses the files already present in the installation.

## Danger Sting

Watch Kabuterimon's attack (`testes/ferrao-C951E9C4.mp4`) · Compare 16 profiles (`testes/poses-38-C951E9C4.png`) · [View the trials](Progresso.html#ferrao)

Kabuterimon spins to attack. Opponents can interrupt the move before contact. The game deducts 102 MP once. The secondary effect flattens the target. Ninjamon's final advance comes after the damage window closes. Piximon's voice follows the animation timing.

To verify the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, and `node exportar-ferrao.mjs --verificar`. The installation includes the animations, so the game can use them without reading the disc.

## Centarumon's back kick

Watch the move before and after the update (`testes/centarumon-D813FA60.mp4`) · [View Unimon's measurements](Progresso.html#centarumon)

In Dynamite Kick 48, Centarumon turns around before hitting the target. Unimon and ShimaUnimon use a 59-pose animation. Both SkullGreymon profiles use 35 poses each. The contact window ends later than Greymon's, and the move can be interrupted. The game can queue one target per tick. Each target takes damage at most once per use.

To check the movement of these five profiles against the local disc, run `node exportar-raiz-48.mjs --verificar`. Measurements from the original battle cover Unimon. The remaining profiles still need individual comparisons in live gameplay.

## Greymon's kick

Slow-motion comparison (`testes/chute-F264BB51.mp4`) · [Battle test and images of the king](Progresso.html#chute)

Dynamite Kick 44 uses 40 clips and 160 contact positions. Move 48 has the same name and uses five clips with 20 contact positions and 233 steps. In the Trash Mountain courtyard, the dialogue thanking the king now shows the partner's restored form from the first frame of the conversation.

To verify the local data, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir`, and `node exportar-chute.mjs --verificar`. The game uses the poses prepared in advance.

## Player medals

Open **Player → Medals** in Classic mode. The album awards one medal for learning the techniques in slots 0 through 56 and another for raising forms 1 through 61. The second medal grants one tamer level, up to level 10. Two other goals are to hold all 66 distinct cards at once and catch 100 ordinary fish. Each catch counts even with a full bag. Seadramon does not count.

Koromon, Tsunomon, Tokomon and Tanemon can digivolve into Kunemon when they wake up on the coast in MAYO02. The chance is 50% per full night. After 16 accidents on the ground, digivolution into Sukamon waits until the field is clear. Using a restroom or a portable potty keeps the counter from increasing. For memory cards with no previous counts, accidents and catches both start at zero. See the digivolutions and test album (`testes/album-C2C69EF8.html`).

If your partner became Sukamon with this update, visit the **Trash Mountain courtyard**. On your first visit with Sukamon, speak to the king and choose **Return to previous form**. If you choose to live there or cancel, your partner stays a Sukamon. On later visits, the king can restore your partner directly if he has done so before. Older saves that lack a record of the previous form cannot safely restore it. Watch the Greymon trial (`testes/rei-C2C69EF8.mp4`).

You can also earn medals by returning to the field with 999,999 Bits in your wallet, reaching all six stat limits (9,999 maximum HP and MP and 999 for each of the other four stats) or completing ten years in the game. Year 10 begins on day 301. Each notification waits for the previous one to clear, and each goal registers once. The album and viewer screenshots (`testes/visor-medalhas-EAF873AD.html`) come from tests separate from your save.

## After battle

The clock advances 20 minutes when a field battle ends. Check for hunger, sleep and bathroom alerts before moving on. A battle can take you into the next hour or even the next day. Follow the test run to 100 prosperity points (`testes/campanha-C2C69EF8.txt`).

## 3D viewer

The camera now tracks Seadramon (134) and Monzaemon (138) more closely as they walk and attack. Both use looping idle animations from the disc. Digitamamon (174) stays in frame when jumping. Watch the comparison video (`testes/digitamamon-EAF873AD.mp4`). See all four adjustments (`testes/camera-04B06B39.html`).

Press **F2** on the title screen. Use Up and Down to select a model, Left and Right to rotate it, and **+** or **−** to zoom. Press **Tab** to cycle through poses and **C** to compare sizes. See the before-and-after comparison (`testes/modelos-897290B8.html`).

The catalog loads the 175 high-detail models from `recursos/visor` on demand. Gameplay and size comparisons still use the field models in `recursos/atores`. If a viewer mesh is missing, the viewer falls back to the field model. To regenerate just the viewer meshes from the private files, run `node pc/exportar-atores.mjs --visor` from the project root.

## Your first game

1. At **Press Start**, press **X**. Select **New Game**, a memory card and an empty slot. If you start without a card, saving stays disabled for the entire playthrough.
2. Answer Jijimon’s questions. Use the arrow keys and **X** to select letters. **Esc** deletes a letter and **Tab** confirms each name. Both names can be up to six characters long.
3. Press **X** to advance the dialogue. Once you take control in File City, go back to Jijimon’s house and talk to Tokomon to pick up your starter kit. Stop by Tanemon’s farm.
4. Press **M** to check the routes. Train at the Green Gym to the west or head to Native Forest to meet Agumon. Use **X** or **C** when a conversation offers two choices.
5. Press **F5** to save or **F6** to save and return to the title screen. From there, choose **Continue Game**, then select the card and save.

PC memory cards use files named `cartao1-01.json` through `cartao2-15.json`. Each card has 15 slots. The last valid copy sits alongside the save file with a `.bak` extension. Once you confirm, **Delete Game** moves the save and its backup to `arquivos-removidos`. The test preview available through **F4** keeps its own prologue and `progresso.json` file. Emulator memory cards stay separate.

Opening (`testes/classico-titulo.png`) · Main menu (`testes/classico-principal.png`) · Jijimon (`testes/classico-jijimon.png`) · Memory card (`testes/classico-cartao.png`)

## Controls

| Keys | Action |
| --- | --- |
| Arrow keys or WASD, Shift | Walk or hold Shift to run |
| X, Enter or Space | Confirm, talk, use an item or take the indicated passage |
| Esc or Backspace | Go back or open the field menu |
| Tab | Open the field menu, select items in battle or confirm a name |
| M | View routes and prosperity or switch information pages in the viewer |
| B | Open the backpack in the field |
| C | Choose the alternative response when prompted in a conversation |
| F2, F3, F4 | From the title screen, open the viewer, the Atlas or the previous preview, respectively |
| F5, F6 | In the field, save or save and return to the title screen. Without a card, F6 asks you to confirm a second time before quitting |
| + and − | Adjust zoom |
| F9, F11, F12 | Toggle sound, toggle full screen or save a screenshot to `capturas`, respectively |

## Lighting and partner animations

The [care panel](Progresso.html#cuidados) shows the day progressing in File City and at the Green Gym. The in-game clock controls lighting transitions in 133 areas and in field battles there. Another 109 areas have fixed lighting. The adjustments use the relationships between colors in each area’s palettes. The transition times and color emphasis are specific to the PC version.

Select food in the backpack and choose **Use**. The tamer offers the food and your partner chews. If it’s a favorite food or the portion satisfies your partner’s hunger, your partner celebrates. Press **X** to skip the scene or **C** to go back. The game deducts the item as soon as you confirm. Watching or skipping the scene costs nothing extra.

When your partner needs the bathroom, use a stall or the portable potty in your backpack. The potty animation is new to the PC version. If your partner doesn’t make it in time, you’ll see a reaction and a temporary mark on the ground. The effect doesn’t carry over into the save.

At the Green Gym, both regular and bonus training show your partner using the equipment. If a care request coincides with the results, you’ll see both together. The camera and equipment effects have been adapted for widescreen. Tests with Agumon and Greymon covered the classroom, running track, boxing glove, boulder, log and waterfall. In Freezeland, watch your partner push the block and fend off falling icicles (`testes/treino-gelo-8EE634C3.mp4`). Press **X** to end the scene. The clock advances one hour and the game awards the stat gains only once.

## Services and training

- The **Item Bank** is to the left of Jijimon’s house. Approach it from the front. After recruiting Agumon, press **X** to [enter](Comparar.html#mapa-ROOM02), then press **X** again at the counter (`testes/classico-agumon-banco.png`). The bank opens only once Agumon moves to the city. Use Left and Right to switch between Deposit and Withdraw. Use Up and Down to select a stack. **X** transfers one unit.
- The **toilet** is under the red roof to the left of the bank. Press **X** when your partner needs it. There’s another stall in Tropical Jungle 02 (`testes/banheiro-selva.png`). The stalls in MAYO01, GCAN09, YAKA15, GIAS08 and STIC02 (`testes/classico-cabine-pantano.png`) were also tested both with and without an active bathroom request.
- The **farm** is just north of the house. Walk around the right side of the building to reach the garden beds. You can harvest once a day. Tanemon (`testes/classico-horta-tanemon.png`) gives you Meat, Palmon (`testes/classico-horta-palmon.png`) gives you Giant Meat and Vegiemon (`testes/classico-horta-vegiemon.png`) gives you Sirloin. After the harvest, press **X** to buy Giant Meat from Palmon or vegetables from Vegiemon for 500 Bits each. Press **C** to leave.
- **Birdra Transport** opens in the southeast of town after you recruit Birdramon. Climb the wooden stairs (`testes/classico-expresso-entrada.png`) and press **X**. Walk to the counter (`testes/classico-expresso-balcao.png`) and press **X** to talk. Use the arrow keys to select a destination (`testes/classico-expresso-destinos.png`). Press **X** to choose it and again to pay. Press **C** to go back. Flights are one-way. Great Canyon is available right away. Other destinations unlock as you explore the island. Fares are 1,000 Bits for Great Canyon or Gear Savanna, 1,500 for the Ancient Dino Region, 2,000 for Freezeland and 2,500 for Misty Trees or Beetle Land.
- **Jijimon’s house** changes when prosperity reaches 50 points or when Angemon or Monzaemon arrives. You can still reach the stairs when returning from the plaza. The conversation about Mt. Infinity and Airdramon’s ambush also work with the renovated house.
- The **Green Gym** has six stations. Approach one, press **X** and choose regular training or bonus training (`testes/classico-bonus.png`). In bonus training, press **X** to start and again to stop each reel. The result affects the stat gains for one hour of training.

Bank location (`testes/ponto-0.png`) · Toilet (`testes/ponto-1.png`) · Farm (`testes/ponto-2.png`) · Gym (`testes/academia.png`)

### The Rain Plant

After recruiting Palmon and reaching ten prosperity points, talk to Tanemon in the garden beds in the morning or afternoon, from 7 a.m. until just before 7 p.m. On day 15 of the year, pick up the blue fruit by the pond. If your backpack is full, free up a slot by removing a stack and return the same day. The plant bears fruit again on day 15 of the following year.

In Tropical Jungle, examine the wilted sprout, choose to use an item and select **Rain Plant** with the arrow keys and **X**. Using the fruit directly from your backpack restores 1,000 MP and consumes the fruit you need for the sprout. Answer Vegiemon’s question with **X** or **C**. The encounter earns two prosperity points without a battle.

Mature plant (`testes/classico-chuva.png`) · Sprout (`testes/classico-broto.png`) · Vegiemon (`testes/classico-vegiemon.png`) · Vegetable stall (`testes/classico-feira.png`)

Tanemon’s position follows the dialogue reference on the disc, with a visual adjustment for the 3D garden bed. The game uses the player’s name and the day to pick a daily yield of three to five portions. That keeps the quantity the same if you need to make space in the backpack.

### Amida Forest and Centarumon’s clinic

1. Press **X** to read the sign in TROP05 and enter Amida Forest. Switch lanes to stay out of the line of fire. Look for the door marked with a circle (`testes/classico-amida.png`). Its position is random and saved on the memory card. A door marked with a cross sends you back to the entrance.
2. Each shot (`testes/classico-disparo.png`) knocks the pair back and costs your partner half their maximum HP, leaving at least 1 HP. At that point, Centarumon stops the challenge. The percentage damage follows the [interpreter’s damage routine](https://github.com/jype0/dw_decomp/blob/main/src/main/script_interp.c#L1928-L1948).
3. Once you find the right door, talk to Centarumon (`testes/classico-centarumon.png`). He moves to the plaza and opens the way to the Ancient Dino Region. Back in File City, head to the southwest corner of the plaza and press **X** at the clinic door (`testes/classico-clinica-praca.png`).
4. In the exam room (`testes/classico-consultorio.png`), walk around the left side of the privacy screen and talk to Centarumon. Treatment for illness or injury costs 300 Bits. If you have less, he accepts what you have. If your partner is healthy, choose Rest (`testes/consulta-D147DF7E.png`) to advance one hour, recover up to 500 HP and 500 MP and reduce fatigue by 20. The pharmacy (`testes/farmacia-D147DF7E.png`) sells bandages for 400 Bits and medicine for 1,200 Bits.
5. After talking to Centarumon at the clinic, find Unimon (`testes/classico-unimon.png`) on Mt. Panorama in MIHA05. Press **X** to open the backpack and give Unimon a bandage (`testes/classico-asa.png`). The two recruits are worth four prosperity points in total.

The PC version uses the firing zones and knockback destinations from the disc. The paths between those points and the movements in the scene are still approximations. When Centarumon arrives, the clinic façade from TWNB04 appears in the plaza in TWNB01. The Atlas excludes this conditional entrance from its count of fixed connections.

### Item Shop and second floor

After recruiting Patamon, Biyomon or Unimon, look for the shop in the upper-left corner of the plaza (`testes/classico-loja-praca.png`). Press **X** at the door. Talk to each new clerk at the counter when they introduce themselves. Leave and come back to meet the next one. The machine on the left becomes available as soon as the third clerk starts work.

At the counter (`testes/classico-compras.png`), use Left and Right to switch between **Buy** and **Sell**. Use Up and Down to select an item and **X** to buy or sell one unit. **Esc** closes the shop menu. The selection grows as more clerks join the staff. Who serves you depends on when you enter. Once you recruit Piximon, he may appear at the side counter selling the Training Manual for 50,000 Bits. Mamemon unlocks the special shop (`testes/classico-especiais.png`) on the second floor.

### Cards and the Gear Savanna market

Open **Player**, select **Cards** and press **X**. Use the arrow keys to move between the 66 slots in the album (`testes/classico-colecao.png`). **C** returns to the tabs. You can hold nine copies of each card. The memory card stores both your album and the market’s stock. The tab shows the disc artwork, including its original lettering, alongside the US card name and collection details.

- The card machine (`testes/classico-carta.png`) costs 100 Bits per try. You can keep trying without leaving the screen.
- On days 1 through 15, take the west exit from the market road (`testes/passeio-GIAS01.png`). The first time you talk to the merchant, you receive card 00, the tamer card. After that, you can buy a three-card pack for 500 Bits, buy a card from the display (`testes/classico-feira-cartas.png`) or sell a card from your collection. On days 16 through 30, the road leads to the clearing (`testes/passeio-GIAS06A.png`).
- Both the machine and the packs draw from cards 01 through 64. You receive card 65 when you continue your game after the credits.

Card prices, rarity and the machine’s draw odds come from SLUS_010.32 and DG.SCN. For packs, I used the ranges in the [card draw and trading routine](https://github.com/jype0/dw_decomp/blob/main/src/shop/script_menu.c#L1414-L1450). The [card table](https://w.atwiki.jp/digimon_world/pages/21.html) also covers sales and the two special cards. In the PC version, the display offers six different cards each in-game day. The market’s second counter sells ordinary goods. Buybacks of recycled items and exchanges for merit points at the market are still pending.

### Great Canyon and Ogremon’s fortress

1. Once you have six prosperity points, talk to Yuramon in town (`testes/classico-yuramon-ponte.png`). Head to the entrance to Great Canyon and walk across the invisible bridge (`testes/classico-ponte-invisivel.png`). Go back to Yuramon to hear about the gang. Approach the road to the elevator from the south to encounter Ogremon and two Agumon (`testes/classico-ogremon-canion.png`).
2. After the gang escapes, finish the conversation and enter the canyon elevator (`testes/classico-elevador-canion.png`). Acknowledge the title that appears inside the elevator. When prompted to choose, press **X** to go to the roof or **C** to go down. Birdramon’s nest (`testes/classico-birdramon-duelo.png`) is on the roof. At the bottom of the canyon, head south and talk to the Agumon at the guard post.
3. Make your way to Ogremon’s room in the fortress (`testes/classico-ogremon-fortaleza.png`). After you win, wait for the smoke to clear and finish the conversation to unlock the treasure room (`testes/classico-tesouro-ogro.png`) and the escape elevator. Ride up and keep going until you hear Shellmon (`testes/classico-shellmon-alto.png`). Take the same elevator back down to lower the plateau. Go around through Freezeland to reach Shellmon by the lake (`testes/classico-shellmon.png`).
4. In Freezeland’s cove (`testes/classico-whamon.png`), agree to help Whamon. Go past the submarine (`testes/classico-submarino.png`) and fight Ogremon, Gabumon and WaruSeadramon (`testes/classico-ogremon-caverna.png`). After Ogremon escapes, acknowledge the announcement to return to the cove. The Mystic Egg (`testes/classico-whamon-bau.png`) is in the chest in the room where you fought. To travel, approach the dock in town (`testes/classico-whamon-rotas.png`). Press **X** for Factorial Town, **C** for Beach Cave or **Esc** to cancel. The return trip is also free. The final showdown (`testes/classico-ogremon-tunel.png`) takes place just inside Drill Tunnel. Deliver any box of dirt you’re carrying first.

The sequence follows the events in DG.SCN and enemy formations on the US disc. The [recruitment guide](https://www.neoseeker.com/digimon-world/faqs/2564227-recruitment.html) also describes both elevators. The nine unique treasures scattered around the canyon, fortress and cave appear on the ground as item icons. Press **X** to pick them up. Shellmon’s chest shares the same contents at both plateau heights.

### The waterfall and Mt. Infinity

1. After recruiting Agumon and Greymon and earning **50 prosperity points**, talk to Jijimon with a Champion-level partner or higher. Fight Airdramon (`testes/classico-airdramon-inicio.png`) as you leave the house. After treatment (`testes/classico-recuperacao.png`), return to the north shore of the lake.
2. Press **X** by the waterfall (`testes/classico-cachoeira-monte.png`) to enter. The portals follow the layout on the disc. In the PC version of File City, a single action takes you through the water and the door on the other side. The falling water and foam are animated effects over the shoreline. You return to the same shore.
3. Cross the platforms and defeat any enemies blocking the corridors. On the sixth floor, Devimon (`testes/classico-devimon-monte-inicio.png`) guards the passage.
4. On the tenth floor, press **X** to continue without fighting or **C** to challenge Megadramon (`testes/classico-escolha-megadramon.png`). If you decline, you can return later. Winning grants three points just once. MetalGreymon (`testes/classico-metalgreymon-inicio.png`) guards the summit. Together, Airdramon, Devimon and MetalGreymon award seven points at the end.

[View the sequence](Comparar.html#monte) · [Compare platforms](Comparar.html#mapa-MGEN07) · [View the arena](Comparar.html#mapa-MGEN99)

The `monte.py` extractor checks the events and the four bosses’ stats on the US disc. The dialogue and character positions have been adapted. Battle tests run through sections of the route starting with 50 prosperity points, high stats and HP and MP restored between battles. Rooms MGEN14 through MGEN17 remain exclusive to the Atlas.

### The summit and the return to File City

1. After defeating MetalGreymon, take the portal at the end of the walkway. Walk toward [Analogman](Comparar.html#desfecho) to start the conversation. Machinedramon (`testes/classico-machinedramon-inicio.png`) has 9,400 HP. You can’t flee from Machinedramon or Digitamamon. If you lose, your partner returns to the city to rest. Each field defeat costs your partner one life. Item loss is still pending.
2. After winning, press **X** to advance to Airdramon’s rescue and the farewell (`testes/classico-despedida.png`). If you’re using a memory card, press **X** at the save prompt to record the victory on the current card. **C** continues without saving. After the credits, you return to the title screen. Choose **Continue** to see the epilogue and return to File City. If you skip saving, you can still continue from memory as long as the program stays open. Use **X** or **C** to advance the movie. The US disc videos retain their original 320 × 176 resolution, 30 frames per second and stereo sound.
3. On your first return, including when you load that card, check for the ending medal (`testes/classico-medalha-final.png`) under **Player → Medals**, the Machinedramon card and a one-level increase in tamer level, up to level ten. You earn these rewards only once per playthrough. Save again to keep any progress you make afterward.
4. Climb the mountain again to find Digitamamon (`testes/classico-digitamamon-inicio.png`) in Analogman’s place. Winning earns three points and ends the summit encounters.
5. Find Jijimon in the [renovated house](Comparar.html#mapa-ROOM10). The [clone quest](Comparar.html#copias) opens a passage in one of three regions, chosen at random. Check FRZL05, DGHA02 or GCAN05. The portals pass through MGEN11, MGEN12 and MGEN13 and lead to the Sanctuary, the crypt or the fortress. They open independently of your second climb to the summit.
6. Defeat the clone and return to Jijimon for the Chain Melon (`testes/classico-copias-melao.png`). If your backpack is full, make room and talk to him again. Return to File City 20 days after receiving the reward to begin a new cycle.

The `desfecho.py` extractor reads the events in DG.SCN and the enemy data from the supplied disc. Postgame tests use a separate test setup for each route. They cover fleeing in the Sanctuary, losing in the crypt and winning in the fortress. The camera and character positions have been adjusted for dialogue in 16:9. These scenes use Analogman’s model 116, which is outside the partner roster. The medal uses the mesh and texture that `medalha.py` extracts from the disc.

To regenerate the ending visuals, run `python -B pc/despedida.py` followed by `python -B pc/tesouros-externa.py --reforma` from the project root. The second mesh preserves Drimogemon’s shop if you’ve already unlocked it.

### Nanimon and the two keychains

[See all five encounters](Comparar.html#nanimon). Return to each area after the event listed below and press **X** near Nanimon. You can visit the areas in any order.

- In the underground sanctuary after recruiting Leomon.
- In the canyon fortress after fighting Ogremon’s gang in Beach Cave.
- At the meteorite site after defeating Meteormon and recruiting Tyrannomon.
- In the Factorial Town sewers after talking to Andromon about the restoration.
- In the workshop with the boxes after delivering the Gear to Tinmon.

The backpack starts with ten slots. The first encounter increases capacity to twenty. The fifth increases it to thirty and earns one prosperity point. To change pages, keep pressing Up or Down past the edge of the list. The keychain doesn’t take up a slot. The same capacity limit applies to bank withdrawals, purchases and rewards. [VMoran’s guide](https://gamefaqs.gamespot.com/ps/913684-digimon-world/faqs/8339) also describes both upgrades.

The cast, dialogue and encounter conditions come from MAPHEAD.SCN and DG.SCN. The script for OMOC08 repeats the twenty-item message on the last visit. The Portuguese message says thirty to match the unlocked capacity. The test starts with all prerequisites met and reloads the save between encounters to check all five.

### Overdell Mansion and the laboratory

1. Head north from the cemetery with a **Virus**-type partner. If the black barrier (`testes/classico-forca-negra.png`) blocks the way, check your partner’s type. In the [foyer](Comparar.html#mapa-YAKA11A), take the door to the right of the stairs. The antechamber leads to the bathroom and kitchen. Cross the kitchen and pantry, then examine the fireplace in the hall to get the Mansion Key (`testes/classico-chave-mansao.png`). If your backpack is full, free up a slot and try again.
2. Unlock the workshop from the antechamber. Go from the workshop to the power room and investigate the lower-right corner. In the office, open the door to the mezzanine from the inside to unlock the shortcut. The other door leads to the bedroom. Examine the secret passage in the bedroom and talk to Myotismon in the crypt (`testes/classico-cripta.png`).
3. Use the second key on the kitchen refrigerator (`testes/classico-geladeira.png`). The Steak (`testes/classico-bife.png`) appears in the cemetery. Regular Meat won’t work. Take the steak back to the crypt to get an invitation to dinner (`testes/classico-jantar.png`).
4. Once Shellmon is in File City and you have at least **35 prosperity points**, read issue 6 (`testes/classico-jornal-6.png`) of the newspaper in the plaza. Check the hall and the crypt again. Return to the foyer entrance to meet Devimon (`testes/classico-devimon.png`). The lower-right door leads to the laboratory elevator.
5. Defeat Tekkamon (`testes/classico-tekkamon-inicio.png`) and pick up the reward in the north passage. Go past the cells and enter SkullGreymon’s laboratory (`testes/classico-skullgreymon-inicio.png`). After the battle, **return to the cell and talk to Myotismon (`testes/classico-resgate-myotismon.png`)** to earn the three prosperity points. Winning the duel alone earns no points.
6. On the mezzanine, explore the statue room and the [library](Comparar.html#mapa-YAKA24). At the bookshelf, press **X** to pull the book or **C** to leave it in place. The trapdoor leads to the antechamber. The opening is already visible before you trigger it.

The local extractor `mansao.py` reads data from the US disc for the 28 interactive doors, 13 chests, the steak’s location, both bosses’ stats and the reward in the cell. Both floors of the foyer use the same artwork with different depth settings. The automated test covers the quest in segments, starting with progress from other recruitments and boosted combat stats. The dialogue has been adapted, with staged character positions for dinner and Devimon’s appearance. Actual tournament participation and the optional rematch with Machinedramon are still pending.

### Working a shift for Monochromon

1. From [Canyon Pass](Comparar.html#mapa-GCAN09), go through the door of [Monochromon’s shop](Comparar.html#mapa-GCAN11). Walk up to the counter (`testes/classico-balcao.png`) and press **X**. Declining the offer (`testes/classico-trabalho.png`) leaves the clock and your wallet unchanged. Talk to Monochromon again to accept.
2. During the eight-hour shift, serve Goburimon, Gotsumon, Weedmon and Muchomon. For each order (`testes/classico-encomenda.png`), decide whether to raise the price, keep it the same or offer a discount. The normal prices are 50 Bits for Meat, 300 for a Portable Potty and 1,000 for Medicine. The stock belongs to the shop.
3. Press **X** to confirm the price you’re offering (`testes/classico-oferta.png`). On this screen, **C** or **Esc** lets you reconsider without losing the customer. If the customer turns down the offer (`testes/classico-pechincha.png`), they may haggle again or leave. If they walk away, you also lose the next waiting interval.
4. The panel shows the profit on the sale (`testes/classico-lucro.png`) after costs. Monochromon comments on your results halfway through the shift (`testes/classico-meio-turno.png`). At the end of the 20 intervals (`testes/classico-fim-turno.png`), only your wages go into your wallet. The clock advances eight hours, even if that takes you into the next day.

| Shift profit | Wages | Outcome |
| --- | --- | --- |
| Up to 1,791 Bits | 500 Bits | You can try again |
| 1,792 to 3,071 Bits | 1,500 Bits | You can try again |
| 3,072 Bits or more | 2,000 Bits | Monochromon moves to File City (`testes/classico-monochromon.png`) and adds 2 prosperity points |

The tables come from events 81 and 82 in GCAN11 and sections 199–202 of DG.SCN on the US disc. The [Japanese shop guide](https://w.atwiki.jp/digimon_world/pages/29.html) also describes the rounds and haggling. Some of its figures differ. For the first pay raise, I used the US disc’s check, which compares the high byte of the profit with 6. The PC version uses the campaign’s random sequence and adapted dialogue. The automated test used a fixed seed, 20 sales and 5 renegotiations. Customers still use simplified animations when entering and leaving.

### Geko Swamp and Misty Trees

Compare the previous and current PC versions of the [merit counter](Comparar.html#mapa-interface-merito) and [reward catalog](Comparar.html#mapa-interface-premios).

In the second area of the swamp, [Otamamon](Comparar.html#pantano) has a one-in-three chance of appearing in place of the patrol. The game makes that choice once per visit. Approach and press **X**. Ignore the taunt to leave without fighting or accept the duel (`testes/classico-pantano-duelo.png`). After you win, the Gekomon take you to the Shogun’s hall (`testes/classico-pantano-audiencia.png`). The trip also opens access to the village (`testes/classico-pantano-vila.png`). You earn no prosperity points here.

Compare the same passage in thick fog (`testes/classico-pantano-nevoa.png`), after the spell (`testes/classico-pantano-encanto.png`) and with the way clear (`testes/classico-pantano-livre.png`). Before the spell, eight exits can lead to other paths. If you go straight to the forest, the tenth attempt to reach the guardian through either entrance takes you to the clearing. Listen to Cherrymon (`testes/classico-pantano-guardiao.png`) to clear the fog. Talk to him again to hear the story once more or train Brains. If you’ve already cleared the fog by your first audience with the Shogun, he offers you a DigiBass. If your backpack is full, he holds the gift until you return to the throne with room for it.

`exportar-pantano.py` extracts positions and data for 46 actors. The `verificar-pantano.py` script checks the detours, encounters and training against the local disc files. In event 141/8 of the US version, Gekomon announces entry to the arena, but the scene never sets flag 310. The PC script preserves that behavior.

The comparison tool covers both [swamp](Comparar.html#mapa-STIC01) areas and all seven areas of [Misty Trees](Comparar.html#mapa-MIST01). In Atlas free roam, compare the starting positions at the [Bell Tree](Comparar.html#mapa-MIST02-entrada) and in the [Clearing](Comparar.html#mapa-MIST03-entrada). The tamer and partner no longer start directly in front of MoriShellmon’s shell. Campaign positions, enemy placements and positions in existing saves stay the same. The seven statues in [MIST03](Comparar.html#mapa-MIST03) use models chosen to match the silhouettes in the disc background. The hollow tree in MIST02 and the power outlet in STIC02 have been moved to keep the path visible. The presence of these meshes doesn’t mean every encounter in these areas is ready.

### Ancient Dino Region and Mt. Panorama

1. Go through Amida Forest. At the entrance to the Ancient Dino Region, win the duel with Tyrannomon (`testes/classico-tyrannomon-duelo.png`). After the conversation, the guard runs off to clear the trail. You still need to meet him at the gate.
2. Cross the swamp. On the lakeshore, press **X** to talk to Brachiomon (`testes/classico-brachiomon.png`) or use the mystery item machine for 200 Bits. At the gate (`testes/classico-tyrannomon-portao.png`), press **X** to ask for help. If you press **C** to decline, walk up to the passage again. Talking directly to the guard repeats his advice about time and feeding.
3. The hourglass under the clock shows how fast time passes. The clock runs at half speed (`testes/classico-tempo-lento.png`) on the first four maps and double speed (`testes/classico-tempo-acelerado.png`) on the next five. This affects the day cycle and your partner’s needs.
4. In the bone tunnel, Saberdramon (`testes/classico-saberdramon-duelo.png`) gives you a clue after the optional fight. The side passage leads to the meteorite (`testes/classico-escolha-meteorito.png`). Press **X** to have the tamer examine the rock (`testes/classico-meteormon-exame.png`). Press **C** to send your partner closer and hear an unknown voice reply (`testes/classico-meteormon-voz.png`). Both choices lead to the duel with Meteormon (`testes/classico-meteormon-duelo.png`). After winning, return to the guard and wait for his master to arrive (`testes/classico-tyrannomon-mestre.png`). Dismiss the recruitment announcement (`testes/classico-tyrannomon-anuncio.png`) to earn 2 points.
5. After recruiting Shellmon, visit the clearing on Mt. Panorama. Examine the first crop circles (`testes/classico-circulos-1.png`). At the plaza bulletin board (`testes/classico-mural.png`), press **X** to open the newspaper and use the arrow keys to find issue 2 (`testes/classico-jornal-2.png`). Go back to the clearing to find the new circles (`testes/classico-circulos-2.png`). Once you have at least 45 prosperity points, read issue 8 (`testes/classico-jornal-8.png`) and return to meet Vademon (`testes/classico-circulos-3.png`). He’s worth 3 points.

Combat stats, events, prices and the conditions for unlocking news stories come from the US disc. The articles are summarized in Portuguese. The [recruitment guide](https://www.neoseeker.com/digimon-world/faqs/67933-recruit.html) and [Mt. Panorama guide](https://almarsguides.com/retro/walkthroughs/ps1/games/digimonworld/fullplaythrough/recruitabledigimon/mountpanorama/) helped verify the routes. Issue 6 appears once you’ve recruited Shellmon, had dinner at the mansion and earned at least 35 prosperity points. Issue 7 becomes available after you rescue Myotismon from the cell.

### Toy Town

[Compare all eight 3D areas across the two PC versions](Comparar.html#mapa-OMOC01) · [View the rescue scenes](Comparar.html#brinquedos)

1. Leave the forest through the passage north of Cherrymon and enter the rainbow plaza (`testes/passeio-OMOC01.png`). The clock door (`testes/classico-porta-selada.png`) starts locked. If your partner is Numemon, enter the house on the left, walk up to the costume (`testes/classico-fantasia.png`) on the armchair and press **X**. Numemon turns into Monzaemon (`testes/classico-monzaemon.png`). If your partner is already Monzaemon, go straight to the planetarium on the right.
2. Talk to Tinmon (`testes/classico-tinmon.png`) in the planetarium. He asks for help and unlocks the door. Return to the plaza, head north to the clock and press **X** to open the passage.
3. In each of the next three rooms, press **X** to choose one of three doors. The game picks the correct door at random as you enter each room. A trap (`testes/classico-armadilha.png`) costs 10% of maximum HP and leaves at least 1 HP. The guards can join the battle together after the dialogue. ToyAgumon has 2,600 HP, Tankmon has 4,000 and ClearAgumon has 3,100.
4. In the workshop, pick up the HP Chip on the left and examine the two boxes (`testes/classico-duas-caixas.png`). Use the arrow keys to choose a box and press **X** to confirm. The dialogue changes, but both choices lead to WaruMonzaemon (`testes/classico-warumonzaemon.png`), who has 5,200 HP and 2,600 MP. The reward is 3,500 Bits. If you don’t have room for the Gear, clear a stack and examine the boxes again.
5. Take the south exits until you return to the plaza. Give the Gear to Tinmon to bring Hagurumon (`testes/classico-hagurumon.png`) back and earn **3 prosperity points**. The costume moves to File City (`testes/classico-fantasia-cidade.png`). Talk to Tinmon again to reread the choir’s lyrics. In the plaza, ClearAgumon trades an X Bandage for the Hagurumon, ToyAgumon and WaruMonzaemon cards.

The sequence was checked against the disc and the [Toy Town guide](https://almarsguides.com/retro/walkthroughs/PS1/Games/DigimonWorld/FullPlaythrough/RecruitableDigimon/ToyTown/). The event reader follows the [script instructions](https://github.com/jype0/dw_decomp/blob/main/include/dw/script.h). The PC version makes its own random draws and expands the interaction zones of doors near the camera limits in the biplane and box rooms. The costume, box and choir scenes still use simplified animations and Portuguese text. The choir’s choreography and audio are still missing. The automated test starts with Numemon and boosts stats after opening the passage to verify the battle and delivery of the Gear.

### Fishing and Beetle Land

1. In the second area of Trash Mountain (GOMI02), walk over the Old Rod (`testes/classico-vara-antiga.png`). In ShogunGekomon’s hall (`testes/classico-merito.png`), talk to the Gekomon on the right to unlock trading. At the throne, turn in cards (`testes/classico-pantano-cartas.png`) until you have **300 merit points**. You can trade in 64 different cards and choose from 14 rewards. Once you reach the 9,999-point cap, your cards stay in the album. Keep a backpack slot free to claim the rod. Equipped rods no longer take up backpack space. Choose **Exchange Points** and claim the Amazing Rod (`testes/classico-vara-incrivel.png`).
2. At the beach (`testes/classico-praia-pesca.png`), the vending machine sells Meat for 300 Bits and DigiMushrooms for 600. Take some bait to MAYO06 or MAYO10. Press **Esc** or **Tab** to open the lake menu (`testes/classico-menu-pesca.png`). From **Item**, press **←** to move to **Fish**. Press **X** to confirm and choose your bait.
3. Aim with **←** and **→**. Press **X** to raise the rod and again to cast (`testes/classico-lancamento.png`). Wait for the float to go under. When you see the exclamation mark (`testes/classico-fisgada.png`), hold **X**. Release it when the fish pulls and keep the tension gauge (`testes/classico-tensao.png`) near the center. If the fish takes the bait, hold **X** to reel in the hook. Press **C** or **Esc** to stop fishing.
4. Look for the long shadow in MAYO06 between **8:00 and 8:59 a.m.** or **5:00 and 5:59 p.m.** Any bait works for Seadramon. Choose Let’s be friends (`testes/classico-guardiao.png`) with room in your backpack for the Blue Flute. Accept the ride across. To return, bring the flute and press **X** by the water at the dock.
5. In Beetle Land, head to the coliseum. After recruiting Greymon, visit the gym on the right and tell Kabuterimon In the arena (`testes/classico-kabuterimon.png`). In the gym on the left, tell Kuwagamon There’s a surefire way (`testes/classico-kuwagamon.png`). There are four pieces of training equipment, a chance to learn Bug and an option to rest for an hour. To enter a tournament, talk to Tentomon at the coliseum counter.

Tables on the disc define 33 kinds of bait, six common fish, Seadramon’s route and the settings for both rods. The PC version approximates distance projection, movement, reeling force and the random sequence. The test uses fixed seeds to reproduce catches, sets up Greymon and three cards, and checks the controls on both shores. See the [fishing routine](https://github.com/jype0/dw_decomp/blob/main/src/fish/fish.c), [Seadramon guide](https://almarsguides.com/retro/walkthroughs/PS1/Games/DigimonWorld/Misc/HowToFishUpSeadramon/) and [Beetle Land guide](https://almarsguides.com/retro/walkthroughs/ps1/games/digimonworld/fullplaythrough/recruitabledigimon/beetleland/).

### Greymon’s Arena

1. Recruit Greymon and enter the arena in the southeast corner of the [plaza](Comparar.html#mapa-TWNB05). Compare [reception before and after the update](Comparar.html#mapa-ROOM13). Stand at the counter (`testes/classico-arena-greymon.png`), press **X** and listen to the introduction. Talk to Greymon again and choose **View Calendar**.
2. On the calendar (`testes/classico-arena-agenda.png`), use Left and Right to change the day and Up and Down to choose a tournament. The counter shows five days. You can register only for today, up to and including **10:00 a.m.**, or for tomorrow. Even if the name appears in red, press **X** to see the details and prizes (`testes/classico-arena-ficha.png`).
3. Confirm **Register Partner**. Entry is free, and you can have only one active registration across File City and Beetle Land. Cancel at the counter. Changing species also cancels the entry. With certain advanced forms, you risk losing one tamer level in classes D and C. A warning appears before you confirm.
4. On the day of the tournament, approach the stairs to the left of the counter **between 10 a.m. and 11 p.m.** and press **X**. Check the bracket (`testes/classico-arena-chave.png`) and confirm the start of each fight (`testes/classico-arena-luta.png`). The tournament has three rounds of up to 99 seconds each. When time runs out, the contestant who lost less HP wins. Equal damage eliminates your partner. You can’t use items or flee. Your partner recovers 20% of maximum HP and MP after each fight.
5. Confirm the result (`testes/classico-arena-final.png`) and collect the prize (`testes/classico-arena-premio.png`). The clock advances six hours at the end of the tournament. If needed, Greymon holds the entire prize bundle until there’s room in your backpack. The machine near the exit displays your record (`testes/classico-arena-recordes.png`). After finishing the campaign, find Airdramon and MetalGreymon in the [lounge with the bar](Comparar.html#mapa-ROOM19) for a prediction or a nickname suggestion.

#### Annual calendar

These dates come from the US disc. There are no tournaments on day 30. Grade R appears in the tables without a scheduled date. The in-game calendar only shows events that have entrants and meet the city's requirements. Win Grade A before entering Grade S. Some cups require you to defeat wild Digimon in addition to recruiting residents. Those victories earn no prosperity points.

| Tournament | Days | Champion (Bits) | Runner-up (Bits) |
| --- | --- | ---: | ---: |
| Grade D | 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 25, 26, 27, 28, 29 | 2,000 | 500 |
| Grade C | 1, 2, 3, 4, 6, 7, 8, 9, 11, 12, 13, 14, 16, 17, 18, 19, 21, 22, 23, 24, 26, 27, 28, 29 | 4,000 | 1,000 |
| Grade B | 1, 2, 4, 5, 7, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, 25, 26, 28, 29 | 6,000 | 2,000 |
| Grade A | 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29 | 8,000 | 3,000 |
| Grade S | 7, 14, 21, 28 | 10,000 | 4,000 |
| Version 1 Cup | 3, 17 | 5,000 | 2,000 |
| Version 2 Cup | 5, 19 | 5,000 | 2,000 |
| Version 3 Cup | 7, 22 | 5,000 | 2,000 |
| Version 4 Cup | 9, 24 | 5,000 | 2,000 |
| Version 0 Cup | 12, 27 | 5,000 | 2,000 |
| Fire Cup | 2, 16 | 8,000 | 3,000 |
| Fighting Cup | 4, 18 | 8,000 | 3,000 |
| Thunder Cup | 6, 21 | 8,000 | 3,000 |
| Ice Cup | 11, 26 | 8,000 | 3,000 |
| Nature Cup | 8, 23 | 8,000 | 3,000 |
| Metal Cup | 13, 28 | 8,000 | 3,000 |
| Filth Cup | 14, 29 | 8,000 | 3,000 |
| Dinosaur Cup | 1 | 5,000 | 2,000 |
| Wing Cup | 10 | 5,000 | 2,000 |
| Animal Cup | 20 | 5,000 | 2,000 |
| Humanoid Cup | 25 | 5,000 | 2,000 |

There are item prizes, too. If you lose in the quarterfinals or semifinals, you receive Giant Meat. Medals recognize wins across all five regular grades, five versions, seven elements and four families, plus the milestone of 100 titles. The game checks for medals after each tournament win.

**How we tested it.** The calendar test runs through all 116 competitions in 21 categories using prepared game states with the opponents already unlocked and stats at maximum. A separate visual test covers entry from the plaza, the counter, recording registration in memory, all three Grade D fights, the prize ceremony and the records screen. We still need to confirm that everything unlocks in a single campaign. The dialogue is adapted into Portuguese. Random draws, combat movement and animation timing may differ from the PS1 game. If your save predates the city tournaments, defeat the wild Digimon again to add them to the list of opponents.

To check the calendar and rewards against the supplied disc, run `python -B verificar-arena.py` in the game folder. The `exportar-arena.py` script extracts the profiles of all 102 possible opponents and the 30-day schedule. The `arena-cidade.py` script builds the 3D stadium.

### Beetle Cup

1. Take Kunemon, Kabuterimon, Kuwagamon or HerculesKabuterimon to Tentomon's counter (`testes/classico-copa-balcao.png`) on day 21 or by **9:59 a.m. on day 22**. Press **X**, choose **View the rules** (`testes/classico-copa-regras.png`) or **I already know the rules**, then confirm **Register partner**. Entry is free. You can cancel at the counter. If your partner digivolves, registration is canceled automatically.
2. On **day 22, from 10 a.m. to 10:59 p.m.**, press **X** at the door to the left of the counter. Check the eight entrants in the bracket (`testes/classico-copa-chave.png`) and press **X** to start each round. Win the quarterfinal, semifinal and final to take the title.
3. Each match in the coliseum (`testes/classico-copa-coliseu.png`) lasts up to **99 seconds**. Use the arrow keys and **X** to give orders in combat (`testes/classico-copa-luta.png`). When the FINAL gauge fills up, press **E**, then alternate **Q** and **E** to power up the attack. You cannot use your backpack or flee. If time runs out, the fighter who lost less HP in that match wins. A tie eliminates your partner.
4. Press **X** to confirm the result. After each round, even on a loss, your partner recovers one fifth of their maximum HP and MP. Cup matches do not raise stats. Leaving the competition advances the game clock by six hours.

| Result | Prize |
| --- | --- |
| Quarterfinal or semifinal loss | Giant Meat |
| Runner-up | 2,000 Bits and a random item (Horn Helmet or Scissor Jaw) |
| Champion (`testes/classico-copa-final.png`) | 5,000 Bits and a Beetle Pearl (`testes/classico-copa-premio.png`) |

If your backpack is full, choose a stack to discard and confirm. On PC, you can also press **C** and collect the prize from Tentomon later. If you already have 99 of that item, make room in the stack before returning to the counter.

The US disc sets the schedule, entrants and prizes. To verify the events, run `python -B verificar-torneio.py` in the game folder. The entrant profiles come from `exportar-torneio.py` and the floor from `coliseu.py`. The three-win test uses a prepared partner with maximum stats. The sequence of random draws, movement and animation timing are approximate. After a win, the game checks all five arena medal conditions. See also the [tournament guide](https://w.atwiki.jp/digimon_world/pages/56.html) and the [Beetle Land guide](https://w.atwiki.jp/digimon_world/pages/68.html).

### Market stall, restaurant and jukebox

- In the northwest corner of the plaza, talk to Betamon or Coelamon (`testes/classico-banca-vendedores.png`), then press **X** again after the introduction. Each sells three items. Together they offer six (`testes/classico-banca-compra.png`). When a merchant opens the item shop, it replaces the stall.
- Recruit Meramon, Tyrannomon, Garurumon or Frigimon. Enter through the green door (`testes/classico-restaurante-entrada.png`) in the northeast corner of the plaza. Walk up to the counter (`testes/classico-restaurante-balcao.png`) and press **X**. Use the arrow keys to choose one of three dishes and confirm with **X**. Press **C** to go back. Your partner must be hungry and you must have enough money. You only pay when the meal is served. The menu (`testes/classico-restaurante-pratos.png`) shows weight and expected gains. Results vary for Digitamamon's dishes.
- New arrivals introduce themselves first. The regular shift changes every six hours, with Garurumon at midnight, Tyrannomon at 6 a.m., Meramon at noon and Frigimon at 6 p.m. The game picks the shift when you enter. Vademon and Digitamamon can visit after you recruit them.
- After recruiting Giromon, look for the jukebox (`testes/classico-vitrola.png`) on the left side of the dining room. Talk to him. Use the up and down arrows to select a track and the left and right arrows to move seven tracks at a time. **X** plays or stops the selection. **C** closes the jukebox and restores the background music. The final battle track appears after the ending. The English titles preserve the spelling on the disc, including repeated entries.
- Food effects use the values applied by events 217/51 and 218/51 in DG.SCN. The text is adapted into Portuguese. The PC version uses its own random draws for shift selection and special dishes. Tracks are synthesized locally from the disc's sequences and instruments, with slight differences in tone and transitions. The jukebox takes up about 321 MiB of disk space and loads one track at a time. Tests of entry, purchases and music use prepared game states and a mixer with no physical audio output.

From the project root, run `python -B pc/cardapio.py --teste` to check the values against the disc. The scripts `pc/restaurante-externa.py` and `pc/feira-externa.py` generate the storefronts. The script `pc/vitrola.py` generates the jukebox index and sound files.

### Curling with Penguinmon

1. Take the northeast passage from the iceberg beach to [Penguinmon's cove](Comparar.html#mapa-FRZL15). Talk to Penguinmon (`testes/classico-penguinmon.png`) near the cave. Your first match is free. For a rematch, accept the invitation and confirm Penguinmon's request. The offer list (`testes/classico-curling-peixe.png`) shows which items you can give. Choose a fish and press **X**. If you cancel or pick an unsuitable item, you keep the item and get a fishing tip. The prosperity point only counts when you close the city announcement. [See the route and scoreboard](Progresso.html#penguinmon).
2. Press **X** to watch the demonstration or **C** to skip it. Select one of five stones with **↑** and **↓**, then press **X**. Aim (`testes/classico-curling-mira.png`) with **←** and **→**. Press **X** to start the power gauge (`testes/classico-curling-forca.png`) and again to throw. When the gauge fills, the aiming guide reappears. **C** takes you back one step and **Esc** asks you to confirm that you want to quit.
3. Get past the yellow line. The blue ring is worth one point. Each of the two yellow hands is worth two points, and the red circle costs you two. Collisions can change the score. Clawed stones lock in place once they stop. Your opponent wins ties.
4. Win to recruit Penguinmon and earn one prosperity point. Score ten points (`testes/classico-curling-perfeito.png`) to earn the medal (`testes/classico-curling-medalha.png`). Once Greymon is in town, look for the arena entrance (`testes/classico-curling-entrada.png`) in the southeast corner of the plaza. Walk onto the mat with a glove on it under the [arena sign](Comparar.html#mapa-TWNB01) and press **X**. Take the left passage from reception to play at the [city rink](Comparar.html#mapa-ROOM20).
5. In town, each match costs one fish and a win earns a prize (`testes/classico-curling-premio.png`). Once recruited, MetalMamemon has a one-in-eight chance of taking Penguinmon's place on each visit. If you have no room, the PC version holds the prize until the next conversation. The disc version lets you discard an item immediately when your backpack is full.
6. At 100 prosperity, listen to any pending news from Jijimon and ask for a city assessment. If your tamer is below the maximum level, they gain one level and receive the Prosperous City medal.

The event uses section 206 of DG.SCN. The campaign extractor reads the invitation and prizes through `curling.py`. Graphics and animation assets come from `pedras.py`, `medalha.py` and `exportar-curling.mjs`. The rink shows the targets and both ends on one screen. All 12 stones and 9 animations came from the disc. The initial hand position is rounded and random draws use a local generator. The physics limits how far trapped stones can push apart. The test uses simulated input with fixed seeds. See the [rules reference](https://gamefaqs.gamespot.com/ps/913684-digimon-world/faqs/71504) and [technical documentation for the minigame](https://github.com/jype0/dw_decomp/blob/main/src/kar/kar.c).

### Freezeland and the Ice Sanctuary

1. Bring a Vaccine-type partner to pass the white barrier (`testes/classico-forca-branca.png`). Approach the statue (`testes/classico-estatua.png`) until the dialogue starts. Step back a little, wait for your partner to react and return to the pedestal. Press **X** to go through.
2. In the corridor, the upper path leads to the training area. The ice block (`testes/classico-gelo-treino-1.png`) raises HP and Defense. The icicles (`testes/classico-gelo-treino-2.png`) raise Defense and Speed. Each session takes one hour. The PC version uses each species' secondary stat gains to estimate the bonuses described on the signs in the disc version.
3. Return to the corridor, enter the arena and take the upper-right portal. Cross the bridge. In the hall of four portals (`testes/classico-quatro-portais.png`), choose the upper-right one and look for the pillar of light (`testes/classico-luz.png`). Return to the atrium to awaken Angemon (`testes/classico-angemon.png`). Two entrances lack coordinates in the sanctuary file. For both, the PC version places you in front of the pedestal.
4. To trigger the snow rescue (`testes/classico-resgate-neve.png`), cross one of the cold zones with a sick partner who is sensitive to the cold, such as Agumon or Greymon. After the rescue, return to Frigimon's igloo (`testes/classico-frigimon.png`) with a cold-resistant form such as Gabumon.
5. Talk to all three Mojyamon. At the cove (`testes/classico-permutas-1.png`), walk to the far right of the shore and press **X**. The merchant is on an island beyond the walkable area. The other two stand by the eastern (`testes/classico-permutas-2.png`) and western (`testes/classico-permutas-3.png`) igloos. Use the arrow keys to choose a trade and **X** to review the offer (`testes/classico-confirmar-piloto.png`). Select **Yes** to confirm. **C** or **No** ends the conversation without using any items. Talk to the merchant again to make another trade. You need room in your backpack for the reward before handing over your item. Take Giant Meat to the eastern igloo to get an Auto Pilot. Each distinct offer counts once. The brother who completes the ninth trade (`testes/classico-mojyamon.png`) moves to town. Prosperity rises by two points when you close the announcement.

The disc provides the destinations of the eight portals, the lists of cold-sensitive partners and the nine item pairs. Use the [Freezeland guide](https://almarsguides.com/retro/walkthroughs/ps1/games/digimonworld/fullplaythrough/recruitabledigimon/freezeland/) and [recruitment guide](https://gamefaqs.gamespot.com/ps/913684-digimon-world/faqs/75773/recruits) to check the routes. The three encounters yield six prosperity points in total. The test starts with a sick partner and the required items already in the backpack.

In classic mode, confirming a defeat in the field costs you 30% of your occupied stacks, rounded down. With ten stacks, you lose three. Your money and banked items are safe, and you keep your items in competitions. The secondhand shop holds up to 99 units of each of the 77 recoverable items, including Leomon's Stone and the Gear. You cannot recover lost common foods or small recovery items.

On days 1 through 15, look for the secondhand shop at the Gear Savanna market and choose **Recover items** (`testes/recompra-lista-8EE634C3.png`). Select a stack and press **X**. Use left and right to adjust the quantity by one, or up and down to adjust it by ten. **X** completes the purchase (`testes/recompra-resultado-8EE634C3.png`) and **C** takes you back. If you lack space or money, stock and balance stay unchanged.

Winning or fleeing a field battle brings the next meal forward by 15 minutes if your partner has yet to ask for food. Ending a field battle also advances the game clock by 20 minutes. This time counts toward your partner's requests and the shift change in Factorial Town. The rule does not apply to tournaments.

The Savanna secondhand shop sells Medium Recovery, Speed Disk and Giant Meat on days 1 through 15. Vegiemon sells Super Carrots. Take two to the cove if you want to keep one and trade the other for an Omnipotent. In Native Forest, approach the DigiMushrooms (`testes/classico-digicogumelo.png`) and Happy Mushrooms (`testes/classico-cogumelo-feliz.png`) and press **X**. Their locations change on each visit. Catch Black Trout (`testes/classico-truta.png`) and DigiAnchovy (`testes/classico-anchova.png`) at the lake. Gathering ingredients and completing the nine trades were tested separately. We still need to verify the full route from a new game.

### Factorial Town

Your first trip is by sea. Find Whamon at the town dock (`testes/classico-whamon-rotas.png`), east of the farm. **X** takes you to Factorial Town, **C** takes you to Beach Cave and **Esc** cancels. At either destination, press **X** at the dock to return. The Gear Savanna gate opens when Andromon starts recovering the data.

1. In the center of the factory, go down the manhole and look for Numemon on the lower level (`testes/classico-numemon-doente.png`). Talk to the upper guard, then find Andromon in the control room. If he denies permission, return to the same guard and ask about the shift change.
2. Leave the guard post and reenter between 11:55 a.m. and 12:05 p.m. or between 11:55 p.m. and 12:05 a.m. The guards stay put if you wait inside. Once you reach the industrial yard, you can pass the post freely.
3. In the machine wing, the left door leads to the fight with Giromon (`testes/classico-giromon-duelo.png`). The other leads to the workshop. There, Guardromon can remodel Mamemon for 2,000 Bits. The procedure can fail.
4. Defeat Giromon, return to Andromon to shut down the machines and go back to the sewer to fight Numemon (`testes/classico-numemon-duelo.png`). Talk to Andromon again to begin data recovery.
5. Visit the shopping plaza after recruiting the Digimon who unlock the large shop, restaurant, clinic and arena. Return to Andromon to read the data (`testes/classico-andromon-dados.png`), then talk to him again to invite him. Find Giromon in the restored room (`testes/classico-giromon-restaurado.png`). This condition follows event TWNB13 on the disc and [section 15 of the recruitment guide](https://gamefaqs.gamespot.com/ps/913684-digimon-world/faqs/73895). The restaurant, arena and jukebox services still need separate work.

### Field vending machines

At the entrance to Tropical Jungle (TROP00), stand in front of the recovery machine (`testes/classico-maquina-pm.png`) and press **X**. Restoring 100 MP costs 200 Bits and restoring 1,000 MP costs 1,800 Bits. Check your balance and MP before confirming. The price stays the same even if the refill exceeds your partner's maximum MP.

At the Gear Savanna machine (`testes/classico-maquina-savana.png`) (GIAS05), you can buy a Small Recovery for 200 Bits or a Portable Potty for 500 Bits. Each purchase has a chance to come with a free Double Disk. If your backpack is full, the machine declines the purchase without charging you. Press **C** to cancel.

### Drimogemon's excavation

1. In Native Forest, enter Drill Tunnel and take the left exit at the junction. Talk to Drimogemon in the living quarters (`testes/classico-drimogemon-calor.png`). Win the first duel (`testes/classico-drimogemon-duelo.png`) to help with the digging. This victory earns no prosperity yet.
2. Return to the junction and go right to the underground lake. Talk to the digger to start the countdown. You can wait five in-game days or haul away ten boxes of dirt. The passage opens when the excavation is complete and all boxes in transit have been returned.
3. To start work, confirm with **X**, walk to the dirt pile (`testes/classico-transporte.png`) and press **X**. Head back through the junction to the tunnel entrance and cross the dumping area just before the exit to the forest. Return the empty box to the digger. Each round trip (`testes/classico-pagamento.png`) earns 500 Bits, 50 maximum HP, 5 Offense and 5 Defense, up to each stat's limit. Your partner gains 10 fatigue. If your partner needs rest, the digger will tell you the next time you offer to help.
4. North of the lake, talk to Drimogemon in front of the boulder (`testes/classico-rocha.png`). If he asks you to return when your partner grows up, wait for your partner to digivolve. Once the passage is clear (`testes/classico-rocha-livre.png`), follow the bank of the lava river to Meramon (`testes/classico-meramon.png`). A victory earns two prosperity points and opens the route through the cooled cavern.
5. In the southern part of the cavern, talk to the digger working on the shortcut to Mt. Panorama (`testes/classico-atalho.png`). Talk to him again after three in-game days. Drimogemon moves to town and earns you two more points.

The dialogue, enemy profiles, rewards and conditions came from the disc. I checked the task order and deadlines against the [Drill Tunnel guide](https://almarsguides.com/retro/walkthroughs/ps1/games/digimonworld/fullplaythrough/recruitabledigimon/drilltunnel/) and the [recruitment guide](https://gamefaqs.gamespot.com/ps/913684-digimon-world/faqs/71504). On PC, the work follows calendar days. The box and boulder change state without the full PS1 animation. The restaurant is still pending. The fixed connection count excludes passages that change as the story progresses.

While you carry the full box or return the empty one, the Goburimon (`testes/classico-goburimon.png`) at the entrance and junction talk to you. Normal battles resume after delivery. The lava bed (`testes/passeio-TUNN07_3.png`) hardens after you defeat Meramon. The upper and lower parts of the chamber offer different routes. On the lower level, DemiMeramon (`testes/classico-demimeramon-carta.png`) offers 1,500 Bits for Meramon card 30. Press **X** to accept or **C** to decline.

### The bridge, Leomon and Etemon

- The east exit from the plaza opens after you recruit Kunemon. Until the bridge is repaired, it ends at the gap. To cross, look for Coelamon on the beach in the late afternoon. Approach the bridge from the Tropical Jungle side, then talk to him again.
- Enter Gear Savanna along the trail north of the vending machines. Walk north until you see Patamon's rescue (`testes/classico-leomon-socorro.png`). Head west to talk to Leomon (`testes/classico-leomon-convite.png`).
- With Meramon in town and **45 prosperity points**, take the south exit from the tunnel junction. Walk past Drimogemon to the monument (`testes/classico-leomon-monumento.png`). Examine the tablet (`testes/classico-leomon-pedra.png`). If your backpack is full, free up a slot and press **X** again. Give the stone (`testes/classico-leomon-entrega.png`) to Leomon in the savanna.
- At **50 points** or more, approach the door in the hollow tree in Native Forest. Etemon's knee strike (`testes/classico-etemon-duelo.png`) takes away 30% of maximum HP but leaves at least 1 HP. The fight earns you 7,777 Bits. Once both Etemon and Ninjamon have joined the city, look for Etemon by the repaired bridge. He offers the Golden Banana (`testes/classico-etemon-banana.png`) for 50,000 Bits.

The disc supplies the triggers, inventory and combat values. The [recruitment guide](https://gamefaqs.gamespot.com/ps/913684-digimon-world/faqs/73895) and [Gear Savanna guide](https://almarsguides.com/retro/walkthroughs/PS1/Games/DigimonWorld/FullPlaythrough/RecruitableDigimon/GearSavanna/) help you find the encounters.

### Treasure hunting

After recruiting Drimogemon, look for the entrance in the rock (`testes/classico-loja-tesouros.png`) north of the farm in File City. Press **X** to enter. At the counter, press **X** to see your options. Use the arrow keys to choose, **X** to confirm and **C** to leave.

| Plan (`testes/classico-planos-tesouros.png`) | Price | In-game wait |
| --- | ---: | ---: |
| Normal | 1,000 Bits | 3 days |
| Special | 5,000 Bits | 10 days |

When you choose a plan, the game takes payment and draws the prize. The deadline follows the calendar, even after saving and reloading. Return to the counter to collect the prize (`testes/classico-premio-tesouros.png`). If your backpack is full, you can free up a slot and come back. Once Gabumon is in town, the reward comes from the pair's joint prize table.

The storefront appears over the unified town map. The shop uses the values and four draw tables from event 81 in ROOM14. The PC version keeps your order even when your backpack is full. The animation of the digger burrowing underground and resurfacing is still incomplete.

## Battles and care

Your partner fights independently in real time. Select a command with the arrow keys and press **X** to confirm. Brains unlocks **Attack** at 100, **Moderate** at 200, **Keep your distance** at 300 and **Defend** at 400. At 500 and above, available techniques replace the generic attack commands. Press **Tab** to access recovery disks. **Esc** selects **Run** and **X** confirms.

In the classic campaign, up to two nearby enemies can join a field battle. At 300 Brains or above, select **Change target** with the arrow keys and press **X**. A yellow arrow marks the target. With three enemies alive, the first confirmation selects the enemy closest to your partner at the start of the fight. Further confirmations cycle through the others. Against two enemies, each confirmation switches targets. An attack already underway keeps its original target.

After a win, review the Bits and stat gains and press **X**. If an item drops, walk up to it and press **X** to pick it up. With a full backpack, make room before leaving the area. Items on the ground last only for the current visit and are never saved to the memory card.

Two opponents (`testes/classico-grupo2.png`) · Three opponents (`testes/classico-grupo3.png`) · Red Inferno (`testes/classico-area.png`) · Results (`testes/classico-ganhos.png`) · Pickup (`testes/classico-coleta.png`)

When the FINAL gauge fills, press **E**, then alternate **Q** and **E** as the attack starts to increase its power. If you run out of MP, use a disk, wait for the finishing move to charge if available, or retreat. Confirm the battle result with **X**. If your partner faints and you have a Restore Disk, you have five seconds to use it.

In the **Digimon** menu, press left and right to switch between the profile and techniques. You can equip up to three techniques. Keep at least one offensive technique equipped. The backpack starts with room for ten stacks and can hold up to thirty after the [Nanimon encounters](Comparar.html#nanimon). The game tracks sleep, hunger, bathroom needs, fatigue, injuries and illness. Time starts at 8 a.m. and advances one minute per second of exploration. Menus and battles pause the clock. Natural digivolution depends on time at the current stage, requirements and the forms you have already raised. The digivolution tab shows recent history.

Combat (`testes/classico-luta.png`) · Menu (`testes/classico-menu.png`) · Profile (`testes/classico-status.png`) · Techniques (`testes/classico-tecnicas.png`) · Backpack (`testes/classico-itens.png`)

### Item-based digivolution

In your backpack, choose the item and confirm **Use**. The description lists the species and required stage. There are 28 items for Rookie partners and 17 for Champions. The Golden Banana (`testes/classico-banana-dourada.png`), for example, turns a Champion into Etemon. The animation ends in the field and the game equips the new form's techniques. An incompatible attempt leaves the item intact.

The Electric Ring (83) has no target in the table. Item 114 points to a form with no available stage or care data. The game keeps both items in your backpack. To check stage restrictions, see the [item digivolution guide](https://gamefaqs.gamespot.com/ps/913684-digimon-world/faqs/8635).

## Atlas and model viewer

In the Atlas, **X** goes forward, **Shift + X** goes back and **Tab** switches groups. Press **P** to walk, **M** to see exits and **X** by a yellow dot to go through. A turquoise dot marks the tamer when something blocks your view. During a game, approaching an enemy starts an encounter after a short delay. The title screen Atlas has a separate walkthrough mode that does not save adventure progress.

In the viewer, press up and down to change models, left and right to rotate, **Tab** to switch poses, **M** to change the info panel and **C** to compare size with the tamer. The viewer has 175 Digimon entries, including variants, and one tamer. The conversion uses model families and three sequences per character. Individual art reviews are still pending.

The [Mt. Wildwood size guide](https://digimon-story.mtwildwood.net/guide/traits/) supplies size classes. We matched 133 entries. The other 42 keep the proportions of the source game. The multipliers of 0.85 for small, 1 for medium and 1.15 for large are visual choices for this version. Starting weight comes from the Digimon World raising table, with values available for 64 entries. These use in-game units. The info panel does not assign meters or kilograms when no published measurement exists.

Compare Drimogemon (`testes/porte-38.png`) · Table and sources by species (`recursos/dados/portes.tsv`) · Models (`testes/modelos.png`)

## Coverage and limitations

The list of 48 recruitment milestones (`testes/recrutamentos.tsv`) includes names, points, maps and event IDs. A single milestone groups MetalGreymon, Airdramon and Devimon. The points show the value of implemented events, including those that still depend on test items, regardless of your save.

The Atlas covers 242 areas. For every map with a mesh, the renderer computes the geometry's color and depth and caches the result for the fixed camera. Only the town, house, plaza and gym are prepared at startup. Other areas load on the first visit and stay in memory until you close the program. The opening and farewell variants of the starting town share the File City mesh. There are 205 maps with individual meshes and 37 with shared meshes. The [town](Comparar.html#mapa-TWNA13) has 12 variants covering three farm stages, two houses and the presence or absence of the Express. The [plaza](Comparar.html#mapa-TWNB05) has 23 variants with storefronts based on each map's data. Recruitment determines which buildings appear during the campaign. In the Atlas, you can choose each variant separately. The town and plaza comparisons show the previous automatically generated PC terrain on the left. All 242 areas now have a 3D mesh. This count measures Atlas coverage only. To check the variants, doors, destinations and fares against the US disc, run `python -B pc/verificar-vila.py` from the project root. The three phases of the circles on Mt. Panorama count as one area. Occlusion issues can occur around vegetation and in narrow passages.

The fixed network has 372 directional crossings, with 111 areas connected to the city and 48 with no fixed exit. Conditional campaign doors, such as those at the mansion, Monochromon's shop, the workshop and Giromon's room, count separately. The 392 battle records across 99 areas include daytime and nighttime encounters. A location can appear in the Atlas before its story events are implemented.

Classic mode has scripts for all 48 recruitment milestones, totaling 100 out of 100 prosperity points. A test run from the opening completed all 48 milestones in one game spanning two generations. Some dialogue and events are incomplete. The four Ogremon fights use the scripted formation. Work remains on other group encounters, a review of special digivolution cases, resident services, the effects of defeat on inventory and the timing of hunger after battles. The Express uses the destinations and fares from the disc table. Flights use a direct transition. Arrivals at Ancient Dino Region, Freezeland and Misty Trees use the projected map origin because the landing points have null coordinates. Flight and harvest tests use prepared progress data. The arena façade appears in the plaza after you recruit Greymon. Leaving the arena places the pair slightly north of the disc's exit point so the sign does not obscure them. Item gathering uses 237 locations from the disc across 76 maps. Three inaccessible points in GCAN02, MIST04 and FRZL15 remain disabled. All 15 album criteria are active. Tests used prepared game states, and we still need to demonstrate all 15 achievements in one playthrough. Battle Mode cannot yet accept competition data. Scenes are staged in 3D using the available moves. The opening's vector buttons use the English text from V4. The dialogue has been translated into Portuguese.

[Group selection](https://github.com/jype0/dw_decomp/blob/main/src/main/btl.c#L210-L345) uses 402 ordinary battle encounters across 98 areas, time of day, visibility and the disc's probability for each type. In the forest, fog changes who can join the fight. In the swamp, the five nighttime Gekomon can join as a group without triggering arena registration. Otamamon always fights one-on-one. The PC version uses its own random seed, approximates the original 320 × 240 viewport and alternates attack animations. Fighters move on a bounded plane in the arena. Approach and retreat depend on the technique, both body radii and the steps in the animation. Keeping bodies apart prevents overlap but can block the last step seen on the PS1. Collision with all map obstacles still needs work. In one-on-one field duels, Spit Fire and Sonic Jab can occur simultaneously. Other attacks, groups and competitions still alternate blows. [Stat gains and item drops](https://github.com/jype0/dw_decomp/blob/main/src/main/battle_ui.c#L127-L206) use each opponent's profile. Items appear at the origin point of the fighter who dropped them.

**Classic combat.** Compare the [Agumon duel](Comparar.html#mapa-interface-combate) and the [battle in Freezeland](Comparar.html#mapa-interface-grupo). Poison Claw follows the claw's path. Spit Fire follows the firing direction. Red Inferno spreads a fan of flames that can hit opponents at different times. Sonic Jab checks the punch trajectory on ticks 9 through 14. Dynamite Kick (44) checks kicking range on ticks 11 through 14 and accepts the first eligible opponent on each tick. Variant 48 checks ticks 23 through 26 and may lose reach if the opponent blocks the step. Danger Sting (38) measures the stinger's reach on ticks 10 through 13. Megaton Punch (46) measures punching range on ticks 11 through 14. Ice Statue (17) advances from tick 16 through tick 25 or until first contact. Megalo Spark (11) can reach the opponent after the animation ends. Odor Spray (49) produces up to eleven clouds. Water Blit (20) hits the first rival to cross its path. Magma Bomb (4) tracks the initial target. Charm Perfume (36) checks every other fighter on tick 36. Rnd Spd Toss (54) releases five projectiles on tick 36. Electric Cloud (10) records its origin on the first tick and makes contact on tick 40. Giga Freeze (16) launches ten particles with collision detection. Winter Blast (18) affects the other fighters on tick 56. Wind Cutter (13) pursues its target and can be intercepted. Spinning Shot (9) fires two curved shots and one straight shot. Ice Needle (19) launches the crystal from the final windup position. Buster Dive (47) can hit more than one fighter during the charge. Prominence Beam (1) checks its tip before advancing. Hurricane (15) fixes its center when the whirlwind forms. Heat Laser (5) checks all eligible targets on tick 35. Static Elect (12) looks for its first victim from tick 12 through tick 14. Poison Powder (32) checks marked targets on tick 60. Confused Storm (14) selects targets on tick 48. Tremar (40) checks each rock for contact after release on tick 25. Tear Drop (23) tracks the target until tick 12. Poop Spd Toss (50) launches on tick 21. Aurora Freeze (22) locks in its area on tick 56. Meltdown (7) fixes its center on tick 7. Power Crane (24) checks the center and tip of the claw. When your partner uses any of these 34 techniques, the game deducts MP once at the start of the attack, even on a miss. The opposing Agumon in the opening keeps its MP. Other techniques still use simplified impact timing. The remaining area attacks can hit the entire group.

**Comparison with the disc.** See the 18 scenarios (`testes/plano-colisoes.tsv`). Each tick is 50 ms, counted from the start of the animation. Contact measures when the trajectory crosses the target. A block can still prevent damage. We used three distances and stationary opponents to isolate trajectory from interruptions. In 17 cases the attacks started in both engines. All 17 matched on targets and cost. First contact occurred on the same tick in 16 cases. Timing matched for all targets in 13 cases. Four timing differences remain in Red Inferno. In test 37-3-3, Kabuterimon did not start the move during 490 frames on the disc. The control with the two Hyogamon spaced apart (`testes/colisoes-ps1-afastados.tsv`) made contact in five ticks but uses a different formation.

**Data.** We checked 898 launch positions and 166 walking sequences, 26 of which come from equivalent models. Nine entries with no walking sequence use an approximate step. Tankmon's Spit Fire launch point is estimated. To review the results, run `python -B verificar-impactos.py`, `node exportar-ancoras.mjs --conferir` and `python -B comparar-colisoes.py` from `pc`. The last command reads the measurement files saved in `testes`. The reference with an unrestricted opponent (`testes/colisoes-ps1-livre.tsv`) shows why an attack can be interrupted before contact.

To repeat the PC measurement, open PowerShell in the `pc` folder with the project's compiler available. The test keeps the target selected and leaves the player's memory card untouched.

```powershell
$env:DW_TABELA_LUTA = Join-Path (Get-Location) 'testes/colisoes-pc.tsv'
try {
    cargo test --release --offline --locked dezoito_situacoes_pc
    if ($LASTEXITCODE -ne 0) { throw 'Measurement failed' }
    python -B comparar-colisoes.py
} finally {
    Remove-Item Env:DW_TABELA_LUTA
}
```

For the disc, see the modes and prerequisites in [medir-luta.py](medir-luta.py). The [opening PS1 battle without commands](testes/duelo-ps1-mayo00.tsv) lasted 3,712 observed frames. We recorded 20 attack starts, 12 damage events, three blocks, three interruptions and two attacks with no observed contact. The Rust test `abertura_mayo00_sem_comandos` measures the PC fight from the same relative positions, using the PC seed. The `DW_MEDIR_MAYO00` environment variable sets the output path for the PC table (`testes/duelo-pc-mayo00.tsv`). The start columns record the technique number. ID 2 is Spit Fire and 43 is Sonic Jab. Use `DW_SEMENTES_MAYO00` to save the 32-seed summary (`testes/sementes-mayo00.tsv`). Run `python -B comparar-abertura.py` to check three sets of 32 duels without commands. The PS1 summary (`testes/sementes-ps1-mayo00.tsv`) also includes a control run, excluded from the medians. Every start counts, even if the move is interrupted before the first animation frame. Disc and PC seeds are independent. See the [series comparison](Progresso.html#livre) for limitations. The command `python -B verificar-impactos.py --abertura` checks the 15 contacts, next-tick reactions and three interruptions of Spit Fire and Sonic Jab in the reference. The PC tests reproduce all three interruption timings under controlled conditions. An opponent can start attacking during your animation. Contact resolves one tick later. A projectile already launched stays in flight and both sides can take damage on the same tick. To reproduce the [two-shot](Comparar.html#mapa-interface-duelo) visual test, set `DW_FOTO_DUELO` to a PNG path and run `cargo test --release --offline --locked dois_disparos_simultaneos`. The command `python -B verificar-interrupcoes.py` verifies seven PS1 measurements (`testes/interrupcoes-ps1.tsv`) using data from `local/pc/referencia-luta`. On PC, the full damage amount applies at once. The flame's 26-tick duration and the punch's 42-tick duration still use Agumon as the reference for other species. In PC field tests, after the first attack the test sends **E** and **Q** when the finishing move is available. In normal play, you issue those commands yourself.

In classic field encounters, action energy recovers every two simulation ticks at 20 Hz. The opponent keeps the same choice while charging. The weighted empty slot in the MAYO00 table produces an 80-tick pause. In field duels with Spit Fire and Sonic Jab, the 40 recovery ticks begin after the full animation. On interruption, the damage reaction replaces recovery. Movement during charging uses the center-screen modes. We still need to reproduce decisions based on off-center projected positions and the full set of partner selection priorities. Other attacks and formations still use approximate timings.

To check distances, run `python -B comparar-abertura.py --acoes testes/acoes-BD0BC162.tsv`. The `abertura_mayo00_sem_comandos` test generates the position table using `DW_ACOES_MAYO00`. The `DW_FOTO_PASSADA` variable sets the output PNG for `ultima_passada_antes_do_soco_da_abertura`. The [comparison](Progresso.html#passada) records an approach test with the same actors and timing. Projection limits mesh overlap without moving the collision positions. The final-step exception applies to Sonic Jab in duels. Group battles still enforce separation using the full radii.

In the field campaign, distraction checks run on the 20 Hz clock. Original clip 19 was exported for the 144 entries that include this movement. The remaining 31 keep the idle pose. To verify the data against the disc, run `node exportar-distracao.mjs --verificar`. The table of 32 reference fights lists the control case separately. The `abertura_mayo00_sem_comandos` test outputs active ticks using `DW_PAUSAS_MAYO00`. To review timings with the original capture available in `local/pc/referencia-luta`, run `python -B verificar-distracao.py --pausas testes/pausas-BD0BC162.tsv --resumo testes/sementes-mayo00.tsv`. In the `distracao_do_rival_no_ciclo_520` test, `DW_FOTO_DISTRACAO` saves the demonstration pose. The panel's visual comparison uses Agumon. We still need to review the animation of other species in play.

**Camera and impact in Native Forest.** The passage from the plaza into the forest triggers the opening camera framing against Agumon. Where the flame or punch hits the target determines the direction of the reaction. Blocking and both impact types use the external bank `recursos/dados/poses-reacao.dat`. To check the disc data, run `node exportar-reacao.mjs --verificar` and `node exportar-poses-reacao.mjs --verificar`. In the `impacto_da_abertura_no_ciclo_doze` test, `DW_FOTO_REACAO` saves the [comparison](Progresso.html#reacao) frame. The test with 141 profiles verifies clip loading. In-game activation is limited to the plaza route.

The [camera test](Progresso.html#camera) reproduces bone 1 positions and scrolling from a playthrough on the disc. To check the map matrices, run `python -B exportar-cameras-combate.py --verificar`. With the project's Rust environment active, run the following in the game folder.

```powershell
cargo test --release --locked --offline camera_combate
```

All 13 decision points use the position immediately before the random draw. In this run, the initial midpoint of the two fighters on the XZ plane was (1805, 1676) and the scroll offset was (320, 90). The NPC's origin in MAYO00.MAP differs from its position at the start of battle. The game applies this setup only when arriving from the plaza through MAYO00/2. The gym entrance through MAYO00/0 has a different origin. The command `node exportar-ossos-combate.mjs --verificar` compares heights extracted from the disc with reference frames. On the plaza route, the decision to charge now uses the opponent's body position before the step. Replaying five damage reactions uses the impact point and the partner's position on each tick. Run `python -B verificar-recuo.py --verificar` to check the disc capture and all 205 steps.

**Clock and meals.** The care minute counter follows the clock in the game state. Training around 9 a.m. preserves your partner's feeding window. The test includes loading a game state with an older fractional time value into memory and crossing into a new day. [Clock results](Progresso.html#refeicao).

**Returning from Ancient Dino Region.** After you recruit Centarumon, the exit to Amida Forest uses the map's north entrance. Previously, the arrival point triggered an immediate trip back. The tests `voltar_do_bosque_sem_repetir_a_travessia` and `caminhar_pelos_tres_corredores_de_amida` check the arrival and all three paths.

**Agumon at the item bank.** Compare [the counter before and after the change](Guiche.html). The clerk's display position keeps his face in front of the safe. The test `agumon_visivel_atras_do_balcao` checks face and iris colors at 24 points in time and verifies that no part of his body overlaps the countertop. The walkthrough test opens the bank and checks balances after depositing and withdrawing the same item.

**From the opening to the Prosperous City medal.** The test `agumon_palmon_e_kunemon_desde_a_abertura` starts a new game without a memory card, collects Tokomon's kit once and reaches three prosperity points using the items and stats earned in play. See the [continuous run](Progresso.html#continuo). The test was extended through [Betamon, the bridge repair and the return to the bank](Progresso.html#betamon). Waiting and walking are sped up. The same game continued to [Centarumon and Ancient Dino Region](Progresso.html#amida). After sleeping without saving, the player visits the clinic and gives a bandage to [Unimon](Progresso.html#unimon). The run continued through the gym to [Gabumon and Sukamon](Progresso.html#mirante), picking up the Old Rod along the way. Next came [Elecmon and Biyomon](Progresso.html#savana). The same run reached [Coelamon and the farm on day 3](Progresso.html#coelamon) with 14 prosperity points. The test now continues from [Palmon's harvest](Progresso.html#colheita) to [Bakemon's cemetery](Progresso.html#bakemon), reaching 16 prosperity points. The same game then reached [Seadramon's lake and Kuwagamon's gym](Progresso.html#seadramon) with 20 points. After crossing back with the Blue Flute, the pair reached [Patamon in the savanna](Progresso.html#patamon) with 21 points. The tamer then crossed Misty Trees, reached the cove and beat [Penguinmon at curling](Progresso.html#penguinmon), reaching 22 prosperity points. At the eastern igloo, the tamer traded Giant Meat for an Auto Pilot, then returned to town through the south entrance and stopped at Patamon's shop. On day 4, [Agumon digivolved into Greymon at the gym](Progresso.html#mojyamon). After six deliveries for Drimogemon, the tamer bought recovery items and meat. On day 6, Greymon defeated both guardians and [recruited Angemon](Progresso.html#angemon). The pair made four more deliveries and beat Meramon that same day. On day 9, the pair [recruited Drimogemon and returned by the shortcut](Progresso.html#tunel). After six trades with Mojyamon and selling the disks, the pair returned to Jijimon and [won Greymon's challenge](Progresso.html#greymon). They then returned to Beetle Land and [recruited Kabuterimon](Progresso.html#besouros), reaching 32 prosperity points. After facing Tyrannomon and Meteormon, the pair [returned with the new resident](Progresso.html#bosque) with 34 prosperity points. The partner slept in town without saving. On day 10, the pair followed Yuramon's two clues and [returned from Great Canyon with Birdramon](Progresso.html#canion), reaching 23 residents and 36 prosperity points. They went back on Birdramon's Express and [rescued Shellmon](Progresso.html#shellmon), bringing the totals to 24 residents and 38 prosperity points. That same morning, they [traveled with Whamon to the cave](Progresso.html#whamon), returning to Freezeland with 25 residents and 40 prosperity points. On the way back, the pair [met Ogremon again in the mine](Progresso.html#ogremon) and returned to the cabin on day 10 with 26 residents and 42 prosperity points. Enter through the forest. After the announcement, talk to both Agumon before leaving the room. The pair went to [Factorial Town](Progresso.html#fatorial), learned about the shift change, fought Giromon and helped Numemon. After the repair and a night's sleep, they returned to the factory and recruited Andromon and Giromon. The jukebox was tested at the restaurant with 29 residents and 49 prosperity points. Taking the route opened by Kunemon, the tamer faced [Ninjamon on the bridge](Progresso.html#ninjamon) and returned to town with 30 residents and 51 prosperity points. After the announcement, visit the shop and listen to both sets of tips upstairs. In this same game, Leomon helped Patamon on day 2. The tamer followed the miner's clue on day 11 and returned to the lookout with Greymon to [hand over the stone](Progresso.html#leomon). The city reached 31 residents and 53 points. If your backpack is full, press **C** to pick up the stone later. On day 12, the pair reached the [Statue Clearing](Progresso.html#kokatorimon) at 4 a.m., recruited Kokatorimon and returned to the plaza with 32 residents and 55 points. Enter the clearing between 4 a.m. and 6:59 a.m. to find the bird. The pair recruited [Etemon](Progresso.html#etemon), bought the Golden Banana and found [Vademon](Progresso.html#vademon) on Mt. Panorama. After four shifts in the canyon, [Monochromon](Progresso.html#monochromon) joined the city. In Freezeland, Greymon won the [rematch against Garurumon](Progresso.html#garurumon) without orders from the tamer. Then [Vegiemon](Progresso.html#vegiemon) took over the farm and three [rare Digimon](Progresso.html#raros) moved to town. The route takes in the south shore and all three [Mojyamon](Progresso.html#nove-trocas) posts before [Frigimon's rescue and invitation](Progresso.html#resgate-iglu). At [Overdell Mansion](Progresso.html#resgate-mansao), Etemon then faced Tekkamon and SkullGreymon. The climb up [Mt. Infinity](Progresso.html#subida-monte) reached Megadramon. The game continued through [the ending and a second ascent](Progresso.html#retorno-ao-cume). At this point the run had completed 46 of 48 milestones and recruited 48 of 50 residents. One step in the ending credits three residents at once. The game continued through [Botamon's birth and digivolution into Numemon](Progresso.html#renascimento) on day 24. Later on day 24, Monzaemon and Nanimon brought the population to 50 and the city reached 100 prosperity points. [See the sequence and log](Progresso.html#cidade-prospera). Enemies at the lookout start appearing only on the next visit. See the [four farewells](Progresso.html#despedida). Biyomon's farewell was checked in [all four corners of the savanna](Progresso.html#biyomon).

**Walking with Greymon.** Your partner leaves more room for their head when following the tamer. [Compare the day 10 images](Progresso.html#distancia).

**Training at Green Gym.** Kabuterimon improves the HP, Defense and Speed stations. Kuwagamon improves MP, Offense and Brains. Each training session during the first two life stages counts toward the chosen station. On the tenth session, the station's multiplier increases by 20% before rounding. The Brains class uses the MP count. Your partner keeps these bonuses after digivolving. Older memory cards start with the count at zero because they did not record the stage at which each training session took place.

**Finding Greymon the challenger.** After reaching 15 prosperity points, talk to Jijimon with a Champion or higher as your partner. Walk a few steps south after leaving the small house. At the renovated house, the encounter starts right at the exit. The battle begins when the conversation ends. After you win, close the announcement to receive two prosperity points.

**Opening the shortcut.** At the worksite, empty each box and return it to Drimogemon. Watch the boulder being removed and continue to Meramon. After winning, talk to Drimogemon in the shortcut tunnel. Return after three day changes and finish the conversation. To cross, confirm entry from either the forest or the plains.

**Finding Angemon.** Enter the sanctuary with a Vaccine-type partner, examine the statue and step back until the passage opens. After finding the light, take the stairs back to the pedestal. In this run, prosperity rises from 22 to 24 when you close the announcement. At Jijimon's house, Angemon introduces himself the first time you talk and can give up to three hints on later visits.

**Patamon's three battles.** In Gear Savanna, speak to Patamon and press **X** to advance the challenge. You cannot flee during combat. After each of the first two wins, **X** accepts the rematch and **C** or **Esc** ends the sequence. If you decline, the next attempt starts from the first fight. Prepare recovery items before the encounter. Your partner carries HP and MP over between rounds. Each win earns 500 Bits. The city gains one point when you close the last message.

The 22-second preview (`testes/patamon-CB9421DB.mp4`) shows the farewell in a test scene. In the game, actor 151 uses three animations and two expressions during this conversation. The commands `node poses-patamon.mjs --verificar` and `python -B efeito-patamon.py --verificar` check poses, faces and audio against the local copy. The PC framing and exit timing still need a visual comparison with the console.

**Cemetery and Beetle Land.** Watch [Bakemon leave](Progresso.html#gestos) and review [Kuwagamon's dialogue](Progresso.html#academia). All three cemetery clips belong to actor 157. Run `node poses-bakemon.mjs --verificar` and `python -B efeito-bakemon.py --verificar` to check the data against the disc. Running time is estimated and the sound lacks the console's reverb.

**Resuming the fight.** The pause from the **You decide** command continues during the damage reaction. Your partner makes the next choice only after they are free to act. The test `pausa_livre_termina_apos_reacao` replays contacts from 62 pauses. To check the ticks in the disc recording, run `python -B verificar-duracao-pausa.py --verificar`.

**Pauses during automatic selection.** In the Agumon battle reached from the plaza, **You decide** can randomly select a technique or an empty slot from the three regular slots. An empty slot starts an 80-tick pause without spending MP. The special move is handled separately. To verify the capture of 32 local duels, run `python -B verificar-pausa-parceiro.py --verificar`. The test `voce_decide_pode_pausar_sem_gastar_pm` covers all 65 opening selection values, including both wait ranges. The PC version uses its own random number generator. See the [comparison data](Progresso.html#pausa).

**Spit Fire in the opening.** The flame follows Agumon's mouth during the windup and travels in a straight line after launch. The charging light uses the visual position of the jaw, estimated from the mesh height. The simulation uses the disc's chain of four joints across all 4,096 directions. This integration is still specific to the Agumon fight reached from the plaza. See the [visual comparison](Progresso.html#chama) and verify the data with `node exportar-boca.mjs --verificar` and `python -B verificar-chama.py --verificar`. The 354 contacts come from 32 variations and one control game. The test supplies the flame with the support positions from the tick before launch and the recorded flight time, so it does not measure hit rates in unrestricted play.

Audio has four tracks and six effects. The automated mixer check runs without physical audio output.

## Verification and building

In PowerShell, from the `pc` folder, run `.\COMPILAR.ps1 -Testar -Offline` to test and rebuild with local dependencies. Omit `-Offline` if you have no Cargo cache. The script uses the project's local Rust installation when available. Keep the folder of previously converted assets. If the game window is open, the script leaves the running executable in place.

To run the walkthrough test without rebuilding, use `Start-Process -FilePath '.\Digimon World PC.exe' -ArgumentList '--teste' -WindowStyle Hidden -Wait`. The test uses a temporary game and only checks that it can read the existing save. The [testes](testes/) folder receives screenshots, the area report and the result. Runtime errors go to `erro-pc.txt` or `testes/erro.txt`.

After the full walkthrough, the optional `node testar-galeria.cjs` check compares map shortcuts, images, menus and totals in [Comparar.html](Comparar.html) with reports generated by the game. It uses Node.js only during the test and does not open the player's game.

References for the mechanics include the [battle setup](https://github.com/jype0/dw_decomp/blob/main/src/btl/battle_setup.c) and [move selection and damage](https://github.com/jype0/dw_decomp/blob/main/src/btl/battle_main.c) routines and the [raising guide](https://w.atwiki.jp/digimon_world/pages/70.html). See also the [clock](https://github.com/jype0/dw_decomp/blob/main/src/main/clock.c), [digivolution tiebreakers](https://github.com/jype0/dw_decomp/blob/main/src/main/evolution.c#L667-L833) and [bonus training](https://github.com/jype0/dw_decomp/blob/main/src/trn/trn_slots.c). The PC code implements some of these rules and uses data from the supplied copy.


### Life cycle

At the end of a natural lifespan, use the arrow keys and **X** or click to choose one of four Digi-Eggs. After hatching, you can keep your partner's name or choose another on the on-screen keyboard. If your partner loses all three lives to defeat or illness, the game chooses the egg.

Older memory cards without a generation clock start with three lives and 360 hours. The age already displayed stays the same. Conversion does not deduct time retroactively. The next time you save, the game stores the count.

[Watch the sequence at Jijimon's house](Progresso.html#renascimento)
