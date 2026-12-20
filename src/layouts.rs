//! Java texture-space coordinates. The layer writer and both previews use
//! the same schema. A slot includes the one-pixel bevel around the item.
use serde::Serialize;
use std::collections::BTreeMap;

pub const GUI: &str = "assets/minecraft/textures/gui/";
#[derive(Serialize)]
pub struct Region {
    pub name: &'static str,
    pub rect: [u32; 4],
    pub grid: [u32; 2],
}
#[derive(Serialize)]
pub struct Layout {
    pub size: [u32; 2],
    pub view: [u32; 2],
    pub regions: Vec<Region>,
    pub labels: Vec<(&'static str, u32, u32, bool)>,
    pub kind: &'static str,
}
impl Layout {
    fn part(&mut self, name: &'static str, rect: [u32; 4]) {
        self.regions.push(Region {
            name,
            rect,
            grid: [0, 0],
        });
    }
    fn slots(&mut self, name: &'static str, x: u32, y: u32, c: u32, r: u32) {
        self.regions.push(Region {
            name,
            rect: [x, y, 18 * c, 18 * r],
            grid: [c, r],
        });
    }
    pub fn lookup(&self, x: u32, y: u32) -> usize {
        self.regions
            .iter()
            .position(|part| {
                let [l, t, w, h] = part.rect;
                x >= l && x < l + w && y >= t && y < t + h
            })
            .unwrap_or(self.regions.len() - 1)
    }
}
pub fn all() -> BTreeMap<String, Layout> {
    let mut map = BTreeMap::new();
    for (kind, title, h) in [
        ("inventory", "Crafting", 166),
        ("crafting_table", "Crafting", 166),
        ("furnace", "Furnace", 166),
        ("blast_furnace", "Blast Furnace", 166),
        ("smoker", "Smoker", 166),
        ("dispenser", "Dispenser", 166),
        ("hopper", "Item Hopper", 133),
        ("shulker_box", "Shulker Box", 166),
        ("generic_54", "Large Chest", 222),
    ] {
        let mut l = Layout {
            size: [256, 256],
            view: [176, h],
            regions: vec![],
            labels: vec![],
            kind,
        };
        let centered = matches!(kind, "furnace" | "smoker" | "blast_furnace" | "dispenser");
        l.labels.push((
            title,
            match kind {
                "inventory" => 97,
                "crafting_table" => 29,
                _ if centered => 88,
                _ => 8,
            },
            6,
            centered,
        ));
        if kind != "inventory" {
            l.labels.push(("Inventory", 8, h - 94, false));
        }
        l.slots("Inventory (27)", 7, h - 83, 9, 3);
        l.slots("Hotbar (9)", 7, h - 25, 9, 1);
        match kind {
            "inventory" => {
                l.slots("Armor", 7, 7, 1, 4);
                l.slots("Offhand", 76, 61, 1, 1);
                l.part("Player window", [25, 7, 51, 72]);
                l.slots("Crafting grid", 97, 17, 2, 2);
                l.part("Crafting arrow", [134, 27, 18, 18]);
                l.slots("Output", 153, 27, 1, 1);
            }
            "crafting_table" => {
                l.slots("Crafting grid", 29, 16, 3, 3);
                l.part("Crafting arrow", [89, 34, 24, 17]);
                l.part("Output", [119, 30, 26, 26]);
            }
            "hopper" => l.slots("Hopper", 43, 19, 5, 1),
            "dispenser" => l.slots("Dispenser", 61, 16, 3, 3),
            "generic_54" => l.slots("Chest", 7, 17, 9, 6),
            "shulker_box" => l.slots("Storage", 7, 17, 9, 3),
            _ => {
                l.slots("Input", 55, 16, 1, 1);
                l.slots("Fuel", 55, 52, 1, 1);
                l.part("Output", [111, 30, 26, 26]);
                l.part("Flame", [56, 36, 14, 14]);
                l.part("Progress arrow", [79, 34, 24, 16]);
                for (name, w, h, label) in [
                    ("lit_progress", 14, 14, "Flame"),
                    ("burn_progress", 24, 16, "Progress arrow"),
                ] {
                    map.insert(
                        format!("{GUI}sprites/container/{kind}/{name}.png"),
                        Layout {
                            size: [w, h],
                            view: [w, h],
                            regions: vec![Region {
                                name: label,
                                rect: [0, 0, w, h],
                                grid: [0, 0],
                            }],
                            labels: vec![],
                            kind,
                        },
                    );
                }
            }
        }
        l.part("Background", [4, 4, 168, h - 8]);
        l.part("Frame", [0, 0, 176, h]);
        l.part("Remaining texture", [0, 0, 256, 256]);
        map.insert(format!("{GUI}container/{kind}.png"), l);
    }
    for name in ["button", "button_highlighted", "button_disabled"] {
        let mut l = Layout {
            size: [200, 20],
            view: [200, 20],
            regions: vec![],
            labels: vec![("Options...", 100, 6, true)],
            kind: "button",
        };
        l.part("Button face", [2, 2, 196, 16]);
        l.part("Frame", [0, 0, 200, 20]);
        map.insert(format!("{GUI}sprites/widget/{name}.png"), l);
    }
    let mut l = Layout {
        size: [182, 22],
        view: [182, 22],
        regions: vec![],
        labels: vec![],
        kind: "hotbar",
    };
    l.regions.push(Region {
        name: "Hotbar (9)",
        rect: [1, 1, 180, 20],
        grid: [9, 1],
    });
    l.part("Frame", [0, 0, 182, 22]);
    map.insert(format!("{GUI}sprites/hud/hotbar.png"), l);
    map
}
