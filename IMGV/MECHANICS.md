# IMGV mechanics sheet

Values read from Microsoft Photos (package 2026.11090.22001.0). Code was written from this sheet, not copied.
"estimated" = looked for in the original and not found; the number is IMGV's own choice.

## Viewer zoom (Lightbox.dll)

| value | source |
|---|---|
| Zoom steps 10, 25, 50, 75, 100, 200, 300, 400, 500, 600, 700, 800 % | static vector built in `0x180003130` from the doubles at `0x18068bce0..0x18068bd38`, read as "ZoomSteps" in `0x18003d660` |
| Zoom percent = factor × 100 / actual-size factor (factor 1.0 = fit to window) | `0x1801b4f30` CalculateZoomPercentage, `0x1801b4fa0` CalculateZoomFactor, 100.0 at `0x18068bbd8` |
| Can zoom out while rounded percent ≠ 1 → floor 1 % | `0x1801b46d9` (1.0 at `0x18068bb58`, epsilon 2^-52 at `0x18068bac8`) |
| Can zoom in while percent < max(fit %, 800 %) | `0x1801b46d9` (800.0 at `0x18068bc18`) |
| Ctrl + mouse wheel always zooms; plain wheel = setting "Zoom in or out" / "View next or previous items" | resources.pri strings "Mouse Wheel", "Choose mouse wheel behaviour…" |
| Default wheel action = zoom | estimated |
| Pictures smaller than the window open at "View at actual size" or "Zoom to fit in window" (setting) | resources.pri "Zoom preference"; default actual size estimated |
| Wheel zoom step per notch ×1.15 | estimated |

Keys (resources.pri tooltips): Ctrl+Plus / Ctrl+Minus zoom, Ctrl+0 fit, Ctrl+1 actual size, F11 full screen,
F filmstrip, Alt+Enter file info, Ctrl+R rotate, Del delete, Ctrl+P print, L favourite,
Left/Right previous/next, Esc leaves full screen / slideshow.
Ctrl+R rotation is lossless for JPEG (only the EXIF orientation changes); orientation after a clockwise turn: 1→6→3→8→1, 2→7→4→5→2.

The editor (crop, adjustments, filters, mark-up) was left out on the person's request: IMGV is the viewer only.

## Slideshow (Slideshow/Assets/slideshowNative.js)

| value | source |
|---|---|
| 4000 ms per picture | `imageItemDurationMs:4e3` (director parameters) |
| Moves: zoomIn 0.33, zoomOut 0.33, panLeft 0.17, panRight 0.17 | `animationSelectorOptions` |
| Transitions can be turned off | `transitionToggleOn` / "Transitions" toggle |
| Crossfade 600 ms, Ken Burns scale 1.0 → 1.12 | estimated |
| Music | left out (Microsoft's tracks) |

## Resize dialog (resources.pri)

Pixels or Percentage, "Aspect ratio is maintained", File type, Quality slider ("Quality: {0}%"), "Scaling up may result in quality loss",
"Maximum resolution is {0} x {1} pixels" → IMGV caps at 16384 × 16384 (estimated). Default JPEG quality 90 (estimated).


## Delete

"Delete this file?" / "Are you sure you want to delete this file?" / "Don't show this warning again"; file goes to the Recycle Bin;
setting "Ask for permission to delete photos" (default on).

## Settings page

App theme (Light, Dark, Windows default), Ask for permission to delete photos, Mouse wheel, Zoom preference, About.
IMGV adds: default image viewer registration and portable-mode information.
