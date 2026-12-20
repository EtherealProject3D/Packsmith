# Packsmith changelog

## [0.3.5](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.3.5)

### Added

- **Layered UI templates** in **UI & HUD**. Select a region to see its position. Start a PhotoCraft PSD with blank layers, vanilla artwork or the existing texture. All 27 inventory slots share one layer and the nine hotbar slots share another. Optional sync updates the PNG when the PSD is saved and excludes the guides and reference artwork.
- **In-Game** preview for 19 Java UI textures. Inspect sample items, labels, stack counts, durability and animated furnace indicators. Switch between a dark background and a dimmed world panorama, change GUI scale or view fullscreen.
- **Pop out preview** opens a resizable window for a second monitor or an ultrawide. Follow selection or pin an interface while editing its contents. The window remembers its position and size. **Dock** returns it to the main window.

### Compatibility

- Layered editing and sync use PhotoCraft and its command-line tool in the default Windows installation folder. The PSD stays in Packsmith’s private project storage. Other PNG editing workflows keep using your chosen editor.
- The preview uses sample content and English labels. It reads textures from the open resource pack with vanilla fallback. It does not run Minecraft or simulate arbitrary modded screens.

## [0.3.4](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.3.4)

### Added

- **Open Mod** opens a Java mod development folder. Edit existing mod PNGs at their source paths with automatic backups, **Undo** and **Restore Original**. Shared vanilla files and compiled mod JARs stay untouched.
- Mint **Resource Pack** and amber **Mod Source** tabs keep their labels and colors when inactive.
- From a mod source, choose **Original Mod Asset** or an open **Resource Pack PNG** before opening the editor or dropping a PNG. Right-click for separate replacement commands.
- **New window** (Ctrl+N) opens a second workspace. Drag a tab outside the window or choose **Move tab to new window** to take its browsing state with it. Packsmith protects open projects against simultaneous editing.
- Drag textures between windows. Empty space and project tabs preserve paths. A specific tile gives a single texture its new path. Review replacements and choose whether to resize. Companion metadata travels with the artwork.

### Changed

- **Weapons & Tools** now sits between **Items** and **Mobs**. Filter by **All**, **Weapons** or **Tools**. Axes appear only under **Tools**. Texture paths stay the same.

## [0.3.3](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.3.3)

### Added

- The Windows title bar shows the running version beside Packsmith.
- **Receive development updates** in **Check for updates** lets you opt into GitHub prereleases. It starts off and remembers your choice.

### Changed

- The **+** menu on a missing vanilla texture offers **Load vanilla texture** and **Choose PNG…**. Right-click a tile with a saved copy to **Reinclude saved PNG**.
- The preview panel defaults to the original texture at pack resolution, even in blank packs. Choose **Pixel perfect**, **Smooth** or a blank canvas. **Prepare & Open in Editor** launches your preferred editor. Existing PNGs open without resizing.

### Fixed

- Choosing or dropping a PNG into an empty or previously removed slot no longer asks for overwrite confirmation. Packsmith preserves saved copies and companion metadata. Resolution choices and confirmation for existing textures remain available.

## 0.3.2 (unreleased)

### Changed

- Clicking **+** on an empty texture now opens a menu. Load the original, create a transparent canvas or choose a PNG. Right-clicking a tile opens a compact menu in place.
- **Remove** takes effect immediately. **Undo** brings back the texture, its metadata and its previous completion status. **Replace with original** keeps the texture in the pack.
- The header now holds project tabs and pack actions together. Open the active tab’s arrow for settings and the three-dot menu beside the grid size button for cleanup.
- Mods displays stock artwork until your pack supplies a replacement. Filter by pack inclusion, mod or source. Only included textures offer **Remove**.

### Fixed

- Source labels, favorite stars and pack status now have separate positions on Mods tiles at all three thumbnail sizes.
- After removing a mod override, **Use in…** copies the visible original with its matching metadata. The removed artwork stays available for Undo.

## 0.3.1 (unreleased)

### Changed

- Every category follows the active resource pack tab. The separate My Pack view is gone.
- New Pack starts blank, copies vanilla, copies an existing pack or converts an older pack for a selected Java version. Blank packs require a base resolution.
- Open Pack opens folders, ZIPs and recent packs. A first-open warning lets you edit the original, create a separate copy or cancel.
- Reorganized the texture tabs and subcategories. Inventory icons, placed surfaces and UI graphics have separate groups. All includes unclassified paths.

### Added

- Choose hidden, blank or reference placeholders for each category. Packsmith remembers that choice, the last category and individual scroll positions for each pack across restarts.
- Rename Pack renames the folder or ZIP on disk. Reopening a moved or renamed pack reconnects its history when Packsmith recognizes it.
- The Mods tab filters shared, mod-specific and unknown textures. Model details identify mixed sources. Edits use the original texture path inside your active pack.
- Right-click a tile to choose a PNG or drop one from Explorer. Packsmith copies it under the correct name, asks before overwriting and offers to resize mismatched images.

### Fixed

- A different resource pack at a previously used location must pass the first-open check.
- Checking for updates handles a repository that has no full releases yet.

### Known limitations

- Reopen moved packs from their new location. Matching after a move across drives depends on a unique match with the saved information.
- Model references generated at runtime or by custom renderers may be unavailable.

## [0.3.0](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.3.0-alpha)

Added on-demand GitHub update checks, verified downloads and restart with a backup of the previous executable.

## [0.2.0](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.2.0-alpha)

Added direct pack opening, Java pack conversion and copying textures between open packs.

## [0.1.0](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.1.0-alpha)

Introduced the Windows resource pack studio with texture browsing, previews and external PNG editing.
