# Packsmith roadmap

## 0.3.5 — [Development release](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.3.5)

[Integrated build](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.5-integration) · [Changelog](CHANGELOG.md)

### 1. [Layered UI templates](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.5-ui-templates)

Add a **Template** option to the **UI & HUD** preview for supported interfaces, including the player inventory, menu elements and furnace. Show selectable regions at the correct positions and dimensions for the selected Minecraft Java version and pack resolution.

- Keep all **27 player inventory slots** together on one layer and all **9 hotbar slots** together on a separate layer. Use this arrangement wherever both appear.
- Give other components their own editable layers, including the background, frame, furnace input, fuel and output slots, flame and progress arrow.
- Let users start with a blank template, vanilla artwork or an existing pack texture. Provide alignment, slot and text guides. Exclude guides and reference artwork from the finished resource pack PNG.
- Open a private layered PSD in PhotoCraft. Optional save sync hides the helper layers and updates the pack PNG, pausing if that file changes independently.

Checked the inventory and hotbar layer structure in PhotoCraft and verified slot positions against six installed Java versions.

### 2. [In-Game Preview](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.5-in-game-preview)

Add **In-Game** alongside **2D**, **3D** and **Tiling** for supported UI textures. Show the interface as it would appear in Minecraft, with labels, sample items, stack counts and durability bars positioned for the selected Java version and GUI scale.

- Switch between a **dark background** and a **simulated Minecraft world** dimmed behind the interface.
- Switch between empty and populated slots, toggle interface text, adjust GUI scale and enter fullscreen.
- Play or pause animated indicators. For a furnace, show sample input, fuel and output items alongside the flame and progress arrow.
- Use the active pack’s artwork with vanilla fallback for missing textures. Refresh the preview when changes are saved in PhotoCraft.

Preview checks cover background switching, sample items, text, scale, play and pause, and refreshing a pinned interface after an item edit.

### 3. [Detachable Preview Window](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.5-detachable-preview)

Add **Pop Out** beside the fullscreen control. Move the preview and its viewing controls into a resizable window that can sit on a second monitor or alongside Packsmith on an ultrawide. Keep editing controls in the main window and give the texture browser the freed space.

- **Follow Selection** updates the preview as the user selects different textures in the main window.
- **Pin Preview** keeps the current texture or interface visible while the user browses and edits other textures. Continue refreshing the pinned view when artwork used in it changes.
- Support **2D**, **3D**, **Tiling** and **In-Game** where available. Refresh automatically when PhotoCraft saves changes.
- Remember the window’s size, position and monitor. Provide a **Dock** button to return the preview to the main window.

A two-window WebView2 test covers pinning a furnace, updating an item, following selection again, switching preview modes and docking.

## 0.3.4 — [Development release](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.3.4)

[Integrated build](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.4-integration) · [Changelog](CHANGELOG.md)

### 1. [Open a mod development folder and clearly identify where edits go](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.4-mod-source)

**Open Mod** opens a mod’s development folder in its own project tab alongside resource packs. Direct editing is limited to source textures in the selected development folder. Compiled mod JARs and shared vanilla assets stay untouched.

- **Mod source** — Edit the mod’s own texture PNGs in the preferred editor or replace them with the PNG picker or drag-and-drop. Save to the original source paths so the next mod rebuild includes the changes. Keep resolution and scaling choices, automatic backups, **Undo** and **Restore Original**.
- **Resource pack** — The **Mods** category in a resource pack tab continues to create overrides in that pack. Editing an override leaves the mod’s source files untouched.
- **Make the destination clear** — Show the destination name and file path before editing or replacing a texture.

### 2. [Color-code project tabs](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.4-tab-colors)

Use **mint green** for **Resource Pack** tabs and **amber** for **Mod Source** tabs. Keep the type label and color visible on inactive tabs. Highlight the active tab more prominently.

### 3. [Choose the editing destination from a mod source project](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.4-edit-destination)

- **Open in Editor** — Ask every time whether to edit the **Original Mod Asset** or a **Resource Pack PNG**. For a pack edit, let the user choose the destination from the open resource packs. Open its existing override or create a copy of the source texture in that pack if needed. Canceling leaves both destinations unchanged.
- **Right-click** — Offer **Replace Original Asset…** and a submenu of open resource packs for **Add to Resource Pack…** or **Replace Pack PNG…**.
- **Drag-and-drop** — Ask which destination to use before writing a dropped PNG. Allow cancellation.
- **Resource pack tabs** — Keep the current workflow. Editing a mod texture targets the active resource pack directly, without prompting to edit the mod source.

