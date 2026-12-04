# Icebreaker : lance un serveur pour un lieu de la campagne.
#
#   .\icebreaker.ps1 campagne                (port 14100 ; le village de la campagne ; chaque expédition part dans
#                                             un serveur d'instance qu'il lance, décision 0025 : ports 14200 à
#                                             14299, assets\icebreaker\instances.ron)
#   .\icebreaker.ps1 donjon -Site Gnarling   (port 14110)
#   .\icebreaker.ps1 donjon -Site Genere     (port 14110 ; donjon de notre générateur, jalon G ; mission :
#                                             -Taille -Objectif -Region -Saison -Difficulte -Ennemis -Faction -Race)
#   .\icebreaker.ps1 donjon -Site Grotte     (port 14140 ; grotte façon Deep Rock Galactic, jalon K)
#   .\icebreaker.ps1 route                   (port 14120, pas encore fait : P.1)
#   .\icebreaker.ps1 village                 (port 14100 ; -Site Town, CliffTown, DesertCity,
#                                             SavannahTown ou CoastalTown, Town par défaut)
#   .\icebreaker.ps1 entrainement            (port 14150 ; lieu d'entraînement, jalon O : un plateau, sa propre
#                                             partie, tout se règle par /entrainement)
#   .\icebreaker.ps1 mod                     (construit le mod dans assets\plugins ; le serveur
#                                             doit être compilé avec --features plugins)
#   .\icebreaker.ps1 caverne                 (atelier des grottes, jalon U : compile le générateur pour le
#                                             navigateur et sert l'atelier sur http://localhost:8096, où
#                                             l'on enregistre des presets dans formes.ron)
#   .\icebreaker.ps1 salles                  (atelier des salles, F.15 : http://localhost:8097, où l'on meuble
#                                             les salles du donjon au bloc près avec les objets de Veloren)
#   .\icebreaker.ps1 donjon-atelier          (atelier du donjon, F.34 : http://localhost:8098, le plan du donjon
#                                             généré étage par étage, des curseurs, les presets de formes.ron)
#   .\icebreaker.ps1 animations              (atelier des animations, jalon AN : http://localhost:8101, les gestes
#                                             de combat joués par le vrai système, hitboxes comprises)
#   .\icebreaker.ps1 canyon                  (atelier des canyons, jalon CY : http://localhost:8100, le canyon en
#                                             3D, des curseurs, les presets de canyons\formes.ron)
#   .\icebreaker.ps1 equilibrage             (réécrit docs\icebreaker\equilibrage.xlsx, la vue d'ensemble de
#                                             l'équilibrage, jalon EQ ; fermer le classeur avant)
#
# Un lieu seul (donjon) tire son lieu à chaque lancement (graine au hasard, ou -Seed) sur la carte commune des
# instances ; le village garde sa graine pour toute la partie.
# Les personnages sont communs à tous les lieux : ils vivent dans la partie, userdata-icebreaker\parties\<nom>
# (-Partie <nom>, la dernière jouée par défaut).
# Dans le jeu : Multijoueur, serveur « localhost:<port> », n'importe quel pseudo.
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [ValidateSet("campagne", "village", "donjon", "route", "entrainement", "mod", "caverne", "salles", "donjon-atelier", "animations", "foret", "canyon", "equilibrage")]
    [string]$Lieu,
    # Site autour duquel le lieu est généré (par défaut : Gnarling au donjon, Town au village).
    [string]$Site,
    # Taille de la ville du village (Town seulement), de 0.03 (hameau) à 1.0 (grande ville).
    [double]$TailleVille = 1.0,
    # Taille du monde (2^Lg tronçons de côté) : 7 par défaut (4 km), 6 pour le village seul et l'entraînement.
    [int]$Lg = 0,
    [int]$Seed = (Get-Random -Maximum 1000000),
    # Durée d'une journée en minutes réelles (1 min réelle = 30 min de carte).
    [double]$DayLength = 48.0,
    # Port du serveur, à la place de celui du lieu (pour lancer deux serveurs du même lieu).
    [int]$Port = 0,
    # Lieu « Genere » : une seule salle à regarder (nom de fichier de assets\icebreaker\donjons\salles).
    [string]$Salle = "",
    # Lieu « Genere » : la mission (assets\icebreaker\donjons\generation.ron ; vide : valeur par défaut).
    [ValidateSet("", "small", "medium", "large")] [string]$Taille = "",
    [ValidateSet("", "killChief", "rescue", "loot", "clear", "explore", "bossLair")] [string]$Objectif = "",
    [ValidateSet("", "forest", "mountain", "swamp")] [string]$Region = "",
    [ValidateSet("", "spring", "summer", "autumn", "winter")] [string]$Saison = "",
    [ValidateSet("", "low", "medium", "high")] [string]$Ennemis = "",
    # Difficulté d'un lieu lancé seul (DF, donjon généré, grotte, forêt) : 1 à 6, assets/icebreaker/difficulte.ron ;
    # vide : celle par défaut. En campagne, chaque expédition choisit la sienne au départ.
    [ValidateSet("", "1", "2", "3", "4", "5", "6")] [string]$Difficulte = "",
    [ValidateSet("", "races", "gnarling", "adlet", "cultist")] [string]$Faction = "",
    # Race des ennemis (H.2, donjon généré et grotte) : au hasard par la graine sinon.
    [ValidateSet("", "human", "orc", "dwarf", "elf", "draugr", "danari")] [string]$Race = "",
    # Ambiance de la grotte (K.3) : champignons, cristaux ou ossuaire ; au hasard sinon.
    [string]$Ambiance = "",
    # Forme de la grotte (U.4) : un profil de assets\icebreaker\grottes\formes.ron (gouffre, plaine, chaos,
    # mixte) ; au hasard par la graine sinon.
    [string]$Profil = "",
    # Icebreaker X.10 : la partie (dossier userdata-icebreaker\parties\<nom>) ; par défaut ICEBREAKER_PARTIE
    # (hérité d'un serveur qui en lance un autre), sinon la dernière jouée, sinon « Partie 1 ».
    [string]$Partie = ""
)

