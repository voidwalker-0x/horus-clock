$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$assetsDir = Join-Path $root 'assets'
if (-not (Test-Path $assetsDir)) { New-Item -ItemType Directory -Path $assetsDir -Force | Out-Null }

function New-RoundedRectPath([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $r * 2.0
    $path.AddArc($x, $y, $d, $d, 180, 90)
    $path.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $path.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $path.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    return $path
}

function Render-HorusArcoSolar([int]$size) {
    # Always draw on a 1024x1024 supersampled canvas (4x of 256 grid) then downsample smoothly
    $hi = 1024
    $s = $hi / 256.0
    $master = New-Object System.Drawing.Bitmap($hi, $hi, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($master)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)

    # 1. Squircle background (12..244, r=54 on 256 grid)
    $sqRect = New-Object System.Drawing.RectangleF((12 * $s), (12 * $s), (232 * $s), (232 * $s))
    $sqPath = New-RoundedRectPath $sqRect.X $sqRect.Y $sqRect.Width $sqRect.Height (54 * $s)

    $bgBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        (New-Object System.Drawing.PointF((20 * $s), (16 * $s))),
        (New-Object System.Drawing.PointF((236 * $s), (240 * $s))),
        [System.Drawing.Color]::FromArgb(255, 34, 30, 26),
        [System.Drawing.Color]::FromArgb(255, 18, 16, 14)
    )
    $g.FillPath($bgBrush, $sqPath)

    # 2. Warm top-right amber radial glow clipped to squircle
    $g.SetClip($sqPath)
    $glowPath = New-Object System.Drawing.Drawing2D.GraphicsPath
    $glowR = 175 * $s
    $glowCx = 200 * $s
    $glowCy = 46 * $s
    $glowPath.AddEllipse($glowCx - $glowR, $glowCy - $glowR, $glowR * 2, $glowR * 2)
    $glowBrush = New-Object System.Drawing.Drawing2D.PathGradientBrush($glowPath)
    $glowBrush.CenterColor = [System.Drawing.Color]::FromArgb(88, 245, 158, 11)
    $glowBrush.SurroundColors = @([System.Drawing.Color]::FromArgb(0, 234, 88, 12))
    $g.FillEllipse($glowBrush, $glowCx - $glowR, $glowCy - $glowR, $glowR * 2, $glowR * 2)
    $g.ResetClip()

    # 3. Subtle rim
    $rimPath = New-RoundedRectPath (13.5 * $s) (13.5 * $s) (229 * $s) (229 * $s) (52.5 * $s)
    $rimPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(38, 250, 247, 242), (3 * $s))
    $g.DrawPath($rimPen, $rimPath)

    # 4. Circular track (r=76, width=16)
    $cx = 128 * $s
    $cy = 128 * $s
    $r = 76 * $s
    $trackPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(36, 250, 247, 242), (16 * $s))
    $g.DrawEllipse($trackPen, $cx - $r, $cy - $r, $r * 2, $r * 2)

    # 5. Luminous 240 deg solar arc from 12h (-90 deg) clockwise
    $arcGrad = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        (New-Object System.Drawing.PointF((110 * $s), (30 * $s))),
        (New-Object System.Drawing.PointF((220 * $s), (195 * $s))),
        [System.Drawing.Color]::FromArgb(255, 251, 191, 36),
        [System.Drawing.Color]::FromArgb(255, 234, 88, 12)
    )
    $arcGrad.WrapMode = [System.Drawing.Drawing2D.WrapMode]::TileFlipXY
    $arcPen = New-Object System.Drawing.Pen($arcGrad, (18 * $s))
    $arcPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $arcPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawArc($arcPen, $cx - $r, $cy - $r, $r * 2, $r * 2, -90, 240)

    # 6. Clock hands (12h + 4h)
    $h12Pen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255, 250, 247, 242), (11 * $s))
    $h12Pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $h12Pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawLine($h12Pen, $cx, $cy, (128 * $s), (82 * $s))

    $h4Pen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255, 251, 191, 36), (9 * $s))
    $h4Pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $h4Pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawLine($h4Pen, $cx, $cy, (164 * $s), (148 * $s))

    # 7. Central hub & 240 deg orb
    $hubOuter = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 234, 88, 12))
    $hubInner = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 250, 247, 242))
    $orbBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 251, 146, 60))

    $g.FillEllipse($hubOuter, $cx - (14 * $s), $cy - (14 * $s), (28 * $s), (28 * $s))
    $g.FillEllipse($hubInner, $cx - (6.5 * $s), $cy - (6.5 * $s), (13 * $s), (13 * $s))

    # 240 deg from 12h is 150 deg standard GDI+ angle: x = 128 + 76*cos(150)=62.18, y = 128 + 76*sin(150)=166
    $orbX = 62.2 * $s
    $orbY = 166.0 * $s
    $g.FillEllipse($orbBrush, $orbX - (10 * $s), $orbY - (10 * $s), (20 * $s), (20 * $s))

    # Dispose GDI objects
    foreach ($obj in @($g, $sqPath, $bgBrush, $glowPath, $glowBrush, $rimPath, $rimPen, $trackPen, $arcGrad, $arcPen, $h12Pen, $h4Pen, $hubOuter, $hubInner, $orbBrush)) {
        $obj.Dispose()
    }

    if ($size -eq $hi) { return $master }

    $out = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $og = [System.Drawing.Graphics]::FromImage($out)
    $og.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $og.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $og.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $og.Clear([System.Drawing.Color]::Transparent)
    $og.DrawImage($master, 0, 0, $size, $size)
    $og.Dispose()
    $master.Dispose()
    return $out
}