The destination list uses the resource packs open in the current window. To copy to a pack in another window, drag the texture onto that pack.

### 4. [Open multiple Packsmith windows](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.4-windows)

Allow multiple instances of Packsmith to run side by side. Each window has its own project tabs, active category, filters and scroll position. Dragging a project tab out of a window moves it into a separate window with its browsing state intact. Prevent simultaneous editing of the same pack in two windows.

### 5. [Drag and drop textures between Packsmith windows](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.4-texture-drop)

Copy textures between packs without changing the source. Support dragging a single texture or a selection of textures. Preserve companion metadata and use the drop target to determine the destination.

| Drop target | Result |
| --- | --- |
| Empty space in the texture browser | Copy each texture to its matching namespace, folder and filename in the destination window’s active pack. |
| Resource pack tab | Copy each texture to its matching path in that pack, even when the tab is inactive. |
| Specific texture tile | Use the destination tile’s path and filename for the dragged artwork. For example, dropping Oak Planks onto Birch Planks changes the birch texture. |

Ask before overwriting existing textures. When resolutions differ, offer to keep the original resolution or resize to match the destination pack. Honor the destination prompt from item 3 for drops into a mod source project.

### 6. [Add a Weapons & Tools tab](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.4-weapons-tools)

Place **Weapons & Tools** between **Items** and **Mobs** in the main category bar. Move these textures out of **Items** while preserving their Minecraft file paths.

- **All** — Show every weapon and tool.
- **Weapons** — Swords, bows, crossbows, arrows, tridents, maces and spears.
- **Tools** — Pickaxes, axes, shovels, hoes, shears, fishing rods, flint and steel, and brushes. Classify axes only as tools.

## 0.3.3 — [Development release](https://github.com/EtherealProject3D/Packsmith/releases/tag/v0.3.3)

[Integrated build](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.3-integration) · [Changelog](CHANGELOG.md)

The [development update setting](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.3-development-updates) lets users opt into prereleases from **Check for updates**. It defaults to off. The setting was also built against 0.3.2 for testing the upgrade.

### 1. [Simplify the placeholder + menu](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.3-placeholder-menu)

Remove **Start with blank canvas** from the placeholder **+** menu. Keep **Load vanilla texture** and **Choose PNG…** available there. Keep **Blank canvas** in the preview panel’s preparation options so users can still create a transparent PNG.

### 2. [Show the version beside Packsmith in the title bar](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.3-window-title)

Display the running app’s version immediately after its name in the Windows title bar. For this build, the title will read **Packsmith 0.3.3 · Resource Pack Studio**. Use the build version so the title stays current with future updates.

### 3. [Move Reinclude saved PNG to the right-click menu](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.3-reinclude)

Keep the preview panel focused on viewing textures and preparing them for editing. Remove **Reinclude saved PNG** from the panel and show it in the tile’s right-click menu only when a saved PNG is available to restore. Keep the **+** menu simple and leave the immediate **Undo** action available after removal.

### 4. [Ask before replacing a PNG only when it exists in the active pack](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.3-png-confirmation)

Apply the same rules to **Choose PNG…** and drag-and-drop. Add a PNG to a blank or previously removed tile without an overwrite prompt. Preserve any saved recovery copy and companion metadata. Ask for confirmation before overwriting an existing PNG in the active pack. When resolutions differ, still offer to keep the original size or resize to match the pack.

### 5. [Prepare textures in the preview panel and open them in the preferred editor](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.3-preview)

Remove the separate **Load vanilla** button from the preview panel. Keep it in the placeholder **+** menu.

- For a missing vanilla texture, default **Preparation** to **Vanilla texture** and **Resolution** to the active pack’s base resolution, including in blank packs. Keep **Blank canvas** available.
- When scaling the vanilla artwork to the selected resolution, offer **Pixel perfect** (nearest neighbor) and **Smooth** (Lanczos) in a separate **Scaling method** dropdown.
- **Prepare & Open in Editor** creates the PNG in the active pack using those settings and opens it in the preferred editor. Keep the **Default editor** selector available.
- For an existing PNG, offer **Open in Editor** and **Show PNG in Folder**. Open the working file directly without rescaling it.

## 0.3.2 — Completed and tested, unreleased