$repo = $PSScriptRoot

# Le classeur d'équilibrage (docs/icebreaker/PLAN-PLAYTEST.md, § 8) : relit les chiffres du jeu dans assets\
# et réécrit docs\icebreaker\equilibrage.xlsx.
if ($Lieu -eq "equilibrage") {
    Push-Location $repo
    cargo run -p icebreaker-equilibrage
    $code = $LASTEXITCODE
    Pop-Location
    exit $code
}

# Le mod (docs/icebreaker/PLAN-MOD.md) : plugin WASM empaqueté comme Veloren l'attend, plugin.toml
# et module à la racine de l'archive.
if ($Lieu -eq "mod") {
    $src = "$repo\plugin\icebreaker"
    cargo build --release --target wasm32-wasip2 --manifest-path "$src\Cargo.toml"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $pack = "$src\target\pack"
    New-Item -ItemType Directory -Force $pack, "$repo\assets\plugins" | Out-Null
    Copy-Item "$src\target\wasm32-wasip2\release\icebreaker.wasm", "$src\plugin.toml" $pack
    tar -cf "$repo\assets\plugins\icebreaker.plugin.tar" -C $pack icebreaker.wasm plugin.toml
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "Icebreaker : mod pose dans assets\plugins\icebreaker.plugin.tar"
    exit 0
}

# L'atelier des grottes (docs/icebreaker/PLAN-CAVERNE.md) : le générateur en WebAssembly, écrit en base64 dans un
# script à côté de la page (elle s'ouvre aussi d'un double-clic, sans pouvoir enregistrer). Le serveur de l'atelier
# (icebreaker-caverne, bin atelier) sert la page et écrit les presets dans formes.ron, avec un commit (U.10).
if ($Lieu -eq "caverne") {
    cargo build -p icebreaker-caverne --release --lib --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Icebreaker : si la cible manque, lancer : rustup target add wasm32-unknown-unknown"
        exit $LASTEXITCODE
    }
    $wasm = [IO.File]::ReadAllBytes("$repo\target\wasm32-unknown-unknown\release\icebreaker_caverne.wasm")
    $page = "$repo\icebreaker-caverne\web"
    [IO.File]::WriteAllText("$page\caverne-wasm.js", "window.CAVERNE_WASM = '" + [Convert]::ToBase64String($wasm) + "';")
    cargo build -p icebreaker-caverne --release --bin atelier
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    # Si un atelier tourne déjà, celui-ci s'arrête (port pris) et la page s'ouvre sur l'autre.
    $atelier = Start-Process "$repo\target\release\atelier.exe" -WorkingDirectory $repo -NoNewWindow -PassThru
    Start-Sleep -Seconds 1
    Start-Process "http://localhost:8096"
    $atelier | Wait-Process
    exit 0
}

