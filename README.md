# AURA

> **(LEMBRANDO QUE ESTA BUILD FOI TESTADA E FEITA DIRETAMENTE PARA MEU PC "GTX1660 6GB, 16RAM, WIN10, DRIVER 621.57 E XEON E5 2640 V3)**
> **(E CASO TENHA CONFIGURAÇÕES PRONTA NO SETTINGS.INI FORAM FEITAS TOTALMENTE PARA MINHA CONFIGURAÇÃO)**
>
> **(NOTE: THIS BUILD WAS TESTED AND MADE FOR MY PC: GTX 1660 6GB, 16 GB RAM, WIN10, DRIVER 621.57, XEON E5-2640 V3)**
> **(ANY READY-MADE SETTINGS IN SETTINGS.INI WERE MADE ENTIRELY FOR MY CONFIGURATION)**

> **Placas / Cards:** NVIDIA GTX 16 / RTX: [AURA v1.1.2](https://github.com/nogueiraaaabb/aura/releases/tag/v1.1.2) · AMD RX 6000+: [AURA AMD v1.1.2](https://github.com/nogueiraaaabb/aura/releases/tag/v1.1.2-amd)
>
> **Sem suporte / Not supported:** RX 580 / RX 570, GTX 10xx, processadores sem AVX2 / CPUs without AVX2.
>
> O motor da v1.1.x fica no branch [`aura-engine`](https://github.com/nogueiraaaabb/aura/tree/aura-engine). / The v1.1.x engine is in the [`aura-engine`](https://github.com/nogueiraaaabb/aura/tree/aura-engine) branch.

**AURA** is a fork of [larp](https://github.com/larpcity/larp), the Xbox Series to Windows Direct3D 12 compatibility layer, with additions from other community projects (see Credits). It is made for **NVIDIA GeForce GTX 16 series** cards (DXR tier 1.0, no hardware ray tracing).

**AURA** é um fork do [larp](https://github.com/larpcity/larp), a camada de compatibilidade Xbox Series → Windows Direct3D 12, com complementos de outros projetos da comunidade (veja Créditos). Ele é feito para placas **NVIDIA GeForce GTX série 16** (DXR 1.0, sem ray tracing por hardware).

> AURA contains **no game files, code or assets**, and **no shader or pipeline cache**: each PC builds its own on the first start. / O AURA **não contém arquivos, código nem conteúdo do jogo**, nem **cache de shaders ou pipelines**: cada PC compila o seu na primeira abertura.

---

## English

### What AURA changes

| Area | What it does |
|---|---|
| Software ray tracing | Runs on DXR 1.0 NVIDIA cards: ray walks always miss, and the 64 shaders those drivers refuse (error `0x80070057`) are left out |
| Interior lighting without RT | Ambient light for interiors; a sunlit window no longer floods a room, less indoor haze |
| Frame pacing | 20 real fps on an exact grid with even pacing (a late frame never shortens the next). Frame generation is included but off for now (stability first) |
| Dynamic detail distance | Object detail distance follows the real frame rate to hold 20 fps |
| Stable FPS over long sessions | On cards under 10 GB, the memory holding the game's render targets is kept on the card, so FPS no longer collapses after 15–90 minutes |
| NVIDIA crash fix | `aura.cmd` checks the NVIDIA shader heap and sets it to 1024 MiB (asks for administrator once; prevents `0x887A0005`) |
| Load/save crash fix | While the game holds play for streaming (load, save, cutscene) with its streaming memory full, memory is lent instead of refused (no `0x80000003` crash, no stuck screen after Save game) |

### Install
1. Download the zip for your card from [Releases](https://github.com/nogueiraaaabb/aura/releases) and extract all of it to a folder of yours.
2. Open **`Aura Launcher.exe`** in the main folder (requires .NET Framework 4.8).
3. On the files page, pick your game's **`game_scarlett_master.exe`** and apply.
4. NVIDIA cards with 6 to 10 GB: in *Settings → AURA tools*, click the NVIDIA fix once (or run `fix-nvidia-crash-1024-ADMIN.cmd` as administrator).
5. Start the game from the home page. The first start compiles pipelines for your card (slow, once).
6. Coming from another version: keep your `saves` and `settings.ini` (in `data\7952987A`), delete the old folder, extract the new one and paste both back.

Without the launcher: `bin\configure.cmd`, then `aura.cmd`.

---

## Português (Brasil)

### O que o AURA muda

| Área | O que faz |
|---|---|
| Ray tracing em software | Roda em placas NVIDIA DXR 1.0: os raios sempre "erram" e os 64 shaders que esses drivers recusam (erro `0x80070057`) ficam de fora |
| Luz de interiores sem RT | Luz ambiente nos interiores; janela ao sol não estoura mais a sala, menos névoa dentro de casa |
| Ritmo de frames | 20 fps reais numa grade exata com ritmo uniforme (um frame atrasado não encurta o próximo). A geração de frames vem incluída mas desligada por enquanto (primeiro estabilizar) |
| Distância de detalhe dinâmica | A distância de detalhe dos objetos acompanha o FPS real para segurar 20 fps |
| FPS estável em sessões longas | Em placas com menos de 10 GB, a memória dos alvos de renderização do jogo fica presa na placa, e o FPS não despenca mais depois de 15–90 minutos |
| Correção de crash NVIDIA | O `aura.cmd` confere o heap de shaders da NVIDIA e coloca em 1024 MiB (pede administrador uma vez; evita o `0x887A0005`) |
| Correção do crash ao carregar/salvar | Quando o jogo segura a partida para carregar o mundo (carregar, salvar, cutscene) com a memória de streaming cheia, a memória é emprestada em vez de recusada (sem crash `0x80000003`, sem tela travada depois de Salvar jogo) |

### Instalação
1. Baixe o zip da sua placa em [Releases](https://github.com/nogueiraaaabb/aura/releases) e extraia tudo numa pasta sua.
2. Abra o **`Aura Launcher.exe`** da pasta principal (requer .NET Framework 4.8).
3. Em **Arquivos**, escolha o **`game_scarlett_master.exe`** do seu jogo e clique em **Aplicar configurações**.
4. Placas NVIDIA de 6 a 10 GB: em **Configurações → Ferramentas do AURA**, clique em **Correção NVIDIA** uma vez (ou rode `fix-nvidia-crash-1024-ADMIN.cmd` como administrador).
5. Inicie o jogo na tela inicial. A primeira abertura compila as pipelines para a sua placa (demora, uma vez só).
6. Vem de outra versão: guarde os `saves` e o `settings.ini` (em `data\7952987A`), exclua a pasta antiga, extraia a nova e cole os dois de volta.

Sem o launcher: `bin\configure.cmd` e depois `aura.cmd`.

---

## Credits / Créditos

AURA is GPL-3.0-or-later, like the projects it is built from. / O AURA é GPL-3.0-ou-posterior, como os projetos de que é feito.

- **[KevinVenancio](https://github.com/KevinVenancio) / Blinqdoo** — contributor: fix for the white grain on windows and the haze indoors (#55). / contribuidor: correção do granulado branco nas janelas e da névoa nos interiores (#55).
- **[TrustNo1/Darner](https://git.gtahub.st/TrustNo1/Darner)** (GPL-3.0) — lighting without ray tracing since v1.1.1. / luz sem ray tracing desde a v1.1.1.
- **iBraga29** (Fluxer) — the Aura Launcher (not under the GPL, distributed with permission). / o Aura Launcher (fora da GPL, distribuído com autorização).
- **[Letilav](https://github.com/letilav0/VISE)** — VISE, the optional mod loader. / VISE, o carregador de mods opcional.
- **[larpcity/larp](https://github.com/larpcity/larp)** — the base (larp 1.3.0) and the render-target residency fix (v1.3.1-rc.2). Upstream README: [`docs/README-larpcity.md`](docs/README-larpcity.md).
- **[Fall3D2/Larp-Fall](https://github.com/Fall3D2/Larp-Fall)** v3.0.0 — ambient lighting without RT and the frame generation integration.
- **MrEikka / [jaxe](https://git.gtahub.st/MrEikka/jaxe)** — origin of the frame generation code.
- **port-gellhorn** — CPU instruction patches and audio decode thread.
- **[ka1qux/clancy-larp](https://github.com/ka1qux/clancy-larp)**, **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)**, **[Androtim/MiniXS](https://github.com/Androtim/MiniXS)**, **[shadder6/SHADDER](https://github.com/shadder6/SHADDER)**, **[SpaYco/OceanDrive](https://oceanport.site/SpaYco/OceanDrive)**, **[gamingwithhomie69/larpcity](https://git.gtahub.st/gamingwithhomie69/larpcity)** — studied for pacing, memory and NVIDIA fixes.

AURA is not affiliated with any of the projects above. / O AURA não tem vínculo com nenhum dos projetos acima.

## License / Licença
[GPL-3.0-or-later](LICENSE).
