# Packsmith roadmap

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
- A future opt-in for development updates will be off by default. Its target version is undecided.

## Released

See the [changelog](CHANGELOG.md) for the published versions through 0.3.0.

## Deferred for later discussion

Packsmith must support multiple Minecraft Java versions. Decide later how far back support should extend, whether users can add version support, and which conversion improvements to prioritize.