# Icebreaker FO.3 : l'atelier des forêts (docs/icebreaker/PLAN-FORET.md), fait comme celui des grottes : le générateur
# (icebreaker-foret) en WebAssembly à côté de la page, et un serveur qui écrit les presets dans forets\formes.ron (commit).
if ($Lieu -eq "foret") {
    cargo build -p icebreaker-foret --release --lib --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Icebreaker : si la cible manque, lancer : rustup target add wasm32-unknown-unknown"
        exit $LASTEXITCODE
    }
    $wasm = [IO.File]::ReadAllBytes("$repo\target\wasm32-unknown-unknown\release\icebreaker_foret.wasm")
    $page = "$repo\icebreaker-foret\web"
    [IO.File]::WriteAllText("$page\foret-wasm.js", "window.FORET_WASM = '" + [Convert]::ToBase64String($wasm) + "';")
    cargo build -p icebreaker-foret --release --bin atelier-foret
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $atelier = Start-Process "$repo\target\release\atelier-foret.exe" -WorkingDirectory $repo -NoNewWindow -PassThru
    Start-Sleep -Seconds 1
    Start-Process "http://localhost:8099"
    $atelier | Wait-Process
    exit 0
}

# Icebreaker CY.3 : l'atelier des canyons (docs/icebreaker/PLAN-CANYON.md), fait comme celui des forêts : le générateur
# (icebreaker-canyon) en WebAssembly à côté de la page, et un serveur qui écrit les presets dans canyons\formes.ron.
if ($Lieu -eq "canyon") {
    cargo build -p icebreaker-canyon --release --lib --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Icebreaker : si la cible manque, lancer : rustup target add wasm32-unknown-unknown"
        exit $LASTEXITCODE
    }
    $wasm = [IO.File]::ReadAllBytes("$repo\target\wasm32-unknown-unknown\release\icebreaker_canyon.wasm")
    $page = "$repo\icebreaker-canyon\web"
    [IO.File]::WriteAllText("$page\canyon-wasm.js", "window.CANYON_WASM = '" + [Convert]::ToBase64String($wasm) + "';")
    cargo build -p icebreaker-canyon --release --bin atelier-canyon
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $atelier = Start-Process "$repo\target\release\atelier-canyon.exe" -WorkingDirectory $repo -NoNewWindow -PassThru
    Start-Sleep -Seconds 1
    Start-Process "http://localhost:8100"
    $atelier | Wait-Process
    exit 0
}

# L'atelier des salles (docs/icebreaker/PLAN-PLAYTEST.md, F.15 à F.17) : le serveur sert la page, les objets de
# Veloren et les salles, et enregistre une salle (contrôle du jeu, fichier, commit).
if ($Lieu -eq "salles") {
    cargo build -p icebreaker-salles --bin atelier-salles
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $atelier = Start-Process "$repo\target\debug\atelier-salles.exe" -WorkingDirectory $repo -NoNewWindow -PassThru
    Start-Sleep -Seconds 2
    Start-Process "http://localhost:8097"
    $atelier | Wait-Process
    exit 0
}

