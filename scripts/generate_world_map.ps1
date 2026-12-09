param(
    [Parameter(Mandatory = $true)]
    [string]$SrcDump
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$outPath = Join-Path $root 'assets\world_map.png'

if (-not (Test-Path $SrcDump)) {
    throw "Natural Earth GeoJSON source not found at $SrcDump"
}

Write-Output "Reading Natural Earth 50m GeoJSON..."
$lines = Get-Content -Path $SrcDump -Encoding UTF8
$rawJson = ($lines | Select-Object -Skip 4) -join "`n"
# Unescape markdown backslashes emitted by markdown extractor (\_ \[ \])
$cleanJson = [regex]::Replace($rawJson, '\\([_\[\]])', '$1')

Add-Type -AssemblyName System.Web.Extensions
$ser = New-Object System.Web.Script.Serialization.JavaScriptSerializer
$ser.MaxJsonLength = [int]::MaxValue
$geo = $ser.DeserializeObject($cleanJson)

$W = 2560
$H = 1036
$LAT_MAX = 85.0
$LAT_MIN = -58.0
$LAT_SPAN = $LAT_MAX - $LAT_MIN

$bmp = New-Object System.Drawing.Bitmap($W, $H, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
$g.Clear([System.Drawing.Color]::Transparent)

$brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 120, 113, 108))

function Draw-PolygonRings($rings) {
    if (-not $rings -or $rings.Count -eq 0) { return }
    # Check bounding latitude of outer ring to exclude Antarctica (< -59)
    $outer = $rings[0]
    $maxLat = -999.0
    foreach ($pt in $outer) {
        $lat = [double]$pt[1]
        if ($lat -gt $maxLat) { $maxLat = $lat }
    }
    if ($maxLat -lt -59.0) { return }

    $path = New-Object System.Drawing.Drawing2D.GraphicsPath([System.Drawing.Drawing2D.FillMode]::Alternate)
    foreach ($ring in $rings) {
        if ($ring.Count -lt 3) { continue }
        $pts = New-Object 'System.Collections.Generic.List[System.Drawing.PointF]'
        foreach ($pt in $ring) {
            $lon = [double]$pt[0]
            $lat = [double]$pt[1]
            if ($lat -gt $LAT_MAX) { $lat = $LAT_MAX }
            if ($lat -lt $LAT_MIN) { $lat = $LAT_MIN }
            $x = [float]((($lon + 180.0) / 360.0) * $W)
            $y = [float]((($LAT_MAX - $lat) / $LAT_SPAN) * $H)
            $pts.Add((New-Object System.Drawing.PointF($x, $y)))
        }
        if ($pts.Count -ge 3) {
            $path.AddPolygon($pts.ToArray())
        }
    }
    $g.FillPath($brush, $path)
    $path.Dispose()
}

$featureCount = 0
foreach ($feat in $geo['features']) {
    $geom = $feat['geometry']
    if (-not $geom) { continue }
    $type = $geom['type']
    $coords = $geom['coordinates']
    if ($type -eq 'Polygon') {
        Draw-PolygonRings $coords
        $featureCount++
    } elseif ($type -eq 'MultiPolygon') {
        foreach ($poly in $coords) {
            Draw-PolygonRings $poly
        }
        $featureCount++
    }
}

$bmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
$brush.Dispose()
$g.Dispose()
$bmp.Dispose()

$fi = Get-Item $outPath
Write-Output "WORLD_MAP_CLEAN_OK features=$featureCount size=$($fi.Length)"