[Integrated build](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.2-integration) · [Changelog](CHANGELOG.md)

All three changes passed local checks. The WebView2 tests cover the menus, immediate removal with Undo, stock artwork, pack filters, badge placement at three thumbnail sizes and layout at four window widths. On a wide window the grid started about 183 CSS pixels below the top of the app content. On narrow windows the mod selectors may wrap onto another line.

### 1. [Texture menus and immediate removal with Undo](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.2-texture-menus)

Open a compact menu beside the cursor without blurring or dimming the background or opening a separate window. Clicking outside dismisses the menu without changing the pack.

- **Empty placeholder** — Clicking **+** or right-clicking the tile offers **Load vanilla texture**, **Start with blank canvas** and **Choose PNG…**. Loading the original or creating a transparent canvas uses the pack resolution. Choosing a PNG keeps the existing resolution options.
- **Included texture** — Right-clicking offers **Open in editor**, **Show in folder**, **Replace with PNG…**, **Replace with original**, **Use in…** and **Remove**.
- **Replace with original** uses the same wording for vanilla and mod textures. When the original artwork is available, copy it into the active pack and keep the texture included.
- **Remove** replaces **Exclude**. Remove the texture immediately without a confirmation prompt. Return the tile to the category’s selected placeholder style, or hide it if placeholders are off. Offer **Undo** even when the tile disappears so the user can restore the removed texture and its companion metadata.

### 2. [Compact four-row layout above the texture grid](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.2-compact-layout)

1. **Application and project tabs** — Put the Packsmith logo, open project tabs, **+**, **New Pack**, **Open Pack**, **Export ZIP** and **Pack Folder** on one row. Show the project name once and put project settings in the active tab’s dropdown.
2. **Categories** — Keep the horizontal category tabs together, with **Mods** immediately after **Paintings**.
3. **Texture controls** — Combine the category name and count, placeholder selector, search, status filter, sort order and grid size on one row. Put **Keep completed only** and **Restore removed** in the three-dot menu.
4. **Subcategories** — Keep the horizontal subcategory buttons directly above the texture grid.

Reduce vertical padding while preserving the dark styling, font sizes and thumbnail sizes. At the window size and display scaling shown in the reference screenshot, aim to start the grid about 230–260 pixels from the top of the window, up from roughly 475 pixels.

### 3. [Show original artwork and pack status in the Mods tab](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.2-mods-browser)

- **Artwork** — Show stock mod textures and the shared vanilla textures their models reference, even in a blank pack. Show the active pack’s version wherever one exists. Use an empty placeholder only when neither image is available. Browsing adds no files to the pack and leaves mod JARs untouched.
- **Tags** — Place the source label (**Shared**, **Mod-specific** or **Unknown**) at the top left, the favorite star at the top right and **In Pack** or **Completed** at the bottom left. Keep these separate at every thumbnail size. Omit the **Missing** tag on stock artwork.
- **Filters** — Keep the mod and source selectors. In Mods, replace the placeholder selector with **All textures**, **In pack only** and **Not in pack**.
- **Stock artwork** — Right-click to choose **Add to pack**, **Start with blank canvas**, **Replace with PNG…** or **Use in…**. Omit **Remove** when the active pack has no copy. Reserve **+** for empty placeholders.
- **Included artwork** — Use the included texture menu from item 1. **Remove** immediately removes the pack’s copy and reveals the stock artwork again, or hides the tile under **In pack only**. Offer **Undo** in either case.

## 0.3.1 — Completed and tested, unreleased

[Integrated build](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-integration) · [Changelog](CHANGELOG.md)

The nine features below are complete. Local checks cover folder and ZIP safety, mixed mod references, upscaling through 512×, and an isolated WebView2 session that reopens the pack and checks browsing state. The WebView2 test uses simulated file drops. A physical Explorer drag and in-game rendering remain manual checks.

### 1. [Browse the active pack in every category](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-active-pack)

Remove the **My Pack** button. The active project tab determines which pack appears in **Blocks**, **Items**, and every other category. Switching project tabs switches the texture library.

- A new blank pack starts with empty placeholders in every category.
- A vanilla-based pack shows the textures copied into that project.
- An existing pack shows its own textures. The selected display mode controls how missing textures appear.
- Keep **Load vanilla** available on each applicable placeholder.

### 2. [Remember placeholder display by category and project](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-placeholders)