# Export PNG sizes + ICO
$sizes = @(16, 24, 32, 48, 64, 256)
$pngBlobs = @()

foreach ($sz in $sizes) {
    $bmp = Render-HorusArcoSolar $sz
    if ($sz -eq 256) {
        $bmp.Save((Join-Path $assetsDir 'icon_256.png'), [System.Drawing.Imaging.ImageFormat]::Png)
    }
    if ($sz -eq 32) {
        $bmp.Save((Join-Path $assetsDir 'icon_32.png'), [System.Drawing.Imaging.ImageFormat]::Png)
        # Write exact RGBA raw buffer (4096 bytes) for tao/tray-icon
        $rgba = New-Object byte[] ($sz * $sz * 4)
        $pos = 0
        for ($y = 0; $y -lt $sz; $y++) {
            for ($x = 0; $x -lt $sz; $x++) {
                $c = $bmp.GetPixel($x, $y)
                $rgba[$pos++] = $c.R
                $rgba[$pos++] = $c.G
                $rgba[$pos++] = $c.B
                $rgba[$pos++] = $c.A
            }
        }
        [System.IO.File]::WriteAllBytes((Join-Path $assetsDir 'icon_32.rgba'), $rgba)
    }

    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngBlobs += ,@($sz, $ms.ToArray())
    $ms.Dispose()
    $bmp.Dispose()
}

# Assemble valid multi-resolution PNG-backed ICO
$icoPath = Join-Path $assetsDir 'app.ico'
$fs = New-Object System.IO.FileStream($icoPath, [System.IO.FileMode]::Create)
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([uint16]0)                   # Reserved
$bw.Write([uint16]1)                   # Type = ICO
$bw.Write([uint16]$pngBlobs.Count)     # Image count

$offset = 6 + (16 * $pngBlobs.Count)
foreach ($entry in $pngBlobs) {
    $sz = [int]$entry[0]
    $bytes = [byte[]]$entry[1]
    $dim = if ($sz -ge 256) { [byte]0 } else { [byte]$sz }
    $bw.Write($dim)                    # Width
    $bw.Write($dim)                    # Height
    $bw.Write([byte]0)                 # Color palette
    $bw.Write([byte]0)                 # Reserved
    $bw.Write([uint16]1)               # Color planes
    $bw.Write([uint16]32)              # BPP
    $bw.Write([uint32]$bytes.Length)   # Size
    $bw.Write([uint32]$offset)         # Offset
    $offset += $bytes.Length
}
foreach ($entry in $pngBlobs) {
    $bw.Write([byte[]]$entry[1])
}
$bw.Dispose()
$fs.Dispose()

Write-Output "ICONS_GENERATED"
Get-ChildItem $assetsDir | Select-Object Name, Length | Format-Table -AutoSize