# Icebreaker F.34 : l'atelier du donjon (PLAN-PLAYTEST.md, « Donjon souterrain ») : le plan du donjon généré par le
# générateur du jeu, des curseurs, les presets de donjons/formes.ron (commit).
if ($Lieu -eq "donjon-atelier") {
    cargo build -p icebreaker-salles --bin atelier-donjon
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $atelier = Start-Process "$repo\target\debug\atelier-donjon.exe" -WorkingDirectory $repo -NoNewWindow -PassThru
    Start-Sleep -Seconds 2
    Start-Process "http://localhost:8098"
    $atelier | Wait-Process
    exit 0
}

# Icebreaker AN.4 : l'atelier des animations (PLAN-ANIMATIONS.md) : le serveur calcule les gestes avec le vrai
# système de combat et sert la page.
if ($Lieu -eq "animations") {
    cargo build -p icebreaker-animations --bin atelier-animations
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $atelier = Start-Process "$repo\target\debug\atelier-animations.exe" -WorkingDirectory $repo -NoNewWindow -PassThru
    Start-Sleep -Seconds 2
    Start-Process "http://localhost:8101"
    $atelier | Wait-Process
    exit 0
}

$ports = @{ campagne = 14100; village = 14100; donjon = 14110; route = 14120; entrainement = 14150 }
if ($Lieu -eq "route") {
    Write-Host "Le lieu « $Lieu » n'est pas encore fait (voir docs/icebreaker/PLAN.md)."
    exit 1
}
if (-not $Site) { $Site = @{ campagne = "Town"; village = "Town"; donjon = "Gnarling"; entrainement = "Entrainement" }[$Lieu] }
# 7 partout depuis IN.11 : la campagne n'a plus d'emplacements à loger, mais un lieu seul prend la carte des instances.
if (-not $Lg) { $Lg = if ($Lieu -in "village", "entrainement") { 6 } else { 7 } }

$root = "$repo\userdata-icebreaker"
# Le monde de la campagne a son dossier à lui, à côté des parties (personnages, caisse, entrepôt…).
$ud = if ($Lieu -eq "campagne") { "$root\monde" } else { "$root\$Lieu" }
$port = if ($Port) { $Port } else { $ports[$Lieu] }

# Icebreaker X.10 : une partie = un dossier de userdata-icebreaker\parties. L'ancienne campagne unique
# (userdata-icebreaker\campagne) devient « Partie 1 », une seule fois.
$parties = "$root\parties"
if (-not (Test-Path $parties) -and (Test-Path "$root\campagne")) {
    New-Item -ItemType Directory -Force $parties | Out-Null
    Move-Item "$root\campagne" "$parties\Partie 1"
    Write-Host "Icebreaker : l'ancienne campagne devient la partie « Partie 1 »"
}
if (-not $Partie) { $Partie = $env:ICEBREAKER_PARTIE }
if (-not $Partie -and (Test-Path "$parties\derniere.txt")) {
    $Partie = (Get-Content "$parties\derniere.txt" -TotalCount 1 -Encoding utf8).Trim()
}
if (-not $Partie) { $Partie = "Partie 1" }
$campagne = "$parties\$Partie"
# Icebreaker O : le lieu d'entraînement a sa partie à lui, hors des parties de la campagne.
$entrainement = $Lieu -eq "entrainement"
if ($entrainement) { $Partie = "Entrainement"; $campagne = "$ud\partie" }

# Monde neuf à chaque lancement ; les personnages restent dans la partie.
Remove-Item -Recurse -Force "$ud\server\rtsim" -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$ud\server\server_config", "$ud\server-cli", $campagne | Out-Null

# Les lecteurs RON refusent le BOM : UTF-8 sans BOM. Les champs absents prennent leur valeur par défaut.
$utf8 = New-Object Text.UTF8Encoding($false)
# La dernière partie jouée, et celle de ce serveur (le menu refuse d'y envoyer pour une autre partie).
if (-not $entrainement) { [IO.File]::WriteAllText("$parties\derniere.txt", $Partie, $utf8) }
[IO.File]::WriteAllText("$ud\partie.txt", $Partie, $utf8)

