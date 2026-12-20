# Offline comparison of the original art archive and unmodified Verify PNGs.
param([Parameter(Mandatory)][string]$Review, [string]$Baseline)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$game = Split-Path $PSScriptRoot
$root = Join-Path $game 'target/reviews'
$art = Join-Path (Split-Path $game) 'fantasysim-items/2026/Requirements/Fantasy_City_Builder_Concept_Art.zip'
foreach ($id in @($Review,$Baseline)) {
    if (!$id) {continue}
    if ($id -notmatch '^\d{8}-\d{6}-\d{3}$') {throw 'Supply a Verify folder name'}
    $report = Get-Content (Join-Path $root "$id/report.json") -Raw | ConvertFrom-Json
    if ($report.status -ne 'passed') {throw "Review $id did not pass"}
}
$html = [Text.StringBuilder]::new()
[void]$html.AppendLine('<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><title>Fantasy Observer | Art review</title>
<style>body{background:#101a23;color:#f8efe3;margin:3vw;font:17px/1.5 system-ui}h1,h2{font:normal 2.1em Georgia;margin:12px 0}h1{font-size:clamp(36px,5vw,76px)}figcaption,small,summary{color:#f2c875;letter-spacing:.06em}figure{margin:0;min-width:0}section{border-top:1px solid #756247;margin-top:42px;padding-top:14px}div{display:grid;grid-template-columns:1fr 1fr;gap:18px}img{width:100%;display:block;margin:8px 0 16px}summary{cursor:pointer}details figure{max-width:900px;margin-top:16px}p{max-width:85ch;color:#d7e0e5}@media(max-width:850px){div{grid-template-columns:1fr}}</style>
<small>FANTASY OBSERVER &nbsp; / &nbsp; ART REVIEW</small><h1>Walking through Alder Vale</h1><p>Original plates from the Art Direction v0.1 companion archive compared with unedited Observer Engine captures from Free Build. The review builds a town using live simulation rules. The paintings set the visual direction. Cameras and layouts vary. Choose an image for a closer look.</p>
<style>figure button{background:none;padding:0;border:none;display:block;width:100%;cursor:zoom-in}dialog{border:1px solid #f2c875;background:#101a23;color:white;width:95vw;padding:1vw}dialog::backdrop{background:#071017ed}dialog button{background:#f2c875;padding:8px 16px;cursor:pointer}dialog img{max-height:82vh;object-fit:contain}</style>
<dialog><form method=dialog><button>Close</button> <span></span></form><img alt=""></dialog>
<script>document.addEventListener("click", e=>{
 const button=e.target.closest("figure button")
 if(!button)return
 const source=button.querySelector("img"), modal=document.querySelector("dialog")
 modal.querySelector("span").textContent=source.alt
 const image=modal.querySelector("img")
 image.src=source.src
 image.alt=source.alt
 modal.showModal()
})</script>')
[void]$html.AppendLine("<small>Capture $Review</small>")
function Add-ArtFrame([string]$label, [byte[]]$image) {
    [void]$html.Append("<figure><figcaption>$label</figcaption><button><img loading='lazy' alt='$label' src='data:image/png;base64,")
    [void]$html.Append([Convert]::ToBase64String($image))
    [void]$html.AppendLine("'></button></figure>")
}
function Add-Comparison([int]$plate,[string]$title,[string]$view,[string]$note,[string]$old) {
    $prefix = '{0:D2}_' -f $plate
    $entry = $archive.Entries | Where-Object { $_.Name.StartsWith($prefix) }
    $stream = $entry.Open()
    $buffer = [IO.MemoryStream]::new()
    try {
        $stream.CopyTo($buffer)
        [void]$html.AppendLine("<section><h2>$title</h2><div>")
        Add-ArtFrame "Art Direction &middot; page $($plate + 2)" $buffer.ToArray()
    } finally {
        $stream.Dispose()
        $buffer.Dispose()
    }
    Add-ArtFrame "Alder Vale &middot; $view" ([IO.File]::ReadAllBytes((Join-Path $root "$Review/$view.png")))
    [void]$html.AppendLine("</div><p>$note</p>")
    if ($Baseline -and (Test-Path -LiteralPath (Join-Path $root "$Baseline/$view.png"))) {
        $old = $view
    }
    if ($old -and $Baseline -and (Test-Path -LiteralPath (Join-Path $root "$Baseline/$old.png"))) {
        [void]$html.AppendLine("<details><summary>Earlier build &middot; $Baseline</summary>")
        Add-ArtFrame "Earlier view &middot; $old" ([IO.File]::ReadAllBytes((Join-Path $root "$Baseline/$old.png")))
        [void]$html.AppendLine('</details>')
    }
    [void]$html.AppendLine('</section>')
}
$archive = [IO.Compression.ZipFile]::OpenRead($art)
try {
    Add-Comparison 1 'The river crossing' 'vale_capital' 'Compare the bridge arches, sun banners, blue spires and layering of the distant hills. Construction levels the ground around town. Look beyond the rooftops for rolling terrain and fields.' 'vale_overlook'
    if (Test-Path -LiteralPath (Join-Path $root "$Review/vale_gables.png")) {
        Add-Comparison 1 'Gables and gardens' 'vale_gables' 'Look at the dormers, swept eaves, flower boxes and orchard trees from the opposite side of the street.'
    }
    if (Test-Path -LiteralPath (Join-Path $root "$Review/vale_hill.png")) {
        Add-Comparison 2 'Windmill village from the hill' 'vale_hill' 'Follow the road from the bridge to the fields, the mill and the red cottage on the far side. The next sequence keeps the town and weather fixed.'
        [void]$html.AppendLine('<section><h2>From the crossing to the garden door</h2><p>Page 13 &middot; Move the camera along the road through 20 engine frames. The simulation is paused. Use the slider to check the silhouette and sight lines.</p>
<style>#walk img{margin:0;max-height:70vh;object-fit:contain}#walk button{background:#f2c875;color:#101a23;padding:.6em 1.3em;font:inherit;cursor:pointer}#walk input{width:55%;vertical-align:middle;accent-color:#f2c875}</style>
<section id=walk><button type=button>Play</button> <input type=range aria-label="Approach frame" min=0 max=19 value=0> <output>1 / 20</output>')
        foreach ($i in 0..19) {
            $frame = 'vale_walk{0:d2}.png' -f $i
            $src = [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $root "$Review/$frame")))
            [void]$html.AppendLine("<img hidden alt='$frame' src='data:image/png;base64,$src'>")
        }
        [void]$html.AppendLine('</section></section><script>
        {
          const w=document.getElementById("walk"), frames=w.querySelectorAll("img"), slider=w.querySelector("input"), play=w.querySelector("button")
          let timer
          function show(i){
            frames.forEach((img,j)=>img.hidden=i!==j)
            w.querySelector("output").textContent=(i+1)+" / 20"
            slider.value=i
          }
          function stop(){clearInterval(timer);timer=null;play.textContent="Play"}
          slider.oninput=()=>{stop();show(+slider.value)}
          play.onclick=()=>{
            if(timer){stop();return}
            if(+slider.value===19)show(0)
            play.textContent="Pause"
            timer=setInterval(()=>{show(+slider.value+1);if(+slider.value===19)stop()},200)
          }
          show(0)
        }
        </script><style>#walk img[hidden]{display:none}</style>')
        Add-Comparison 9 'Looking along the crossing' 'vale_walk00' 'Follow the same stone street as in the hill view. This camera is on foot.'
        Add-Comparison 2 'The garden cottage' 'vale_walk19' 'Find the path from the street to the door. Compare the front garden and entrance with the following view.'
        if (Test-Path -LiteralPath (Join-Path $root "$Review/vale_heir.png")) {
            [void]$html.AppendLine('<section><h2>Thirty-one years later</h2><div>')
            Add-ArtFrame "Original household" ([IO.File]::ReadAllBytes((Join-Path $root "$Review/vale_walk19.png")))
            Add-ArtFrame "After inheritance" ([IO.File]::ReadAllBytes((Join-Path $root "$Review/vale_heir.png")))
            [void]$html.AppendLine('</div><p>Page 13 &middot; Look for the new clay tiles near the ridge. The garden path and doorway stay in place. The household history records the date.</p></section>')
        }
        Add-Comparison 8 'The same door after dusk' 'vale_return' 'Only the lighting changes for this pair. The clock and placement remain fixed to isolate changes in visibility.'
    }
    Add-Comparison 2 'Farm country' 'vale_mill' 'Compare the sail cloth, timber supports and stonework. The edge of the farm now supports a grazing strip.'
    if (Test-Path -LiteralPath (Join-Path $root "$Review/vale_pasture.png")) {
        Add-Comparison 2 'Grazing beside the crops' 'vale_pasture' 'The same farm from the rear fence. Cattle and sheep graze on a strip within the developed plot.'
    }
    Add-Comparison 3 'Copperdeep' 'free_copperdeep' 'Compare the illuminated foundry walk above the excavation and the central lift. The reference stacks occupied streets across several terraces.'
    Add-Comparison 4 'Among the boughs' 'free_boughs' 'Look at flowering beds and trees behind the houses, and hanging gardens in the surrounding forest. Its edges still follow the build grid.'
    Add-Comparison 5 'Market square' 'vale_court' 'The fountain shares a working market plot. Its compact court has less gathering space than the illustration.' 'vale_lane'
    if (Test-Path -LiteralPath (Join-Path $root "$Review/vale_faces.png")) {
        Add-Comparison 5 'Residents at eye level' 'vale_faces' 'U frames an actual passerby. Compare the faces, stance and layered clothing with the painted market.'
        Add-Comparison 5 'Market street' 'vale_market' 'Open the earlier build to compare the same street, including the people further along the road.'
    }
    if (Test-Path -LiteralPath (Join-Path $root "$Review/lantern_cargo.png")) {
        Add-Comparison 5 'Customs delivery' 'lantern_cargo' 'A working porter collects cargo at the depot. Look at the loaded pack and the cart after unloading.'
    }
    Add-Comparison 6 'The ferry quay' 'creator_quay' 'Look for the customs pennants, stacked cargo and foam following the working ferry. The painted harbor opens onto the sea.'
    Add-Comparison 7 'The stronghold' 'vale_spires' 'Compare the raised citadel, waterside rock face and fortified entrance. The painting has a longer approach and deeper courtyard.'
    Add-Comparison 8 'Lantern Street' 'vale_festival' 'Compare the light on stone paving, the sky and the illuminated windows. The painting has a denser evening crowd.' 'vale_evening'
    if (Test-Path -LiteralPath (Join-Path $root "$Review/vale_lanterns.png")) {
        Add-Comparison 8 'After dusk' 'vale_lanterns' 'Compare foot traffic, lit diamond panes and the changing light on clothing and paving with the daytime market.'
    }
    Add-Comparison 9 'In the saddle' 'vale_ride' 'The mounted view follows streets in the live city. Compare the height of the eye and the framing of the approach.'
    Add-Comparison 10 'Planning a road' 'vale_plan' 'The tool shows price, road surface, frontage and endpoints. The game follows the tile grid.' 'vale_plan'
} finally {
    $archive.Dispose()
}
[void]$html.AppendLine('</html>')
$output = Join-Path $root "$Review-art-review.html"
[IO.File]::WriteAllText($output,$html.ToString(),[Text.Encoding]::UTF8)
Write-Output $output