Save the placeholder display mode from item 8 separately for each category in each project. Restore it when switching categories, switching projects, reopening a project, or restarting Packsmith.

### 3. [Remember browsing position by category and project](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-browse-state)

Save the last active category for each project and a separate scroll position for every category within that project.

- When switching categories, restore the scroll position last used in the selected category.
- When switching project tabs or reopening a project, return to its last active category and scroll position.
- Keep the active category and all saved scroll positions across Packsmith restarts.

### 4. [Simplify pack management and recognize moved or renamed packs](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-pack-management)

Treat the resource pack folder or ZIP as the project. Replace the separate **Import** button and project file picker with **New Pack** and **Open Pack**. Preserve existing project data and keep Packsmith's tracking information outside the resource pack.

**Open Pack** is for editing existing packs. Offer **Open Folder**, **Open ZIP**, and **Recent Packs**.

- The first time someone opens an unfamiliar pack, show its name and location. Explain that folder edits change the original immediately and that **Save ZIP** writes back to the original archive.
- Offer **Cancel**, **Edit Original**, and **Create a Copy**. Creating a copy opens **New Pack** with the source already selected. Skip the warning for packs created in Packsmith or previously approved for editing.
- Recognize a folder or ZIP when reopened after a move or rename outside Packsmith, even after a restart. Retain all progress and settings, including completion status, favorites, category preferences, scroll positions, editing history, backups, and the first-time editing decision. Update the recent pack location.
- Treat a newly created copy as an independent pack. Its edits and progress must stay separate from the original.

**New Pack** offers four separate starting points.

1. **Blank Pack** — Choose a base resolution and start with empty placeholders.
2. **Vanilla Pack** — Choose a Minecraft Java version and base resolution, keeping the option to upscale vanilla textures.
3. **From Existing Pack** — Select a folder or ZIP and give the independent copy its own name.
4. **Convert Older Pack** — Select a source folder or ZIP and choose the target Minecraft Java version. Create a converted copy and preserve the original.

### 5. [Rename a pack in Packsmith](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-rename-pack)

**Rename Pack** renames the actual resource pack folder or ZIP file on disk. Update the open tab and **Recent Packs** to use the new name and location. Preserve all progress, settings, and editing history when the pack is renamed and reopened.

### 6. [Reorganize the category tabs and subtabs](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-categories)

Use the agreed texture audit for the horizontal tabs below. Keep **All** across the active pack and within each category. Group textures by what they represent, keeping inventory icons, placed surfaces, and interface graphics distinct. For example, a sign can have separate textures under Items → Signs, Blocks → Signs, and UI & HUD → Sign Editor.

- **Blocks** — Beds, Colored Blocks, Crops & Farming, Doors & Trapdoors, Eggs & Spawns, Flowers & Plants, Glass, Leaves & Saplings, Lighting, Nether & End, Ores & Metals, Redstone & Rails, Sculk & Trials, Sea & Coral, Signs, Stone & Bricks, Storage & Decor, Technical, Terrain, Wood, Workstations.
- **Items** — Books & Maps, Brewing, Bundles, Clocks & Compasses, Decor & Lighting, Doors, Dyes & Patterns, Farming & Nature, Food, Materials, Music, Pottery, Redstone & Technical, Signs, Spawn Eggs, Tools & Buckets, Transport, Treasures & Keys, Weapons.
- **Mobs** — Aquatic, Bosses, Farm Animals, Golems & Allies, Hostile, Mounts, Nether, Pets, Players, Undead, Villagers, Wildlife.
- **Armor & Gear** — Animal Gear, Animal Gear Icons, Armor Icons, Armor Trims, Elytra & Stands, Shields, Templates, Trim Palettes, Worn Armor.
- **Objects** — Banners, Boats & Minecarts, Chests, Crystals & Conduits, Cushions, Pots, Projectiles & Lines.
- **UI & HUD** — Advancements & Stats, Books & Recipes, Boss Bars, Buttons & Menus, Creative, Fonts, HUD, Hearts, Icons & Alerts, Inventory & Storage, Multiplayer, Sign Editor, Slots, Title & Worlds, Workstations.
- **World & Maps** — Biome Colors, Fluids & Fire, Maps, Moon Phases, Sky & Weather.
- **Effects** — Basic Particles, Block Breaking, Combat & Explosions, Enchanting & Magic, Fire & Smoke, Glint & Shadows, Leaves & Fireflies, Portals, Beams & Orbs, Screen Overlays, Sculk & Souls, Status Effects, Trials & Omens, Water & Geysers.
- **Paintings** — Backing, Landscape, Portrait, Square.
- **Mods** — Armor & Gear, Blocks, Building Overlays, Characters, Items, Paintings, Sky & Rendering, UI & Fonts.

