# Packsmith

A standalone resource pack studio for Minecraft Java Edition on Windows x64. Run **Packsmith.exe** in a writable folder. It uses the Microsoft Edge WebView2 runtime, which is already available on this PC. There is no server to start or PhotoCraft plug-in to install.

## Update Packsmith

Choose **Check for updates** in the bottom-right corner to compare your installed version with published releases from [EtherealProject3D/Packsmith](https://github.com/EtherealProject3D/Packsmith/releases). Alpha builds include prereleases. Packsmith checks only when you ask. Private releases require repository access and an existing sign-in through Git for Windows installed in its default location.

Review the release notes, then choose **Update and restart** or **Later**. Packsmith verifies the size and SHA-256 of the Windows download against GitHub's release metadata. It keeps the previous executable as a `.bak` file beside the app and restores it if Windows cannot start the replacement. Keep Packsmith in a writable folder. The restart reopens the most recent project. You can reopen other tabs from Projects.

## Make your first pack

1. Select **New pack**. Choose **Blank canvas** for an empty pack and pick a base resolution. The library shows references and each new PNG starts transparent unless you change Preparation. Choose **Vanilla textures** to start with every vanilla texture and its companion metadata. Leave **Base resolution** at 16× for original sizes or choose 32×, 64×, 128×, 256× or 512× to upscale the whole set. Name your folder and choose a Java version and game profile. Use **Browse JAR** to locate a client JAR from another launcher. Check the destination shown before clicking **Create pack**. **Change** selects a different parent folder. Existing folders are never overwritten during creation.
2. Select a category. **UI & HUD** includes hearts, widgets and inventory artwork. **Mods** lists mod namespaces. **More** includes fonts, maps, non-mob entities and miscellaneous textures.
3. Click a thumbnail. Use **2D** to zoom, **3D** to rotate, or **Tiling** to try 2×2 through 8×8 patterns. Use the expand icon for a larger preview.
4. If the PNG is missing, choose **Prepare & open** to create the file and launch your editor, or **Prepare PNG** to create the file only. New folder projects put textures in `<pack name>/assets/<namespace>/textures/`. **Show PNG in folder** selects the exact working file in Explorer.
5. Use **Open PNG in editor** to reopen a working copy. Click the app name beside **Default editor** in the preview, or choose **Default editor** in the project menu, to pick another editor's .exe, PhotoCraft or the Windows default. Packsmith remembers your choice across projects without changing Windows settings. Keep layered files separately. Export a PNG over the working copy, or use **Replace PNG** to pick a file saved elsewhere. Packsmith checks for edits while the project is open. **Original** displays the source for comparison.
6. Use **My pack** to review your textures. **Mark done** tracks progress. In a live folder, **Exclude** moves the PNG and its metadata into private project storage after confirmation. Find it in the library and select **Reinclude saved PNG** to put it back. **Restore** returns to the source image. **Undo** retrieves one previous copy when available.
7. **Pack folder** opens the playable resource pack. Enable it in Minecraft under Options → Resource Packs and reload resources after making changes. **Export ZIP** is optional. For folder projects it includes all files in the folder, so keep layered artwork and unrelated files elsewhere. Only distribute assets you have permission to share.

## Partial packs and placeholders

Importing a partial pack leaves missing files out of your pack. The category tabs still show the references available from your Java client and selected mods. Choose **My pack → Show placeholders** to see empty checkerboard tiles in the grid. **Missing** means the pack has no PNG there. **Saved** means Packsmith has a copy outside the pack. Select a tile to preview the reference or saved artwork. Placeholders never create transparent files in the game folder or ZIP.

Click the **+** in a checkerboard tile to **Load vanilla**. To preview first, click the texture name and use **Load vanilla** in the preview panel when ready. Packsmith adds the PNG and any companion metadata from the project's Java client at the project's base resolution. It leaves the texture unfinished. Use **Open PNG in editor** to edit it or **Mark done** to keep it during cleanup. The action is available only for missing textures that exist in the selected Java client.

For a mod-only texture, **Load mod texture** uses the matching reference from the project's mods folder. A custom entry with no matching reference has no quick-load button.

On a **Saved** tile, **Reinclude saved PNG** brings back your previous work. If you load a vanilla or mod texture instead, Packsmith keeps the saved artwork and metadata. Select **Restore saved PNG** to return to that copy. Restoring replaces the current working texture and asks for confirmation.

To make a glass-only pack from a larger pack, use **Create from import** if you want to preserve the original folder.

1. Choose **Blocks → Glass**. Select the textures you want to keep, or click a tile and press **Ctrl + A** to select the filtered results.
2. Use **Mark done** for one PNG or **Mark … done** for a group. This marks only textures already in the pack. Prepare missing PNGs first if you want to include them.
3. In **My pack**, choose **Completed first** or **Unfinished first** in the sort menu. The status menu can show just **Completed**, **Unfinished in pack**, **Missing** or **Removed by cleanup**.
4. Select **Keep completed only…** and review the counts. Cleanup covers the whole project, including hidden textures and unfinished edits. Confirming moves unfinished PNGs and companion metadata out of a live folder immediately. Models, credits and other files stay in place. For a ZIP working copy, use **Save ZIP** to update the original archive.
5. Use **Restore removed** to bring back all remaining cleanup copies or select a saved tile and choose **Reinclude saved PNG**. Keep the private project folder under **Packs** for recovery.

For a new pack with just a few custom textures, you can also start with **Blank canvas** and prepare only the files you want.

## Working with multiple projects

Click **+** beside the project tabs to create, import or open another pack. You can also choose a recent project. Opening a project that's already open switches to its tab. Each tab keeps its category, search, filters, selection, scroll position and preview settings while open.

Click **×** on a tab to close it. Its files stay on disk. When you restart Packsmith, only the most recent project reopens automatically.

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

Choose **Import → Convert** for a folder or ZIP. For the open project, click its name and choose **Convert current pack…**. Conversion uses the current working files, including any ZIP edits you have already saved in the working folder. Choose the target Java client, game profile and a new folder name. The newest installed client is selected by default.

**Convert a copy** preserves the source. It updates the format in `pack.mcmeta`, checks known texture renames against the target client, moves companion metadata and updates direct texture references in model files. When both client versions are installed, matching original client images can identify additional renames while retaining your custom artwork.

Read the **Conversion report** after conversion or reopen it from the project menu. Unmatched files and conflicting paths stay in the copy. Split texture sheets, custom item overrides, shaders, overlays, mod-specific resources and changed model layouts may need manual edits. Test the copy in the target game before distributing it.

## Copy a texture between tabs

Open your destination packs in tabs. On the source tab, right-click a texture or select it and click **Use in…** beside its name. Check one or more projects. Review the destination paths and explicitly enable replacement if needed. The copy preserves the PNG size and companion metadata, even when the two packs use different base resolutions. The source stays in place. Destination textures start unfinished. Use **Undo** in the destination to recover a replaced PNG and its previous metadata. For a ZIP destination, choose **Save ZIP** when ready.

## Import and reopen

Choose **Import** and select a Java ZIP or a folder containing pack.mcmeta. Choose the Java version the pack was made for. Packsmith retains the existing metadata, models and credits. Choosing a different game version changes the reference library and does not convert an imported pack.

- **Create from import** copies the files into a separately named, editable folder in the chosen profile. You can override the description and icon. The source stays untouched.
- **Edit original** uses the selected folder directly. Changes to PNGs, metadata or the pack icon affect the original. If the folder is outside Minecraft's resourcepacks directory, editing in place keeps it there.
- For **Edit original** with a ZIP, Packsmith unpacks a working directory. **Save ZIP** asks for confirmation before writing back to the same archive. Packsmith keeps the first archive as Original.zip in the private project directory. Use **Export ZIP** to save elsewhere. Choosing **Create from import** is the fastest way to turn an existing ZIP into a playable folder.

Use the project name menu to reopen recent projects or select a Packsmith project.json. The version badge opens settings. Changing the display name does not rename the game folder. For new projects the game files live in the selected profile’s **resourcepacks** directory, with private tracking files and backups under **Packs** next to the executable. Back up both locations. Keep the original client and mod JARs installed for source previews.

Older projects still use their original Source and Work folders. To make one playable as a folder, export it once as a ZIP, then choose **Import → Create from import**.

## Resolution and preview details

The base resolution refers to a standard 16-pixel block. At 128×, a 16 × 16 block becomes 128 × 128 and a 64 × 32 sheet becomes 512 × 256. Packsmith uses nearest-neighbor scaling to keep pixel edges sharp. When creating a vanilla pack it also scales explicit animation frame dimensions and keeps the HUD layout sizes unchanged. You can track progress and cancel during creation.

At 512× some sheets can reach 32,768 pixels across. Check the pack in Minecraft before investing time in edits. If textures exceed game or graphics hardware limits, try a lower base resolution.

Imported PNGs default to original size. A known 16-pixel block imported at 128× can be resized to 64× by choosing 64×. The output size is shown before preparing a single texture. Manual resizing has a 32-megapixel output limit. Automatic vanilla creation can process larger sheets.

3D previews read supported Java block model elements and common humanoid layouts. Complex rotations, tinting, overlays, custom renderers and some entity shapes may differ in game. A cube or flat sample is shown when needed. The HUD layout is a sample of common health, food, armor and hotbar sprites. Animated square-frame strips use approximate preview timing. Existing metadata files are carried through. Check any explicit animation sizes and GUI slice settings after resizing.

Packsmith scans top-level mod JARs for texture files. Shared namespace paths appear once. Generated runtime assets and nested mod archives are outside this scanner. Project progress and thumbnails are local. No Minecraft artwork is included with Packsmith.

## Building

Use Rust with the Windows MSVC toolchain and Windows SDK. Run `cargo build --release --locked`. The executable is written to `target/release/packsmith.exe`. The HTML, CSS and JavaScript in the ui folder are embedded at compile time.

Run `cargo test --release` for the fixture suite. Run `cargo test --release -- --include-ignored --nocapture` to also decode textures from the installed Java versions and matching Modrinth profiles. The additional test requires a local Java client installation.
