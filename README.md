# VODKA-GTX

VODKA-GTX is an unofficial fork of **[VODKA](https://github.com/skuza-oss/vodka) by [skuza](https://ko-fi.com/skuza)**, changed to run on **NVIDIA GeForce GTX** cards and other GPUs without DirectX Raytracing tier 1.1.

> **Credit where it is due.** VODKA, its launcher, its performance work and almost everything in this repository are the work of **skuza** and the VODKA contributors, built on `larp`, VIctory and the other projects listed under [Credits](#credits). VODKA-GTX adds a handful of changes for GTX cards on top (listed [below](#what-vodka-gtx-changes)). If this fork is useful to you, please thank and support the original author:
>
> - Original project: [skuza-oss/vodka](https://github.com/skuza-oss/vodka) ([mirror](https://git.gtahub.st/skuza/vodka))
> - Support skuza: [Ko-fi](https://ko-fi.com/skuza)
> - VODKA community: [VODKA on Fluxer](https://fluxer.gg/KWtkSeP9)
>
> Please do not report VODKA-GTX problems to skuza or the VODKA community. Use this fork's [issues](https://github.com/vmtxx/vodka-gtx/issues) instead.

VODKA is a high-performance standalone Windows x64 fork of `larp`, an Xbox Series compatibility layer. It runs the title from a copy you supply.

**This repository and its release ZIP contain no original game files, game code, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the Xbox Series title. The project is independent of the game's developer and publisher. The replacement shaders are hand-written HLSL or adapted from the layer's own shader translation output (see [shaders/replace/README.md](shaders/replace/README.md)).

> [!WARNING]
> **On a GeForce GTX 1660 SUPER, the game is unplayable with VODKA-GTX.** It starts and runs, but at 20–30 fps even with FSR Ultra Performance. The 6 GB of VRAM is not enough, so some objects never load, and the low internal resolution makes the picture blurry. See [Status](#status). Treat this fork as an experiment, not a way to play the game on a GTX card.

## A side hobby: do not expect updates

VODKA-GTX is a **side hobby project**, worked on in spare time only. There is **no schedule, no support promise and no guarantee of updates**: it may go months without changes, fall behind upstream VODKA, or stop entirely. Issues and pull requests are welcome but may not get an answer.

The launcher never updates itself (see [below](#what-vodka-gtx-changes)). If you have an RTX card or a Radeon RX 6000 or newer, use [upstream VODKA](https://github.com/skuza-oss/vodka) instead: it is actively developed and gets fixes much sooner.

## What VODKA-GTX changes

Everything else behaves as in VODKA v0.7.3, on which this fork is based.

- **Ray-miss mode for GPUs without DXR tier 1.1.** VODKA traces rays with inline ray queries, which need DXR tier 1.1. GeForce GTX cards report tier 1.0 at most, so upstream VODKA skips every ray-traced pass on them (global illumination, irradiance, shadows, reflections), and the picture is very dark. VODKA-GTX runs those passes anyway, with every ray treated as a miss:
  - The build compiles a ray-free variant of each replacement shader that traces rays (59 of them, in `shader-replace/ray-miss/`), using [shaders/ray_miss.hlsli](shaders/ray_miss.hlsli).
  - The shader translator turns the ray queries it substitutes into misses.
  - The runtime binds a placeholder buffer where those passes expect ray-tracing data, instead of dropping them.

  Sky and ambient light come back. **Ray-traced shadows and ambient occlusion stay missing**, so nothing ever blocks sunlight or sky light: bright scenes can look washed out, and indoor areas can look too bright or leak light. The mode turns on by itself below tier 1.1, and the log says `host ray tracing: ray-miss mode`. Set `LARP_RT=miss` to force it on an RTX card for comparison.
- **FSR is recommended on GTX cards instead of DLSS.** DLSS needs an RTX card. On a GTX card the launcher uses FSR for Auto, the graphics presets, the recommended runtime downloads and frame generation. It also greys out the DLSS-only options (DLSS preset, Ray Reconstruction, INT8, MFG-Unlocker). NVIDIA Reflex stays available.
- **One data folder that survives reinstalls.** Saves, settings and shader caches live in `%LOCALAPPDATA%\VODKA-GTX-Data`, which the uninstaller never touches. **Settings → Folders → Storage** shows the folder and deletes any part of it.
- **Controller-only switch.** **Settings → Mouse & Keyboard → Input → Mouse & Keyboard** in the launcher turns keyboard and mouse input off, so the game reads only controllers (from its next start).
- **The launcher's shader check matches the build it ships with.** It verifies `shader-replace` against the shaders this checkout compiled, ray-miss variants included, rather than against upstream's official pack. That pack only matches when built with upstream's exact shader compiler.
- **Separate from an upstream install.** Binaries, archives, folders, shortcuts, the launcher's app ID (`app.skuza.vodka-gtx`) and build variables (`VODKA_GTX_*`) carry the VODKA-GTX name, so both can be installed side by side. Inside the launcher the program is still called VODKA.
- **No automatic updates.** The launcher never downloads or installs anything over itself, so an upstream VODKA release can never replace the GTX build. Download new versions by hand from this fork's releases.

See the [changelog](CHANGELOG.md) for details.

## Status

**Verdict: unplayable on the tested card.** VODKA-GTX has been tried on one card only: a GeForce GTX 1660 SUPER (6 GB, Turing, DXR tier 1.0) on Windows 11, with the Series S profile.

| | Result on the GTX 1660 SUPER |
| --- | --- |
| Frame rate | **20–30 fps**, even with FSR Ultra Performance |
| VRAM | 6 GB is not enough: **some objects do not load** |
| Image | FSR Ultra Performance renders at a third of the output resolution, so the picture is **blurry and looks poor** |

The game is too heavy for this card, and the ray-miss changes don't fix that: they only let the ray-traced passes run on a card without DXR tier 1.1. Other GTX cards are unlikely to do better. The GTX 10 series (Pascal) is untested and also lacks mesh shaders, which VODKA needs for some objects.

There may be no published release. If [Releases](https://github.com/vmtxx/vodka-gtx/releases) is empty, [build it yourself](#build-from-source).

## Requirements

- Windows 10 or 11 x64 and an x86-64-v3 CPU with AVX2. Linux support (Proton or Wine) is experimental: see the [Linux guide](linux/README.md).
- A Direct3D 12 GPU and driver with enhanced barriers, Shader Model 6.6, Resource Binding Tier 3 and 32-lane waves. GPUs without mesh shaders may show missing objects.
- Ray tracing:
  - **DXR tier 1.1** (GeForce RTX, Radeon RX 6000 and newer, Intel Arc): full ray-traced lighting, as in VODKA.
  - **Below DXR tier 1.1** (GeForce GTX): ray-miss mode, as described above.
- Microsoft Direct3D 12 Agility SDK 1.620.2 beside the executable. The launcher downloads it, plus FSR, SDL3 and the other runtimes you use, under **System → Runtimes**.

AMD Radeon support (RDNA 2 and newer) is experimental, as in upstream. Start with FSR. Selected Radeon RX 7000 cards enable the car glass shader. Other Radeon cards skip it, because some drivers hang or crash compiling it, and car windows may look dark or flicker. Set `LARP_AMD_GLASS_PREPASS=0` to turn it off.

## Install

**Portable ZIP:** download `vodka-gtx-win64.zip` and `SHA256SUMS.txt` from the same release. Check the hash with `Get-FileHash -Algorithm SHA256 .\vodka-gtx-win64.zip`, then extract the ZIP to a writable folder outside your game directory. To keep launcher settings beside the executable, create an empty `vodka-gtx-portable.txt` next to `vodka-gtx-launcher.exe` before the first start.

**Installer:** where a release includes `VODKA-GTX-Setup.exe`, check its hash the same way and choose a dedicated folder.

**Linux:** extract `vodka-gtx-linux-x86_64.tar.gz` on a Linux filesystem and run `./vodka-gtx-launcher` inside the `vodka-gtx` folder. See the [Linux guide](linux/README.md).

## Getting started

1. Keep `vodka-gtx-launcher.exe` beside `vodka-gtx.exe` and the `shader-replace` folder, and start the launcher.
2. On **Play**, choose your game folder, then install the recommended runtimes. On a GTX card these are the Agility SDK, FSR and SDL3.
3. Optionally run **Prepare shaders**. It translates the game's shaders ahead of time, so new areas stutter less.
4. Open **System**. It checks the usual causes of crashes and low frame rates: pagefile, NVIDIA shader cache profile, GPU choice, hardware scheduling, driver, RAM and disk space. **Apply all recommended** fixes most of them.

**Settings that give a GTX card the best chance** (still unplayable on the tested 6 GB card, see [Status](#status)):

- **Series S** profile with textures two levels down. The launcher suggests this for 6 GB cards and it lowers VRAM use, but objects can still fail to load.
- **FSR** upscaler. Performance or Ultra Performance gain frame rate at the cost of a very blurry picture.
- **FSR frame generation 2×** raises the displayed frame rate, not how responsive the game feels. FSR frame generation supports 2× only.

The first start after installing or updating rebuilds the shader and pipeline caches, which takes a while. **Settings → Folders → Storage** shows where your data is kept and how much space each part takes, and can delete the shader cache, the streaming cache, saves, save backups, game settings or everything.

### Command line

`vodka-gtx.exe` also runs without the launcher. Open PowerShell in the extracted folder:

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,FSR,SDL3
$env:LARP_FSR_PATH = Join-Path $PWD.Path 'fsr'
$env:LARP_RESOLUTION = '1920x1080'
.\vodka-gtx.exe run 'F:\Games\Xbox Series Title\game_scarlett_master.exe' --execute --console series-s
```

Run `.\vodka-gtx.exe config` to see the active data and cache paths. The launcher and the command line both keep saves, settings and shader caches in **`%LOCALAPPDATA%\VODKA-GTX-Data`** (`data` and `cache`), outside the install, so removing or reinstalling VODKA-GTX keeps them and a new install finds them again. Set `LARP_DATA_DIR` and `LARP_CACHE_DIR` to use other folders. A portable install (with `vodka-gtx-portable.txt`) keeps them beside the launcher instead. The launcher's own settings stay under `%APPDATA%\app.skuza.vodka-gtx`.

To translate shaders ahead of time from the command line:

```powershell
.\vodka-gtx.exe prepare-shaders 'F:\Games\Xbox Series Title' --pipelines
```

### Everything else

Controls (native keyboard and mouse, PlayStation controllers, `bindings.ini`), mods, ultrawide, the first-person camera, post-processing toggles, DLSS frame generation on RTX cards and the troubleshooting variables all work as in upstream VODKA. Their full guide is in the [VODKA README](https://github.com/skuza-oss/vodka#readme).

Useful in-game keys: **F9** performance overlay, **F10** settings and live controls editor, **Alt+Enter** borderless fullscreen.

For a repeatable GPU crash, turn on **Settings → Advanced → GPU crash details**, reproduce it and include the log in your report.

## Build from source

Install:
- Rust via rustup (the toolchain is pinned in `rust-toolchain.toml`);
- Visual Studio Build Tools with the C++ x64 workload and the Windows SDK;
- an x64 DirectX Shader Compiler (set `DXC` to pick one);
- for the launcher, Node.js 24, pnpm 11 and WebView2;
- NSIS, only for the installer.

The build needs about 25 GB of free disk space.

```powershell
.\scripts\check.ps1                   # tests: runtime and launcher (no game files needed)
.\scripts\build-release.ps1 -SkipInstaller -AllowDirty
```

The release script writes the portable folder, ZIP and checksums under `dist\`. `-AllowDirty` allows uncommitted changes, for local test builds. The script refuses to run while the release folder holds files it didn't create (for example runtimes the launcher downloaded there): move them out first, then back after the build.

One check fails by design in this fork: `v072_cache_compat`'s `shipped_replacements` compares the compiled shaders against upstream's v0.7.2 hashes, which only upstream's exact DXC reproduces.

## License

VODKA-GTX is licensed under **GPL-3.0-or-later**, like VODKA. See [LICENSE](LICENSE). Third-party source keeps its upstream notices.

This is a **modified version** of VODKA v0.7.3 by skuza. The changes, made by [vmtxx](https://github.com/vmtxx) in December 2026, are listed under [What VODKA-GTX changes](#what-vodka-gtx-changes) and in the [changelog](CHANGELOG.md). Each binary release must come with the complete corresponding source for that build, including its build scripts, shader sources and launcher sources ([GPLv3 section 6](https://www.gnu.org/licenses/gpl-3.0.html#section6)).

## Credits

**VODKA, by skuza**, is the project this fork is built on: its launcher, performance work, ports and integrations below were made or gathered by skuza and the VODKA contributors. [skuza-oss/vodka](https://github.com/skuza-oss/vodka) · [Ko-fi](https://ko-fi.com/skuza) · [Fluxer](https://fluxer.gg/KWtkSeP9).

VODKA's own credits, kept as upstream lists them:

- **VIctory**, by Marvisak and contributors, provides the original Xbox Series compatibility layer. [VIctory](https://github.com/Marvisak/VIctory).
- **XCL**, by ivall and contributors, served as a reference for title behavior. The resulting fixes were written in VIctory's code. [XCL](https://github.com/ivall/xcl).
- **larp (CNF build)** and its contributors provided the direct source base for VODKA. [CNF-larp-GTA-6](https://github.com/roystonfernz21/CNF-larp-GTA-6).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU, GPU, DXR, shader and correctness improvements. [larpcity/larp](https://github.com/larpcity/larp).
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided ported correctness, stability, performance and screen-effect fixes. [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **[@frizzynero](https://github.com/nerofrizzy)** (GitHub nerofrizzy) contributed the shader cache write fallback and opt-in sun-shadow tile packing, adapted from [Whiskey v0.1.1](https://github.com/nerofrizzy/Whiskey/releases/tag/v0.1.1).
- **[oVolkra](https://github.com/skuza-oss/vodka/pull/991)** corrected the layout of 3D texture mip levels across depth blocks in VODKA and [LarpCity](https://github.com/larpcity/larp/pull/4123).
- **[wh0am-i](https://github.com/skuza-oss/vodka/pull/1314)** contributed the design for retaining warm pipeline lists across configurations.
- **[borxR](https://github.com/skuza-oss/vodka/pull/1324)** contributed save read size checks.
- **[YCX81](https://github.com/skuza-oss/vodka/pull/1327)** contributed launcher diagnostics for fatal missing imports.
- **[CreativeNa](https://github.com/skuza-oss/vodka/issues/1323)** reported a compiler compatibility problem in two replacement shaders.
- **[VGLALALA](https://github.com/VGLALALA/vodka-rdna/pull/63)** identified five pixel shaders for the optional Radeon discard workaround.
- **[geektechniquestudios](https://github.com/larpcity/larp/pull/2998)** developed the fog tile bounds fix, ported to VODKA by **[rinsrevenge](https://github.com/skuza-oss/vodka/pull/404)**.
- **Darner**, by TrustNo1 and contributors, provided mouse and keyboard bindings, 1:1 mouse look, map and menu hooks, and post-processing toggles (originally by way of VIda and ZiZc3's VI-Patch), and the benchmark baseline. [Darner](https://git.gtahub.st/TrustNo1/Darner).
- Keyboard and mouse controls were also ported from `CNF-Mouse-Keyboard` and `Night6767/NativeKeyboardandMouse` (GPL-3.0-or-later).
- **VI-Ultrawide**, by outcome, provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), downloaded on demand with pinned SHA-256 verification, unlocks DLSS frame generation on RTX 20/30/40 cards. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async pipeline compilation, slow pipeline diagnostics, the Series S native TAAU fallback and the automatic NVIDIA shader-heap profile. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fixes, RAM and VRAM leak fixes, GPU overlap and ray-tracing improvements, and `larp-shader` passes.
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`), **MiniXS** (`Androtim/MiniXS`) and **Boxon** (`CaullenOmdahl/Boxon`), all GPL-3.0-or-later, provided filled mip levels, descriptor fixes, address-striped memory watching and worker scheduling improvements.
- **[recompdev/Tequila v0.1.0](https://github.com/recompdev/tequila/tree/b1bafc74a939a183e36f98b175cb277c15a50b1f)** (GNU GPL) contributed scheduling, pipeline retention and long-frame diagnostics.