# Le village (seul ou dans la campagne) garde sa graine pour toute la partie : ses maisons (bâties ou à bâtir)
# restent à leur place.
$graineVillage = "$campagne\$Lieu-graine.txt"
if ($Lieu -in "village", "campagne", "entrainement" -and -not $PSBoundParameters.ContainsKey("Seed")) {
    if (Test-Path $graineVillage) { $Seed = [int](Get-Content $graineVillage -TotalCount 1) }
    else { Set-Content -Path $graineVillage -Value $Seed -Encoding ascii }
}

# Icebreaker : le terrain du village (graine gardée par la partie) est enregistré dans maps\ au premier
# lancement, puis relu : le serveur démarre bien plus vite.
# Icebreaker IN.11 : un lieu lancé seul prend la carte commune des instances d'expédition (assets\icebreaker\
# instances.ron : graine_carte, lg) : même graine (-Seed) et même forme, même lieu qu'en expédition, et le serveur
# démarre en une seconde. La graine du lieu est dans son contrat (plus bas), pas dans celle du monde.
$graineMonde = if ($Lieu -eq "donjon") { 1 } else { $Seed }
$carte = if ($Lieu -eq "donjon") { "LoadOrGenerate(name: `"instance-lg$Lg`", opts: (x_lg: $Lg, y_lg: $Lg))" }
else { "LoadOrGenerate(name: `"$Lieu-$Seed-lg$Lg`", opts: (x_lg: $Lg, y_lg: $Lg))" }

[IO.File]::WriteAllText("$ud\server\server_config\settings.ron", @"
(
    gameserver_protocols: [Tcp(address: "0.0.0.0:$port")],
    auth_server_address: None,
    query_address: None,
    world_seed: $graineMonde,
    server_name: "Icebreaker - $Lieu",
    day_length: $DayLength,
    map_file: Some($carte),
)
"@, $utf8)
[IO.File]::WriteAllText("$ud\server-cli\settings.ron", @"
(
    web_address: "127.0.0.1:$($port + 1)",
)
"@, $utf8)

$env:VELOREN_USERDATA = $ud
$env:ICEBREAKER_CAMPAIGN_DIR = $campagne
$env:ICEBREAKER_PARTIE = $Partie
$env:ICEBREAKER_INSTANCE_SITE = $Site
$env:ICEBREAKER_CAMPAGNE = if ($Lieu -eq "campagne") { "1" } else { $null }
# Charrette et registre commun (jalon R) : on arrive en fantôme au village ; un donjon seul garde l'écran de Veloren.
$env:ICEBREAKER_REGISTRE = if ($Lieu -in "campagne", "village") { "1" } else { $null }
$env:ICEBREAKER_TOWN_SIZE = $TailleVille.ToString([Globalization.CultureInfo]::InvariantCulture)
$env:ICEBREAKER_DONJON_SALLE = $Salle
# Icebreaker IN.11 (décision 0025) : un lieu lancé seul tire son lieu d'un contrat, comme l'instance d'une
# expédition (common/src/icebreaker_contrat.rs) : la graine, la mission du donjon, la difficulté, la race, l'ambiance
# de la grotte et la forme (-Profil : donjons, grottes, forets ou canyons/formes.ron). Sans port de retour : ce
# serveur ne s'arrête pas de lui-même et ne rend rien à un village.
if ($Lieu -eq "donjon") {
    $champs = @("lieu: `"$Site`"", "graine: $Seed")
    if ($Difficulte) { $champs += "difficulte: Some($Difficulte)" }
    $textes = @{ profil = $Profil; espece = $Race; taille = $Taille; objectif = $Objectif; faction = $Faction
        region = $Region; saison = $Saison; ennemis = $Ennemis; ambiance = $Ambiance }
    foreach ($cle in $textes.Keys) { if ($textes[$cle]) { $champs += "$cle`: Some(`"$($textes[$cle])`")" } }
    [IO.File]::WriteAllText("$ud\contrat.ron", "(" + ($champs -join ", ") + ")", $utf8)
    $env:ICEBREAKER_CONTRAT = "$ud\contrat.ron"
} else { $env:ICEBREAKER_CONTRAT = $null }
Write-Host "Icebreaker : $Lieu ($Site), partie « $Partie », graine $Seed, port $port"
Set-Location $repo
& ".\target\debug\veloren-server-cli.exe" --no-auth
