$allTitles = @()
Get-ChildItem "1_UEVR\Profiles" -Directory | Where-Object { !$_.Name.StartsWith('_') } | ForEach-Object { $allTitles += $_.Name }
Get-ChildItem "2_Game_Mods\Standalone Games" -Directory | ForEach-Object { $allTitles += $_.Name }
Get-ChildItem "2_Game_Mods\Praydog", "2_Game_Mods\Capcom RE Engine (praydog)" -Directory -ErrorAction SilentlyContinue | Where-Object { !$_.Name.StartsWith('Guides') } | ForEach-Object { $allTitles += $_.Name }
$allTitles = $allTitles | Select-Object -Unique

$installed = @{}
@("C:\Program Files (x86)\Steam", "D:\SteamLibrary", "H:\SteamLibrary") | ForEach-Object {
    $dir = Join-Path $_ "steamapps"
    if (Test-Path $dir) {
        Get-ChildItem $dir -Filter "appmanifest_*.acf" | ForEach-Object {
            $raw = Get-Content $_.FullName -Raw
            $n = if ($raw -match '"name"\s+"([^"]+)"') { $matches[1] } else { "" }
            $id = if ($raw -match '"appid"\s+"(\d+)"') { $matches[1] } else { "" }
            if ($n -and $id) { $installed[$n] = $id }
        }
    }
}

$results = [ordered]@{}

# Known Epic Games
$epicGames = @{
    "Severed Steel" = "7179f095efcc4f92a950a6d9dbd9c602"
    "F.I.S.T." = "bf4808b3395b43fb80afbe6773e1661f"
    "Close to the Sun" = "Silene"
    "Kid A Mnesia" = "33411619626243f1859d0b7fb5cc5405"
    "Kid A Mnesia Exhibition" = "33411619626243f1859d0b7fb5cc5405"
    "Supraland" = "1b037ad2c1e94e7e996b4a16f741025a"
    "Stranded Deep" = "02107cba432c4551a027d25d597adc49"
    "Kao the Kangaroo" = "7763cb8916654651a50593a813ae7c38"
    "Ghostrunner" = "00a6566c7f8e434f81014e03b306443c"
    "Robo Recall" = "RoboRecall"
}

# Known manual Steam overrides
$manualSteam = @{
    "Claybook" = "661920"
    "DeathlyStillnessGame" = "1727650"
    "Estranged Act II" = "582890"
    "FrostRunner" = "922440"
    "NanoPlus" = "1496180"
}

foreach ($title in $allTitles) {
    if ($epicGames.ContainsKey($title)) {
        $results[$title] = @{ store = "Epic"; id = $epicGames[$title]; name = $title }
        continue
    }

    if ($manualSteam.ContainsKey($title)) {
        $results[$title] = @{ store = "Steam"; id = $manualSteam[$title]; name = $title }
        continue
    }

    $clean = $title.ToLower() -replace '[\s\-_:\.]', ''
    $matched = $false
    foreach ($instName in $installed.Keys) {
        $c = $instName.ToLower() -replace '[\s\-_:\.]', ''
        if ($c -eq $clean -or ($clean.Length -ge 6 -and ($c.Contains($clean) -or $clean.Contains($c)))) {
            $results[$title] = @{ store = "Steam"; id = $installed[$instName]; name = $instName }
            $matched = $true
            break
        }
    }

    if (!$matched) {
        # Query Steam Store Suggest API
        $searchTitle = $title -creplace '([a-z])([A-Z])', '$1 $2' # split CamelCase
        $searchTitle = $searchTitle -replace '(?i)\s*(VR|Mod|Profile|Demo|Remake)\s*$', ''
        $term = [System.Uri]::EscapeDataString($searchTitle.Trim())
        try {
            $html = Invoke-RestMethod -Uri "https://store.steampowered.com/search/suggest?term=$term&f=games&cc=DE&l=german" -TimeoutSec 3
            $m = [regex]::Matches($html, 'href="https://store.steampowered.com/app/(\d+)/([^/?"]+)')
            if ($m.Count -gt 0) {
                $chosen = $m | Where-Object { $_.Groups[2].Value -notmatch '(?i)(Soundtrack|DLC|Pack|Expansion|Season_Pass)' } | Select-Object -First 1
                if (!$chosen) { $chosen = $m[0] }
                $appId = $chosen.Groups[1].Value
                $appName = $chosen.Groups[2].Value -replace '_', ' '
                $results[$title] = @{ store = "Steam"; id = $appId; name = $appName }
            }
        } catch {
            # continue
        }
        Start-Sleep -Milliseconds 40
    }
}

$results | ConvertTo-Json -Depth 3 | Set-Content "vr-mod-manager\src-tauri\src\store_db.json" -Encoding UTF8
Write-Output "Done! Mapped $($results.Count) of $($allTitles.Count) titles."