Keep unfamiliar paths accessible through **All**. Changing the browsing categories must leave the actual resource paths intact.

### 7. [Browse and edit mod textures in the active pack](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-mod-sources)

- Select a mod in **Mods**. Show both its own textures and the vanilla textures its models reference. Filter by **All Sources**, **Shared** (vanilla), or **Mod-specific**. Keep unresolved references visible as **Unknown**. Label models that combine both sources **Mixed**.
- Show which models and mods reference a shared texture when known. Make it clear that editing the shared path affects every use of that texture. Refer to the same pack file and progress wherever it appears.
- Support placeholders, loading the original, editing in PhotoCraft, completion tracking, restoring, copying to another pack, and remembering browsing preferences just as for vanilla textures.
- Save overrides in the active resource pack using the original namespace and texture path. Preserve companion metadata and leave the mod JAR untouched. For ZIPs, use the normal working copy and **Save ZIP** workflow.
- Verify with a mixed model such as the Macaw's Furniture oak cabinet. Replacing its mod-specific handle texture must leave vanilla oak logs unchanged. Replacing the shared oak log texture affects the cabinet and other models that use it.

### 8. [Choose how placeholders appear and replace textures with local PNGs](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-png-replacement)

Offer three display modes. Changing modes never adds files to the pack or changes which textures count as included.

- **Hide Placeholders** — Show only textures included in the pack.
- **Blank Placeholders** — Show named empty tiles for missing textures.
- **Vanilla Placeholders** — Show vanilla artwork for missing textures with a clear visual indicator that these are references.

Right-click any texture or placeholder and choose **Replace with PNG…** to select a local PNG. Support both vanilla and mod-specific textures.

- If the selected PNG's resolution differs from the pack's target for that texture, show both resolutions and ask whether to **Keep Original Resolution** or **Resize to Match Pack** before writing. Skip the prompt when they match.
- Copy the PNG into the active pack using the selected texture's exact namespace, folder, and filename. Leave the source PNG untouched.
- Refresh the thumbnail and preview immediately. Canceling the selection or resolution prompt leaves the pack unchanged.

### 9. [Drag and drop PNGs from Windows File Explorer](https://github.com/EtherealProject3D/Packsmith/tree/codex/0.3.1-png-drop)

Drag a PNG onto a vanilla or modded texture tile in the active pack. Highlight the target tile while dragging.

- Dropping onto a placeholder adds the texture without an overwrite prompt.
- Dropping onto an existing texture requires explicit confirmation before overwriting it. Name the destination texture in the prompt. Canceling leaves the existing texture untouched.
- Follow the same resolution choices as item 8. Copy the PNG to the correct folder and filename, preserve the source file, and refresh the thumbnail and preview immediately. Write nothing until all required prompts are confirmed.

## Planned

- The next full release milestone is **0.4.0**. The feature list remains open.

### Future release — Minecraft Version Manager and legacy Java support

No target version has been assigned. Aim to support Minecraft Java as far back as technically possible, including Classic, Indev, Alpha and Beta.

- **Minecraft Version Manager** — Scan installed versions or add a local client JAR manually. Detect the version and texture layout where possible, remember added versions and make them available in **New Pack** and **Open Pack**. Show which features each version supports.
- **Automatic categorization** — Recognize historical filenames, folder layouts and version-specific texture sheet positions. Keep unidentified textures accessible under **Unclassified**.
- **Legacy texture sheets** — Show individual tiles from sheets such as `terrain.png` and `gui/items.png` in the usual categories. Let users edit a tile in their preferred editor and write it back to the correct position in the pack’s sheet. Preserve all other tiles and leave the client JAR untouched.
- **Version-compatible output** — Use the selected version’s filenames, folder structure, metadata and texture sheets. Where a playable pack is technically infeasible, support browsing and individual asset editing wherever possible and explain the limitation.

## Released

See the [changelog](CHANGELOG.md) for published versions and the changes from local builds 0.3.1 and 0.3.2.

## Deferred for later discussion

Decide how to integrate the Version Manager with **Convert Older Pack** and which conversion improvements to prioritize.
