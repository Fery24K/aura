# AURA RX 580 (EXPERIMENTAL): starts the game with bin\aura.exe and waits for it to end.
# Started by aura.cmd. Settings: the RX 580 8 GB profile this runtime was tested with,
# plus AURA's, as its NVIDIA build: fps not capped (no frame generation for now,
# steady first), dynamic object detail distance, indoor haze and white specks bounded.
param([switch]$SunShadow, [switch]$KeepQuality, [switch]$NoSound)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $PSScriptRoot
$bin = $PSScriptRoot
$dirFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path -LiteralPath $dirFile)) { throw 'no game-dir.txt: run configure.cmd first / rode o configure.cmd primeiro' }
$GameDir = (Get-Content -LiteralPath $dirFile -TotalCount 1).Trim()
$game = Join-Path $GameDir 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $game)) { throw "no game_scarlett_master.exe in ${GameDir}: run configure.cmd again" }
$Exe = Join-Path $bin 'aura.exe'
if (Get-Process aura -ErrorAction SilentlyContinue) { throw 'AURA is already running / o AURA ja esta aberto' }

Get-ChildItem Env:VICTORY_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }
$settings = @{
    OUTPUT = '1280x720'; UPSCALER = '6'; PANEL = '1'; AMBIENT = '0.85'; AMBIENT_SHADE = '0.85,0.35'; AMBIENT_FLOOR = '0.15'; SKIP_CLEAR = '1'; SKIP_MOVIES = '1'; PROCESS_PRIORITY = 'normal'
    # 8 GB card. LEVELS_ON_DEMAND: a texture level whose memory is not the texture's own
    # (the next texture packed there, or not mapped) is never shown: no other texture's
    # bytes on a face up close (v1.0.1: leaves on Jason's beard).
    RESIDENCY = '1'; RESIDENCY_LIMITED = '1'; LEVELS_ON_DEMAND = '1'; LEVELS_MIN_KB = '64'; TEXTURE_POOL = '1'; POOL_BLOCK_MB = '16'
    POOL_SPARE_BLOCKS = '4'; POOL_STAGING_BLOCKS = '2'; RIPE_BLOCKS = '2'; TEXTURE_KEEP = '2'; TEXTURE_OVERFLOW_L0 = '1'
    L0_MAX_MB = '4096'; CARD_ROOM_FOR_TARGETS_MB = '384'; CARD_ROOM_FOR_BUFFERS = '0'; CARD_BUFFERS_MIN_MB = '1'
    BAKE_TEXTURES_MS = '8000'; TEXTURE_NO_WAIT = '1'
    # submission
    RELAY = '1'; CARD_STEPS = '2'; FILL_TITLE = '1'; WIDE_BACK = '1'; CARD_REHASH_RUNS = '1'; JOIN_COPIES = '1'
    INDIRECT_WINDOW = '1'; RELAY_COPY = '1'; PLACED_ORDER = '1'; INDIRECT_BATCH = '2'; MESH_BATCH = '8'; MESH_SLOT_MB = '32'; JOIN_PARTS = '16'
    CARD_AWAKE = '0'
    # 6 core CPU
    MAP_THREADS = '1'; TITLE_HIGHEST = '-1'; THIN = '1'; THIN_THREADS = '4'; LAND_THREADS = '2'; PIPELINE_BOOK = '1'
    # AURA
    FRAME_INTERVAL_MS = '16.667'; DYN_LOD = '15,19,0.5,0.75'; AMBIENT_ALPHA = '1'
    DATA_DIR = (Join-Path $here 'data'); CACHE_DIR = (Join-Path $here 'cache')
}
# Resolucao / resolution: options.ini beside aura.cmd (criado na primeira vez / made on the
# first start). Formato LARGURAxALTURA, ex. 1920x1080. Vale ao abrir o jogo.
$optFile = Join-Path $here 'options.ini'
if (-not (Test-Path -LiteralPath $optFile)) {
    @(
        '; AURA RX 580: resolucao de saida do jogo (LARGURAxALTURA). Vale ao abrir o jogo.'
        '; AURA RX 580: the game''s output resolution (WIDTHxHEIGHT). Taken at the next start.'
        '; 1280x720, 1600x900, 1920x1080, 2560x1440...'
        'resolution = 1280x720'
    ) | Set-Content -LiteralPath $optFile -Encoding ascii
}
foreach ($line in Get-Content -LiteralPath $optFile) {
    if ($line -match '^\s*(resolution|resolucao)\s*=\s*(\d{3,5})\s*[xX]\s*(\d{3,5})\s*$') {
        $settings['OUTPUT'] = "$($Matches[2])x$($Matches[3])"
    }
}
Write-Host "resolucao / resolution: $($settings['OUTPUT']) (options.ini)"
foreach ($k in $settings.Keys) { Set-Item "Env:VICTORY_$k" $settings[$k] }
# Som ligado (na v1.0.0 vinha desligado). Sem som: aura.cmd -NoSound
if ($NoSound) { $env:VICTORY_AUDIO = 'off' }

