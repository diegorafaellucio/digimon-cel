# Native Windows preview

[Project overview](../README.md) · [Build instructions](../README.md#building-the-native-preview) · [Full PC manual](LEIA-ME.md)

This directory contains the Rust implementation of the PC preview and the tools used to check its behavior. The executable and local resources are excluded from Git. The manual keeps its original filename because the local comparison tools use it.

## Find a section

| Topic | Manual |
| --- | --- |
| Getting started | [First game](LEIA-ME.md#your-first-game) · [Controls](LEIA-ME.md#controls) · [3D viewer](LEIA-ME.md#3d-viewer) |
| Life in File City | [Services and training](LEIA-ME.md#services-and-training) · [Shop](LEIA-ME.md#item-shop-and-second-floor) · [Restaurant and jukebox](LEIA-ME.md#market-stall-restaurant-and-jukebox) |
| Partner care | [Lighting and animations](LEIA-ME.md#lighting-and-partner-animations) · [Battles and care](LEIA-ME.md#battles-and-care) · [Item-based digivolution](LEIA-ME.md#item-based-digivolution) |
| Exploring the island | [Atlas](LEIA-ME.md#atlas-and-model-viewer) · [Great Canyon](LEIA-ME.md#great-canyon-and-ogremons-fortress) · [Factorial Town](LEIA-ME.md#factorial-town) · [Mt. Infinity](LEIA-ME.md#the-waterfall-and-mt-infinity) |
| Combat | [Technique notes](LEIA-ME.md#power-crane) · [After battle](LEIA-ME.md#after-battle) · [Greymon's Arena](LEIA-ME.md#greymons-arena) · [Beetle Cup](LEIA-ME.md#beetle-cup) |
| Project status | [Coverage and limitations](LEIA-ME.md#coverage-and-limitations) |

## Reading the test results

Recruitment, prosperity, maps and combat techniques are tracked separately. For example, a scripted playthrough reached all 48 recruitment milestones and 100 prosperity points across two generations. That run checked a specific route through the campaign. It leaves other choices, encounters and timing differences to verify.

The [Rust sources](src/) include the campaign tests and the individual mechanic checks. The [test fixtures](testes/) contain measurements used by some of those checks. References to videos, screenshots, full playthrough logs and local dashboards in the manual describe the development setup. Their supporting media are kept outside Git.
