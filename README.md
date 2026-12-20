# Packsmith

A standalone resource pack studio for Minecraft Java Edition on Windows x64. Run **Packsmith.exe** in a writable folder. It uses the Microsoft Edge WebView2 runtime, which is already available on this PC. There is no server to start or PhotoCraft plug-in to install.

[Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md)

## Update Packsmith

Choose **Check for updates** in the bottom-right corner to compare your installed version with published releases from [EtherealProject3D/Packsmith](https://github.com/EtherealProject3D/Packsmith/releases). Full releases are the default. Turn on **Receive development updates** in the results window to include GitHub prereleases. Packsmith checks again immediately and remembers your choice on this PC. You can turn it off in the same window. Packsmith never offers an older version. Private releases require repository access and an existing sign-in through Git for Windows installed in its default location.

Close any other Packsmith windows before installing. Review the release notes, then choose **Update and restart** or **Later**. Packsmith verifies the size and SHA-256 of the Windows download against GitHub's release metadata. It keeps the previous executable as a `.bak` file beside the app and restores it if Windows cannot start the replacement. Keep Packsmith in a writable folder. The restart reopens the most recent project. You can reopen other tabs from **Open pack → Recent Projects**.

## Make your first pack

1. Select **New pack**. Choose **Blank Pack** for an empty pack and pick a base resolution. Missing textures start as empty tiles. The preview defaults to the original artwork. Choose **Vanilla Pack** to start with every vanilla texture and its companion metadata. Leave **Base resolution** at 16× for original sizes or choose 32×, 64×, 128×, 256× or 512× to upscale the whole set. Name your folder and choose a Java version and game profile. Use **Browse JAR** to locate a client JAR from another launcher. Check the destination shown before clicking **Create pack**. **Change** selects a different parent folder. Existing folders are never overwritten during creation.
2. Select a category. **UI & HUD** includes hearts, widgets and inventory artwork. **Weapons & Tools** groups weapons and tools, including bow variants, spears and fishing rods. Axes appear only under **Tools**. **Items** separates inventory icons from placed block surfaces. Find fonts under **UI & HUD**, entity artwork under **Mobs** or **Objects**, and maps under **World & Maps**. **All** also includes unfamiliar paths.
3. Click a thumbnail. Use **2D** to zoom, **3D** to rotate, or **Tiling** to try 2×2 through 8×8 patterns. Use the expand icon for a larger preview.
4. If the PNG is missing, choose **Prepare & Open in Editor** to create the file and launch your editor, or **Prepare PNG** to create the file only. New folder projects put textures in `<pack name>/assets/<namespace>/textures/`. **Show PNG in Folder** selects the exact working file in Explorer.
5. Use **Open in Editor** to reopen a working copy. Click the app name beside **Default editor** in the preview, or choose **Default editor** in the project menu, to pick another editor's .exe, PhotoCraft or the Windows default. Packsmith remembers your choice across projects without changing Windows settings. Keep layered files separately. Export a PNG over the working copy, or use **Replace with PNG…** to pick a file saved elsewhere. Packsmith checks for edits while the project is open. **Original** displays the source for comparison.
6. Choose **Hide placeholders** to review your textures. **Mark done** tracks progress. **Remove** immediately moves the PNG and its metadata out of the active pack. Click **Undo** in the notification to restore the artwork and its completion status, even if the tile is hidden. You can also right-click the saved tile later and choose **Reinclude saved PNG**. For ZIPs, choose **Save ZIP** to write back to the archive.
7. **Pack folder** opens the playable resource pack. Enable it in Minecraft under Options → Resource Packs and reload resources after making changes. **Export ZIP** is optional. For folder projects it includes all files in the folder, so keep layered artwork and unrelated files elsewhere. Only distribute assets you have permission to share.

## Partial packs and placeholders

The active pack tab determines the contents of every category. Use the selector beside the texture count to choose **Hide placeholders** for included PNGs only, **Blank placeholders** for named empty tiles or **Vanilla placeholders** for reference artwork. A reference badge identifies each missing PNG. **Saved** means Packsmith has a copy outside the pack. Switching views leaves your files untouched.

Click **+** on an empty tile to choose **Load vanilla texture** or **Choose PNG…**. The preview panel has the **Blank canvas** option. Opening or dismissing the menu leaves the pack unchanged.

Right-click an included texture and choose **Replace with PNG…** or drag one PNG from Windows Explorer onto the tile. Packsmith uses the tile’s exact namespace, folder and filename. It asks for confirmation when replacing an existing PNG in the active pack. A recovery copy or companion metadata alone will not trigger this prompt. If the size differs, keep the original resolution or resize to match the pack. The file you picked stays where it was. Canceling a prompt leaves the pack unchanged.

Select a missing texture to prepare it in the preview panel. **Preparation** defaults to vanilla artwork or the corresponding mod artwork. **Resolution** starts at the pack’s base resolution. Choose **Pixel perfect** to preserve sharp edges or **Smooth** to interpolate between pixels. **Blank canvas** creates a transparent image at the selected size. Use **Prepare & Open in Editor** to create the PNG and open it in your preferred editor. **Prepare PNG** creates it without launching the editor. Existing PNGs open directly.

**Replace with original** copies the matching original artwork and companion metadata from the client or mod into the pack at the pack’s resolution. Confirm the replacement in the menu. **Remove** takes the file out of your pack instead.

Right-click a **Saved** tile and select **Reinclude saved PNG** to bring back your previous work. If you load a vanilla or mod texture instead, Packsmith keeps the saved artwork and metadata. Select **Restore saved PNG** to return to that copy. Restoring replaces the current working texture and asks for confirmation.

To make a glass-only pack from a larger pack, use **New pack → From Existing Pack** if you want to preserve the original folder.

1. Choose **Blocks → Glass**. Select the textures you want to keep, or click a tile and press **Ctrl + A** to select the filtered results.
2. Use **Mark done** for one PNG or **Mark … done** for a group. This marks only textures already in the pack. Prepare missing PNGs first if you want to include them.
3. Choose **Completed first** or **Unfinished first** in the sort menu. The status menu can show just **Completed**, **Unfinished in pack**, **Missing** or **Removed by cleanup**.
4. Open the three-dot menu beside the grid size button, select **Keep completed only…** and review the counts. Cleanup covers the whole project, including hidden textures and unfinished edits. Confirming moves unfinished PNGs and companion metadata out of a live folder immediately. Models, credits and other files stay in place. For a ZIP working copy, use **Save ZIP** to update the original archive.
5. Use **Restore removed** in the same menu to bring back all remaining cleanup copies or right-click a saved tile and choose **Reinclude saved PNG**. Keep the private project folder under **Packs** for recovery.

For a new pack with just a few custom textures, you can also start with **Blank Pack** and prepare only the files you want.

## Working with multiple projects

Use the arrow on the active project tab for settings, renaming and editor preferences. Click **+** beside the project tabs to open a folder, ZIP or recent pack. Use **New pack** to create or copy a pack. Opening a project that's already open switches to its tab. Each tab keeps its category, search, filters, selection, scroll position and preview settings while open.

Click **×** on a tab to close it. Its files stay on disk. When you restart Packsmith, only the most recent project reopens automatically. Packsmith remembers each pack’s last category and each category’s scroll position and placeholder mode across restarts.

Use **New window** or press **Ctrl+N** to work side by side. Drag a tab by its name outside the window and release it, or choose **Move tab to new window** on its menu. Your selection, filters, preview and scroll position travel with the tab. Each open project belongs to one window at a time, including inactive tabs.

### Shortcuts

| Input | Action |
| --- | --- |
| Ctrl + Tab | Switch to the next project |
| Ctrl + Shift + Tab | Switch to the previous project |
| Ctrl + W | Close the current project tab |
| / | Focus search |
| Ctrl + click | Select multiple files |
| Shift + click | Select a range |
| Ctrl + A | Select all filtered results |
| Arrow keys | Move the selection |
| Mouse wheel over the preview | Zoom |
| Drag the preview | Pan or rotate |
| Escape | Leave expanded view or clear search |

## Open a pack directly

Click **Open pack → Open folder** and choose the folder containing `pack.mcmeta`, or choose **Open ZIP**. No import wizard or named copy is needed. Folder edits go directly into the selected folder. ZIPs use a private working folder until you choose **Save ZIP**. Packsmith remembers the project and reuses its existing tab or saved settings. For a new project, **Auto** looks for an installed client matching the pack format and falls back to the newest installed client. You can choose a reference version or browse for a JAR before opening.

## Convert an older Java pack

Choose **New pack → Convert Older Pack** for a folder or ZIP. For the open project, open the active tab’s dropdown and choose **Convert current pack…**. Conversion uses the current working files, including any ZIP edits you have already saved in the working folder. Choose the target Java client, game profile and a new folder name. The newest installed client is selected by default.

**Convert a copy** preserves the source. It updates the format in `pack.mcmeta`, checks known texture renames against the target client, moves companion metadata and updates direct texture references in model files. When both client versions are installed, matching original client images can identify additional renames while retaining your custom artwork.

Read the **Conversion report** after conversion or reopen it from the project menu. Unmatched files and conflicting paths stay in the copy. Split texture sheets, custom item overrides, shaders, overlays, mod-specific resources and changed model layouts may need manual edits. Test the copy in the target game before distributing it.

## Drag textures between windows

Open both projects from the same Packsmith installation. Drag one texture or use Ctrl+click or Shift+click to select several. Blank placeholders contribute no pixels. Copy up to 256 MB of PNGs and companion metadata per drag.

| Drop onto | Result |
| --- | --- |
| Empty space in the grid | Copy to the same paths in the active project |
| A project tab | Copy to the same paths in that project without switching tabs |
| One texture tile | Copy a single PNG to that tile’s path and filename |

Review existing files before replacing them. When sizes differ, keep the original resolution or resize to match the destination. The source stays intact. For archives, choose **Save ZIP** to publish working changes to the ZIP.

## Copy a texture between tabs

Open your destination packs in tabs. On the source tab, right-click a texture or select it and click **Use in…** beside its name. Check one or more projects. Review the destination paths and explicitly enable replacement if needed. The copy preserves the PNG size and companion metadata, even when the two packs use different base resolutions. The source stays in place. Destination textures start unfinished. Use **Undo** in the destination to recover a replaced PNG and its previous metadata. For a ZIP destination, choose **Save ZIP** when ready.

## Protect originals and reopen moved packs

When you first open an unfamiliar pack, check its name and path. **Edit Original** changes a folder immediately. For a ZIP, **Save ZIP** writes your working copy back to the archive after confirmation. **Export ZIP** saves elsewhere. **Create a Copy** opens **New pack → From Existing Pack** with the source selected. Give the copy its own name and check the destination. It keeps the source files, including credits and models, and starts its own progress history.

Open the active tab’s dropdown and choose **Rename Pack…** to rename the folder or ZIP on disk. If you move or rename it in Explorer, use **Open pack** to select its new location. Packsmith uses Windows file identity to reconnect it with its history. Across drives, recognition depends on a unique match to the saved pack information. If Packsmith asks about an unfamiliar pack, check the location before continuing.

Keep the **Packs** folder beside the executable. It contains private tracking data, ZIP working copies and backups. Back up that folder and the playable packs in **resourcepacks**. Keep your original Java client and mod JARs available for previews. Older projects with private Source and Work folders can be exported to ZIP, then copied with **New pack → From Existing Pack**.

## Edit a mod development project

Click **Open Mod** and select the Java project or a resources folder containing `assets/<mod id>/textures`. For projects with several resource roots, choose the one you want. An amber **Mod Source** tab shows the mod’s own PNGs. Mint **Resource Pack** tabs hold overrides.

**Open in Editor** on a mod source asks where to work every time. Check the destination path before choosing.

- **Original Mod Asset** edits the source PNG used by the next build. Rebuild the mod with your normal tools to include your changes. Packsmith keeps private backups beside the app. **Undo** recovers the preceding edit and **Restore Original** restores the first saved source.
- **Resource Pack PNG** opens the selected pack’s override or copies in the source artwork and metadata first. Open the pack in the same window to see it in the list. Cancel to leave both locations unchanged.

Right-click to replace the original or choose a resource pack for a new PNG. Dropping a PNG on a mod source also asks for the destination. Direct edits are limited to existing mod-specific source PNGs. Packsmith leaves compiled mod JARs and shared `minecraft` files alone.

## Mod textures in resource packs

Select a profile or **Browse mods** during pack creation. **Mods** shows original artwork by default. Your pack’s copy takes its place when available. Look for the source at the top left and **In Pack** or **Completed** at the bottom left. Choose **All textures**, **In pack only** or **Not in pack** beside the texture count.

Right-click stock artwork to add it to your pack, create a blank canvas, choose a replacement PNG or copy it to another open pack. Only included textures have a **Remove** action. Removal reveals the original artwork again unless your filter hides it.

In **Mods**, select a namespace and filter by **Shared**, **Mod-specific** or **Unknown**. Shared textures use the same file and completion status everywhere. For example, changing a shared oak log can change both vanilla blocks and a cabinet. Changing a cabinet’s mod-specific handle only affects uses of that handle. **Mixed** identifies models with both types.

Expand a mod name in the preview to see the models Packsmith could identify. A reference with no available source is shown as **Unknown**. Packsmith writes overrides to the active resource pack and leaves the mod JARs alone.

## Design a Java interface

In **UI & HUD**, select a supported texture and click **Template** in the preview panel. Click a region in the diagram or layer list to see its native coordinates. The PSD includes all the regions. New blank and vanilla documents scale to the pack resolution. **Current pack artwork** preserves the existing texture’s dimensions.

| Interface | Supported artwork |
| --- | --- |
| Player inventory and crafting table | Equipment and crafting regions, the 27-slot inventory layer and a separate nine-slot hotbar |
| Furnace, blast furnace and smoker | Input, fuel, output, frame and background, plus separate animated flame and arrow sprites |
| Storage | Large chest, shulker box, dispenser and hopper |
| Menus and HUD | Normal, highlighted and disabled buttons, plus the standalone hotbar |

1. Choose a starting point and click **Open in PhotoCraft**. Layered editing uses `photocraft.exe` and `photocraft-cli.exe` in the standard PhotoCraft installation. Normal PNG editing still uses your preferred editor.
2. Keep **Packsmith Guides** and **Packsmith Reference** as separate layers with their original names. Toggle their visibility as needed. Packsmith hides both when rendering the PNG.
3. With **Update the pack PNG when I save this PSD** enabled, save the PSD to its original location while the project is open. Confirm replacement before syncing an existing texture. If the PNG changes independently, sync stops so you can review the change. Otherwise, use **Template → Apply saved PSD** when ready.
4. Return to **Template** to reopen the PSD, restart sync or stop it. Creating a fresh PSD backs up the previous one. The PSD and backups live in the private project directory, outside the resource pack. For ZIP projects, use **Save ZIP** to commit working changes.

For animated furnace artwork, choose **Flame** or **Arrow** in the template dialog to edit its separate sprite. Use **In-Game** to see the sprites over the furnace background.

## Preview an interface or use a second monitor

Select **In-Game** to preview an interface using your pack’s textures and vanilla fallbacks. The staged scene uses sample items and English labels, with a dimmed panorama from the Java client or pack. Toggle **World / Dark**, **Populated / Empty** or text, pause furnace indicators, and choose **Fit** or an explicit GUI scale. Drag to pan when zoomed in. Use the monitor icon for fullscreen and Escape to return.

Click **Pop out preview** and move the window where you want it. Editing stays in the main window. **Follow selection** tracks the active texture. Click it to pin the view. For example, pin the player inventory and edit an apple texture in the same pack. Save the PNG to refresh the apple in its slot. Click **Pinned** to follow again. **Dock** or closing the preview returns it to the main window.

## Resolution and preview details

The base resolution refers to a standard 16-pixel block. At 128×, a 16 × 16 block becomes 128 × 128 and a 64 × 32 sheet becomes 512 × 256. Packsmith uses nearest-neighbor scaling to keep pixel edges sharp. When creating a vanilla pack it also scales explicit animation frame dimensions and keeps the HUD layout sizes unchanged. You can track progress and cancel during creation.

At 512× some sheets can reach 32,768 pixels across. Check the pack in Minecraft before investing time in edits. If textures exceed game or graphics hardware limits, try a lower base resolution.

Imported PNGs default to original size. A known 16-pixel block imported at 128× can be resized to 64× by choosing 64×. The output size is shown before preparing a single texture. Manual resizing has a 32-megapixel output limit. Automatic vanilla creation can process larger sheets.

3D previews read supported Java block model elements and common humanoid layouts. Complex rotations, tinting, overlays, custom renderers and some entity shapes may differ in game. A cube or flat sample is shown when needed. The HUD layout is a sample of common health, food, armor and hotbar sprites. Animated square-frame strips use approximate preview timing. Existing metadata files are carried through. Check any explicit animation sizes and GUI slice settings after resizing.

Packsmith scans top-level mod JARs for texture files. Shared namespace paths appear once. Generated runtime assets and nested mod archives are outside this scanner. Project progress and thumbnails are local. No Minecraft artwork is included with Packsmith.

## Building

Use Rust with the Windows MSVC toolchain and Windows SDK. Run `cargo build --release --locked`. The executable is written to `target/release/packsmith.exe`. The HTML, CSS and JavaScript in the ui folder are embedded at compile time.

Run `cargo test --release` for the fixture suite. Run `cargo test --release -- --include-ignored --nocapture` to also decode textures from the installed Java versions and matching Modrinth profiles. The additional tests require installed Java clients and a Windows desktop with WebView2. Run the isolated interface test with `cargo test --release webview_smoke -- --ignored`.