# In-memory byte patches (address=new:expected); the file on disk is not touched, and a patch is
# only applied where the expected bytes are found.
$patch = @('0x28d0d60=31c0c3:ffc9f7c1f7ffffff0f94c0c3')
if (-not $KeepQuality) {
    # quality settings (the idea and most addresses are from ToLIManl/VIctory-Hydra's engine.rs, GPL-3.0-or-later):
    # volumetrics 128, LOD scale 0.05, small object cull 3.5, vehicle LOD bias 1.5
    $patch += @(
        '0x1c9bea0=31c085c9b980000000c605c48b8b0601909090c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3:31c085c9b980000000c605c48b8b06010f9fc0c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3',
        '0x224360a=b8cdcccc3d8905ebabf107c5f96ec090:c5fa1086d4000000c5fa1105e6abf107',
        '0x2243651=c705f161600400006040909090909090:c5fa10860c010000c5fa1105eb616004',
        '0x2243720=c70526d1d9060000c03f909090:c5fa108684010000e813bcca03',
        '0x1df504d=c5f81105af913608:c5f81105ab913608'
    )
    # trees, water, reflections, terrain detail
    $patch += @(
        '0x22436ff=31c990909090:8b8e78010000',
        '0x2243715=31c990909090:8b8e78010000',
        '0x22436e9=31c990909090:8a8e7c010000',
        '0x224370a=31c990909090:8b8e80010000',
        '0x2243738=31c931d29090909090909090:8b8e800000008b96b8000000',
        '0x224375c=31c990909090:8b8e6c010000',
        '0x2243751=31c990909090:8b8ea8000000',
        '0x22436c7=31c990909090:8b8e94010000',
        '0x22436d5=31c990909090:8b8e90010000',
        '0x2243602=31c990:8b4e74',
        '0x5702764=39c09090:83797400',
        '0x5b830cf=b80001000090894604b89000000090894608:8b87a00100008946048b87a4010000894608',
        '0x5b83101=31c990909090:8b8fbc010000',
        '0x2243767=31c931d29090909090:8b4e608b96d0000000',
        '0x224361f=31c931d29090909090:8b4e708b9628010000',
        '0x2243639=31c090909090:8b86b0000000',
        '0x1a66060=41b90100000090:448b8f8c010000',
        '0x45f48b=9090909090909090:c5fa5f05457ab605'
    )
    if (-not $SunShadow) {
        $patch += @(
            '0x5705b63=c705cb72dd0200000000:c705cb72dd0204000000',
            '0x97dc50=b90000000083f800:b90400000083f804',
            '0xcc146b=c70000004842:c7003d8d3043',
            '0x1ce8bb7=be0002000083fa03eb0d:be0004000083fa03770d',
            '0x5ad0b19=31c090909090:8b805c010000',
            '0x22436f4=31c990909090:8b8e54010000',
            '0x5ad0a73=31c990909090:8a8e50010000',
            '0x5ad0a87=31c090909090:8a8659010000',
            '0x5ad0a66=c5f857c090909090:c5fa1086bc000000',
            '0x5ad09fd=c5f857c090909090:c5fa1086c4010000',
            '0xcc1a8c=31c990:8b4868',
            '0x2243775=31c99090909090:837e68030f9dc1'
        )
    }
}
$env:VICTORY_PATCH = $patch -join ','

# Passes left out on a card without ray tracing (bin\skip).
$skipFile = Join-Path $here 'data\skip.txt'
if (-not (Test-Path -LiteralPath $skipFile)) {
    New-Item -ItemType Directory -Force (Split-Path $skipFile) | Out-Null
    $first = foreach ($k in 'bvhskin', 'sptrace', 'sprays', 'spfilter', 'spinject', 'killfx') { '%0'; Get-Content (Join-Path $bin "skip\skip_$k.txt") }
    Set-Content -LiteralPath $skipFile $first
}
$env:VICTORY_SKIP_FILE = $skipFile

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $logs | Out-Null
$log = Join-Path $logs 'play.log'
Write-Host 'AURA RX 580 (EXPERIMENTAL)'
Write-Host "game: $GameDir"
Write-Host "log:  $log"
# memory watchdog: closes the game only when Windows is about to run out of commit
# (RAM + page file), before the whole PC stalls. Low free RAM alone is normal with
# 16 GB: the page file takes the rest (a run on 16 GB has 300-700 MB free and over
# 20 GB of commit left), so it is not a reason to close.
$watch = Start-Job -ScriptBlock {
    Start-Sleep 5
    while ($p = Get-Process aura -ErrorAction SilentlyContinue | Select-Object -First 1) {
        $commitLeft = (Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory / 1MB
        if ($commitLeft -lt 1.0) { Stop-Process -Id $p.Id -Force; return "closed by the memory watchdog: less than 1 GB of RAM + page file left ($([math]::Round($commitLeft, 2)) GB). Make the page file bigger (24 GB or more)." }
        Start-Sleep 2
    }
}
$p = Start-Process -FilePath $Exe -ArgumentList @('run', '--execute', '--console', 'series-s', "`"$game`"") -WorkingDirectory $bin -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
$said = Receive-Job $watch -Wait -AutoRemoveJob
if ($said) { $said; "AURA launcher: $said" | Add-Content $log }
$old = Join-Path $logs 'old'
New-Item -ItemType Directory -Force $old | Out-Null
Copy-Item -LiteralPath $log (Join-Path $old ('play-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.log'))
"exit code $($p.ExitCode)"
