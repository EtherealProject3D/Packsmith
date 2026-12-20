//! Minimal 8-bit RGB PSD writer. Store only each part's bounding rectangle,
//! with PackBits rows so large nearest-neighbour templates remain practical.
use crate::layouts::Layout;
use anyhow::{Result, ensure};
use image::RgbaImage;

const GUIDES: &str = "Packsmith Guides";
const REFERENCE: &str = "Packsmith Reference";
pub const HELPERS: [&str; 2] = [GUIDES, REFERENCE];
fn short(out: &mut Vec<u8>, n: u16) {
    out.extend(n.to_be_bytes())
}
fn long(out: &mut Vec<u8>, n: u32) {
    out.extend(n.to_be_bytes())
}
fn block(out: &mut Vec<u8>, b: &[u8]) {
    long(out, b.len() as u32);
    out.extend(b)
}
fn rle(row: &[u8], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < row.len() {
        let start = i;
        if i + 2 < row.len() && row[i] == row[i + 1] && row[i] == row[i + 2] {
            i += 3;
            while i < row.len() && i - start < 128 && row[i] == row[start] {
                i += 1
            }
            out.extend([(257 - (i - start)) as u8, row[start]]);
        } else {
            i += 1;
            while i < row.len() && i - start < 128 {
                if i + 2 < row.len() && row[i] == row[i + 1] && row[i] == row[i + 2] {
                    break;
                }
                i += 1;
            }
            out.push((i - start - 1) as u8);
            out.extend(&row[start..i]);
        }
    }
}
struct Canvas<'a> {
    layout: &'a Layout,
    source: &'a RgbaImage,
    vanilla: &'a RgbaImage,
    scale: u32,
    blank: bool,
    owners: Vec<usize>,
    guides: RgbaImage,
}
impl Canvas<'_> {
    fn pixel(&self, layer: Option<usize>, x: u32, y: u32) -> [u8; 4] {
        let [w, h] = self.layout.size;
        let (u, v) = (x / self.scale, y / self.scale);
        let value = |img: &RgbaImage| {
            img.get_pixel(
                x * img.width() / (w * self.scale),
                y * img.height() / (h * self.scale),
            )
            .0
        };
        match layer {
            Some(0) => self.guides.get_pixel(u, v).0,
            Some(1) => value(self.vanilla),
            Some(n) if self.owners[(v * w + u) as usize] != n - 2 => [0; 4],
            _ if self.blank => [0; 4],
            _ => value(self.source),
        }
    }
    fn planes(&self, layer: Option<usize>, [x, y, w, h]: [u32; 4]) -> Vec<Vec<u8>> {
        let mut planes = vec![vec![0; 2 * h as usize]; 4];
        let mut rows = vec![vec![0; w as usize]; 4];
        let repeat = if self.source.width() == self.layout.size[0] || matches!(layer, Some(0 | 1)) {
            self.scale
        } else {
            1
        };
        for dy in (0..h).step_by(repeat as usize) {
            for dx in 0..w {
                let rgba = self.pixel(layer, x + dx, y + dy);
                for c in 0..4 {
                    rows[c][dx as usize] = rgba[c];
                }
            }
            for (plane, row) in planes.iter_mut().zip(&rows) {
                let start = plane.len();
                rle(row, plane);
                let n = plane.len() - start;
                for i in 0..repeat {
                    let at = ((dy + i) * 2) as usize;
                    plane[at..at + 2].copy_from_slice(&(n as u16).to_be_bytes());
                    if i > 0 {
                        plane.extend_from_within(start..start + n);
                    }
                }
            }
        }
        planes
    }
}
fn guides(l: &Layout) -> RgbaImage {
    let [w, h] = l.size;
    let mut g = RgbaImage::new(w, h);
    let mut outline = |x: u32, y: u32, w: u32, h: u32, c: [u8; 4]| {
        for i in x..x + w {
            for j in y..y + h {
                if i == x || i == x + w - 1 || j == y || j == y + h - 1 {
                    g.put_pixel(i, j, image::Rgba(c));
                }
            }
        }
    };
    for r in &l.regions {
        if r.name == "Remaining texture" {
            continue;
        }
        let [x, y, w, h] = r.rect;
        let [cols, rows] = r.grid.map(|n| n.max(1));
        for j in 0..rows {
            for i in 0..cols {
                outline(
                    x + i * w / cols,
                    y + j * h / rows,
                    w / cols,
                    h / rows,
                    [51, 233, 193, 195],
                );
            }
        }
    }
    for &(text, x, y, center) in &l.labels {
        let width = text.len() as u32 * 6;
        outline(
            if center { x - width / 2 } else { x },
            y,
            width,
            9,
            [255, 184, 82, 220],
        );
    }
    g
}
pub fn document(
    layout: &Layout,
    source: &RgbaImage,
    vanilla: &RgbaImage,
    scale: u32,
    blank: bool,
) -> Result<Vec<u8>> {
    let [w, h] = layout.size;
    ensure!(
        (1..=32).contains(&scale) && vanilla.dimensions() == (w, h),
        "This client uses a different UI layout."
    );
    let owners = (0..h)
        .flat_map(|y| (0..w).map(move |x| layout.lookup(x, y)))
        .collect();
    let canvas = Canvas {
        layout,
        source,
        vanilla,
        scale,
        blank,
        owners,
        guides: guides(layout),
    };
    let full = [0, 0, w * scale, h * scale];
    let mut header = b"8BPS".to_vec();
    short(&mut header, 1);
    header.extend([0; 6]);
    short(&mut header, 4);
    long(&mut header, h * scale);
    long(&mut header, w * scale);
    short(&mut header, 8);
    short(&mut header, 3);
    long(&mut header, 0);
    long(&mut header, 0);
    let mut info = vec![];
    let mut data = vec![];
    short(&mut info, (-(layout.regions.len() as i16 + 2)) as u16);
    let layers = HELPERS.into_iter().map(|name| (name, full)).chain(
        layout
            .regions
            .iter()
            .map(|p| (p.name, p.rect.map(|v| v * scale))),
    );
    for (i, (name, rect)) in layers.enumerate() {
        let [x, y, rw, rh] = rect;
        for n in [y, x, y + rh, x + rw] {
            long(&mut info, n)
        }
        short(&mut info, 4);
        let mut planes = canvas.planes(Some(i), rect);
        for c in [3usize, 0, 1, 2] {
            short(&mut info, if c == 3 { 65535 } else { c as u16 });
            long(&mut info, planes[c].len() as u32 + 2);
            short(&mut data, 1);
            data.append(&mut planes[c]);
        }
        info.extend(b"8BIMnorm");
        info.extend([255, 0, if i == 1 || i == 0 && !blank { 2 } else { 0 }, 0]);
        let mut extra = vec![0; 8];
        extra.push(name.len() as u8);
        extra.extend(name.as_bytes());
        extra.resize(extra.len().next_multiple_of(4), 0);
        block(&mut info, &extra);
    }
    long(
        &mut header,
        (8 + (info.len() + data.len()).next_multiple_of(2)) as u32,
    );
    long(
        &mut header,
        (info.len() + data.len()).next_multiple_of(2) as u32,
    );
    header.append(&mut info);
    header.append(&mut data);
    if !header.len().is_multiple_of(2) {
        header.push(0)
    }
    long(&mut header, 0);
    short(&mut header, 1);
    let planes = canvas.planes(None, full);
    let start = (2 * h * scale) as usize;
    for p in &planes {
        header.extend(&p[..start])
    }
    for p in planes {
        header.extend(&p[start..])
    }
    Ok(header)
}
