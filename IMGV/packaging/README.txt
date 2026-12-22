IMGV - Image viewer

Open a picture:            imgv <picture or folder>   (or drop it on the window)
Make it the default viewer: imgv --register            (Settings > Default image viewer does the same)
Undo that:                  imgv --unregister
MCP server (stdio):         imgv mcp
Portable:                   a file named "portable" beside imgv keeps settings in imgv-data\ there
                            (or start it with --portable)

Keys: Left/Right next/previous, Ctrl+wheel or Ctrl+Plus/Minus zoom, Ctrl+0 fit, Ctrl+1 actual size,
F11 full screen, F filmstrip, F5 slideshow, Alt+Enter file info, Ctrl+R rotate,
Del delete, Ctrl+C copy, Ctrl+Shift+C copy path, Ctrl+S save as, F2 rename, Ctrl+P print, L favourite.

Java: put imgv-java.jar on the class path (Java 8+), then
    Imgv imgv = Imgv.locate();          // -Dimgv.exe=..., IMGV_HOME, beside the jar, or PATH
    imgv.open(new File("photo.jpg"));
    try (Imgv.Session s = imgv.mcp()) { s.call("image_info", Imgv.args("path", "C:/photo.jpg")); }

MCP tools: open_viewer, image_info, list_images, histogram, rotate, resize, convert, thumbnail,
rename, delete, set_wallpaper, register_default_viewer.
Example client entry (Claude Desktop / Claude Code):
    { "mcpServers": { "imgv": { "command": "C:\\Apps\\IMGV\\imgv.exe", "args": ["mcp"] } } }
