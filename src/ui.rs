use raylib_sys::{self as ray, Color, Rectangle, Texture, Vector2};
use std::{collections::HashMap, env, ffi::CString, path::PathBuf};

#[derive(Default)]
pub struct Panel<'a> {
    pub kind: usize,
    pub zh: bool,
    pub heading: &'a str,
    pub body: &'a str,
    pub hint: &'a str,
    pub options: &'a [&'a str],
    pub selected: usize,
    pub order: &'a [usize],
    pub shards: u8,
    pub full: bool,
    pub stamina: f32,
    pub time: f32,
    pub kite: u8,
    pub bearing: f32,
    pub map_pos: [f32; 2],
}

const CREAM: Color = Color::new(255, 251, 232, 255);
const GOLD: Color = Color::new(255, 218, 128, 255);
const NAVY: Color = Color::new(10, 45, 73, 255);
const SEA: Color = Color::new(108, 246, 218, 255);
const MIST: Color = Color::new(187, 223, 228, 255);

type Point = [f32; 2];
type Sprite = [u16; 4];

const WHALE: Sprite = [192, 412, 96, 48];
const STAR: Sprite = [288, 412, 32, 32];
const COURSE: Sprite = [320, 412, 32, 32];
const KEY: Sprite = [352, 412, 32, 32];
const NEXT: Sprite = [384, 412, 32, 32];
const FLOURISH: Sprite = [416, 396, 96, 48];
const PAPER: Sprite = [0, 224, 512, 124];
const TAG: Sprite = [216, 180, 296, 44];
const SHORT_TAG: Sprite = [0, 468, 152, 44];
const ROPE: Sprite = [325, 396, 24, 16];
const WHITE: Sprite = [360, 403, 2, 2];
const WAVE: Sprite = [160, 461, 184, 51];

#[derive(Clone, Copy)]
struct Glyph {
    source: Rectangle,
    offset: Point,
    advance: f32,
}

struct Paragraph<'a> {
    lines: [&'a str; 14],
    count: usize,
    size: f32,
}

pub struct Ui {
    font: ray::Font,
    glyphs: HashMap<char, Glyph>,
    atlas: Texture,
    map: Texture,
    scale: f32,
    width: f32,
    height: f32,
    remaining: usize,
}

fn asset_path(name: &str) -> PathBuf {
    let relative = PathBuf::from("assets").join(name);
    if !relative.is_file() {
        if let Ok(executable) = env::current_exe() {
            for directory in executable.ancestors().skip(1).take(2) {
                let path = directory.join(&relative);
                if path.is_file() {
                    return path;
                }
            }
        }
    }
    relative
}

fn texture(name: &str) -> Texture {
    let path = CString::new(asset_path(name).as_os_str().as_encoded_bytes()).unwrap();
    unsafe {
        let mut image = ray::LoadTexture(path.as_ptr());
        if image.id != 0 {
            ray::GenTextureMipmaps(&mut image);
            ray::SetTextureFilter(image, ray::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32);
        }
        image
    }
}

fn typeface() -> (ray::Font, HashMap<char, Glyph>) {
    let mut codepoints: Vec<i32> = (32..=126).collect();
    for source in [
        include_str!("game.rs"),
        include_str!("main.rs"),
        include_str!("ui.rs"),
    ] {
        codepoints.extend(
            source
                .chars()
                .filter(|symbol| !symbol.is_ascii())
                .map(|symbol| symbol as i32),
        );
    }
    codepoints.sort_unstable();
    codepoints.dedup();
    let directory = env::var_os("GIZLET_FONT_DIR").map(PathBuf::from);
    let bundled = asset_path("fonts/GizletSans-Bold.ttf");
    let paths = directory
        .map(|path| path.join("GizletSans-Bold.ttf"))
        .into_iter()
        .chain([bundled]);
    unsafe {
        let pixels = (ray::GetRenderHeight() as f32 / 12.)
            .clamp(40., 96.)
            .round() as i32;
        let fallback = ray::GetFontDefault();
        let mut font = fallback;
        for path in paths.filter(|path| path.is_file()) {
            let path = CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
            let loaded = ray::LoadFontEx(
                path.as_ptr(),
                pixels,
                codepoints.as_ptr(),
                codepoints.len() as i32,
            );
            if loaded.texture.id != fallback.texture.id
                && ray::IsFontValid(loaded)
                && loaded.glyphCount >= 95
            {
                font = loaded;
                ray::SetTextureFilter(
                    font.texture,
                    ray::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
                );
                break;
            }
            ray::UnloadFont(loaded);
        }
        let mut glyphs = HashMap::with_capacity(font.glyphCount as usize);
        let padding = (font.glyphPadding as f32).min(1.);
        for index in 0..font.glyphCount as usize {
            let info = *font.glyphs.add(index);
            let mut source = *font.recs.add(index);
            let advance = if info.advanceX > 0 {
                info.advanceX as f32 + 0.45
            } else {
                source.width
            };
            source.x -= padding;
            source.y -= padding;
            source.width += 2. * padding;
            source.height += 2. * padding;
            glyphs.insert(
                char::from_u32(info.value as u32).unwrap_or('?'),
                Glyph {
                    source,
                    offset: [
                        info.offsetX as f32 - padding + source.width * 0.5,
                        info.offsetY as f32 - padding + source.height * 0.5
                            - (font.baseSize as f32 * 0.48).round(),
                    ],
                    advance,
                },
            );
        }
        (font, glyphs)
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            ray::UnloadFont(self.font);
            ray::UnloadTexture(self.atlas);
            ray::UnloadTexture(self.map);
        }
    }
}

impl Ui {
    pub fn new() -> Self {
        let (font, glyphs) = typeface();
        Self {
            font,
            glyphs,
            atlas: texture("fonts/windbell.png"),
            map: texture("map.png"),
            scale: 1.,
            width: 640.,
            height: 480.,
            remaining: 0,
        }
    }

    pub fn draw(&mut self, panel: &Panel<'_>) -> usize {
        let width = unsafe { ray::GetScreenWidth() }.max(1) as f32;
        let height = unsafe { ray::GetScreenHeight() }.max(1) as f32;
        self.scale = (width / 640.).min(height / 480.);
        self.width = width / self.scale;
        self.height = height / self.scale;
        let budget = if matches!(panel.kind, 0 | 3 | 5) {
            439
        } else {
            119
        };
        self.remaining = budget;
        match panel.kind {
            0 => self.title(panel),
            1 => self.play(panel),
            2 | 4 => self.dialog(panel),
            3 => self.pause(panel),
            5 => self.confirm(panel),
            _ => {}
        }
        (budget - self.remaining) * 4
    }

    fn quad(
        &mut self,
        texture: Texture,
        source: Rectangle,
        center: Point,
        size: Point,
        angle: f32,
        tint: Color,
    ) {
        if texture.id == 0 || self.remaining == 0 || size[0] <= 0. || size[1] <= 0. {
            return;
        }
        let width = self.scale * size[0];
        let height = self.scale * size[1];
        let origin = Vector2 {
            x: width * 0.5,
            y: height * 0.5,
        };
        let target = Rectangle {
            x: center[0] * self.scale,
            y: center[1] * self.scale,
            width,
            height,
        };
        unsafe { ray::DrawTexturePro(texture, source, target, origin, angle, tint) };
        self.remaining -= 1;
    }

    fn source(&self, sprite: Sprite) -> Rectangle {
        let [left, top, width, height] = sprite.map(f32::from);
        let factor = self.atlas.width as f32 / 512.;
        Rectangle {
            x: left * factor,
            y: top * factor,
            width: width * factor,
            height: height * factor,
        }
    }

    fn stamp(&mut self, sprite: Sprite, center: Point, size: Point, tint: Color) {
        self.quad(self.atlas, self.source(sprite), center, size, 0., tint);
    }

    fn icon(&mut self, sprite: Sprite, center: Point, width: f32) {
        let height = width * f32::from(sprite[3]) / f32::from(sprite[2]);
        self.stamp(sprite, center, [width, height], Color::WHITE);
    }

    fn glyph(&self, symbol: char) -> Glyph {
        let symbol = if symbol == '\t' { ' ' } else { symbol };
        self.glyphs
            .get(&symbol)
            .copied()
            .unwrap_or_else(|| self.glyphs[&'?'])
    }

    fn units(&self, text: &str) -> f32 {
        text.chars()
            .map(|symbol| self.glyph(symbol).advance)
            .sum::<f32>()
            / (self.font.baseSize as f32 * 0.75)
    }

    fn label(&mut self, text: &str, center: Point, size: f32, width: f32, tint: Color) {
        let units = self.units(text);
        let fitted = size.min(width / units.max(0.01));
        self.left(
            text,
            [center[0] - units * fitted * 0.5, center[1]],
            fitted,
            tint,
        );
    }

    fn left(&mut self, text: &str, start: Point, size: f32, tint: Color) {
        let factor = size / (self.font.baseSize as f32 * 0.75);
        let mut cursor = start[0];
        for symbol in text.chars() {
            if self.remaining == 0 {
                break;
            }
            let glyph = self.glyph(symbol);
            if !symbol.is_whitespace() {
                let center = [
                    cursor + glyph.offset[0] * factor,
                    start[1] + glyph.offset[1] * factor,
                ];
                let dimensions = [glyph.source.width * factor, glyph.source.height * factor];
                self.quad(
                    self.font.texture,
                    glyph.source,
                    center,
                    dimensions,
                    0.,
                    tint,
                );
            }
            cursor += glyph.advance * factor;
        }
    }

    fn line_end(&self, text: &str, width: f32, size: f32) -> usize {
        let mut remaining = width * self.font.baseSize as f32 * 0.75 / size;
        let mut boundary = 0;
        let mut previous = ' ';
        for (offset, symbol) in text.char_indices() {
            if symbol == '\n' {
                return offset;
            }
            if symbol.is_whitespace()
                || (symbol >= '　'
                    && !"。，、！？：；」）》…".contains(symbol)
                    && !"「（《".contains(previous))
            {
                boundary = offset;
            }
            remaining -= self.glyph(symbol).advance;
            if remaining < 0. && offset > 0 {
                return if boundary > 0 { boundary } else { offset };
            }
            previous = symbol;
        }
        text.len()
    }

    fn wrap<'a>(&self, text: &'a str, width: f32, mut size: f32, limit: usize) -> Paragraph<'a> {
        let text = text.trim();
        loop {
            let mut result = Paragraph {
                lines: [""; 14],
                count: 0,
                size,
            };
            let mut rest = text;
            while !rest.is_empty() && result.count < limit.min(result.lines.len()) {
                let boundary = self.line_end(rest, width, size);
                result.lines[result.count] = rest[..boundary].trim_end();
                result.count += 1;
                rest = rest[boundary..].trim_start();
            }
            if rest.is_empty() && result.count == 2 && !text.contains('\n') {
                let total = self.units(text) * size;
                let target = total * 0.55;
                let mut split = self.line_end(text, width.min(target), size);
                let mut distance = total * 0.19;
                for (offset, symbol) in
                    text.match_indices(['。', '！', '？', '，', '；', '.', ',', '!', '?'])
                {
                    let end = offset + symbol.len();
                    let line_width = self.units(&text[..end]) * size;
                    if (line_width - target).abs() < distance
                        && line_width <= width
                        && total - line_width <= width
                    {
                        distance = (line_width - target).abs();
                        split = end;
                    }
                }
                if self.units(text[split..].trim_start()) * size <= width {
                    result.lines[0] = text[..split].trim_end();
                    result.lines[1] = text[split..].trim_start();
                }
            }
            if rest.is_empty() || size <= 12. {
                return result;
            }
            size -= 1.;
        }
    }

    fn menu(&mut self, panel: &Panel<'_>, center: Point, width: f32, spacing: f32) {
        let first = center[1] - panel.options.len().saturating_sub(1) as f32 * spacing * 0.5;
        let row = |index: usize| [center[0], first + spacing * index as f32];
        let height = (spacing - 2.).min(44.);
        for index in 0..panel.options.len() {
            let selected = index == panel.selected;
            let sprite = if selected {
                [0, 136, 216, 44]
            } else {
                [0, 180, 216, 44]
            };
            let extent = if selected { width } else { width * 0.94 };
            self.stamp(sprite, row(index), [extent, height], Color::WHITE);
        }
        for (index, text) in panel.options.iter().enumerate() {
            let tint = if index == panel.selected { NAVY } else { CREAM };
            self.label(
                text,
                row(index),
                (height * 0.47).min(19.),
                width * 0.65,
                tint,
            );
        }
    }

    fn title(&mut self, panel: &Panel<'_>) {
        let extra = (self.width - 640.).min(300.);
        let center = 151. + extra * 0.15;
        let middle = self.height * 0.5;
        let logo = if panel.zh {
            [0, 0, 256, 136]
        } else {
            [256, 0, 256, 136]
        };
        self.stamp(
            [354, 451, 154, 58],
            [center * 1.28, middle],
            [center * 2.56, self.height],
            Color::WHITE,
        );
        self.icon(logo, [center, middle - 129.], 253. + extra * 0.15);
        if !panel.body.is_empty() {
            let length = (self.units(panel.body) * 17.).min(center * 1.36);
            for side in [-1., 1.] {
                self.icon(
                    STAR,
                    [center + side * (length * 0.5 + 15.), middle - 38.],
                    19.,
                );
            }
            self.label(panel.body, [center, middle - 36.5], 17., length, NAVY);
            self.label(panel.body, [center, middle - 38.], 17., length, CREAM);
        }
        self.menu(panel, [center, middle + 80.], 213., 46.);
        if !panel.hint.is_empty() {
            let width = (self.units(panel.hint) * 14. + 50.).clamp(136., self.width - 36.);
            let anchor = [self.width - width * 0.5 - 16., self.height - 30.];
            self.stamp(TAG, anchor, [width, 33.], Color::WHITE);
            self.label(panel.hint, anchor, 14., width - 38., CREAM);
        }
    }

    fn progress(&mut self, panel: &Panel<'_>, start: Point) {
        let [left, middle] = start;
        self.icon([0, 348, 192, 48], [left + 96., middle], 192.);
        let bottle = if panel.full {
            [364, 348, 44, 48]
        } else {
            [320, 348, 44, 48]
        };
        self.icon(bottle, [left + 24., middle - 0.5], 34.);
        for index in 0..3 {
            let bell = if panel.order.contains(&index) {
                [408, 348, 32, 40]
            } else {
                [440, 348, 32, 40]
            };
            self.icon(bell, [left + 58. + index as f32 * 21., middle], 18.);
        }
        self.icon([472, 348, 40, 40], [left + 130., middle], 24.);
        if panel.kite == 1 {
            self.icon(WHALE, [left + 210., middle], 37.);
        } else if panel.kite == 2 {
            self.icon(WHALE, [left + 206., middle - 5.], 32.);
            self.icon(WHALE, [left + 218., middle + 7.], 22.);
        }
        let count = ["0/3", "1/3", "2/3", "3/3"][usize::from(panel.shards.min(3))];
        self.label(count, [left + 157., middle], 17., 33., CREAM);
    }

    fn play(&mut self, panel: &Panel<'_>) {
        let margin = 14.;
        if panel.bearing.is_finite() {
            let pivot = [self.width - 44., 42.];
            self.icon([192, 348, 64, 64], pivot, 58.);
            self.quad(
                self.atlas,
                self.source([256, 348, 64, 64]),
                pivot,
                [58., 58.],
                panel.bearing.to_degrees(),
                Color::WHITE,
            );
        }
        if !panel.heading.is_empty() {
            let width = (self.units(panel.heading) * 16. + 94.).min(self.width - 74.);
            self.stamp(
                [216, 136, 296, 44],
                [width * 0.5, 78.],
                [width, 35.],
                Color::WHITE,
            );
            self.icon(COURSE, [margin + 11., 78.], 20.);
            self.label(
                panel.heading,
                [margin + 27. + (width - 94.) * 0.5, 78.],
                16.,
                width - 94.,
                CREAM,
            );
        }
        if panel.stamina < 1. {
            let side = if panel.heading.is_empty() { 72. } else { 106. };
            let bar = panel.stamina.clamp(0., 1.) * 134.;
            let tint = if panel.stamina < 0.24 {
                Color::new(255, 137, 91, 255)
            } else {
                SEA
            };
            self.stamp(
                [0, 448, 150, 20],
                [margin + 75., side],
                [150., 20.],
                Color::WHITE,
            );
            self.stamp(WHITE, [margin + 8. + bar * 0.5, side], [bar, 6.], tint);
        }
        self.progress(panel, [margin, 36.]);
        if !panel.hint.is_empty() {
            self.action(panel.hint);
        }
        if !panel.body.is_empty() {
            let width = (self.units(panel.body) * 17. + 68.).clamp(154., self.width - 40.);
            let center = [
                self.width * 0.5,
                self.height - if panel.hint.is_empty() { 44. } else { 88. },
            ];
            self.stamp(TAG, center, [width, 43.], Color::WHITE);
            self.icon(STAR, [center[0] - width * 0.5 + 23., center[1]], 17.);
            self.icon(STAR, [center[0] + width * 0.5 - 23., center[1]], 17.);
            self.label(panel.body, center, 17., width - 68., CREAM);
        }
    }

    fn action(&mut self, hint: &str) {
        let (primary, secondary) = hint.split_once("    ").unwrap_or((hint, ""));
        let mut parts = [("", "", 0., 0.); 2];
        let gap = if secondary.is_empty() { 0. } else { 18. };
        let mut length = gap;
        for (part, command) in parts.iter_mut().zip([primary, secondary]) {
            let (button, verb) = match command.trim().split_once(' ') {
                Some((key, text))
                    if matches!(key, "Space" | "空格")
                        || key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase() =>
                {
                    (key, text.trim_start())
                }
                _ => ("", command),
            };
            let cap = if button.is_empty() {
                0.
            } else {
                (self.units(button) * 15. + 15.).max(28.) + 9.
            };
            let text = self.units(verb) * 18.;
            *part = (button, verb, cap, text);
            length += cap + text;
        }
        let width = (length + 43.).clamp(113., self.width - 32.);
        let right = self.width - 15.;
        let middle = self.height - 37.;
        let banner = if width < 205. { SHORT_TAG } else { TAG };
        self.stamp(
            banner,
            [right - width * 0.5, middle],
            [width, 46.],
            Color::WHITE,
        );
        let fit = ((width - 43.) / length.max(1.)).min(1.);
        let mut cursor = right - (width + length * fit) * 0.5;
        for (button, verb, cap, text) in parts {
            if !button.is_empty() {
                let diameter = (cap - 9.) * fit;
                let center = [cursor + diameter * 0.5, middle];
                self.stamp(KEY, center, [diameter, 28.], Color::WHITE);
                self.label(
                    button,
                    center,
                    if button.len() == 1 { 20. } else { 15. },
                    diameter * 0.78,
                    NAVY,
                );
            }
            cursor += cap * fit;
            self.left(verb, [cursor, middle], 18. * fit, CREAM);
            cursor += (text + gap) * fit;
        }
    }

    fn dialog(&mut self, panel: &Panel<'_>) {
        let finale = panel.kind == 4;
        let middle = self.width * 0.5;
        let width = (self.width - 48.).min(706.);
        let content = width - 84.;
        let start = middle - content * 0.5;
        let paragraph = self.wrap(panel.body, content, 18., 3);
        let height = if paragraph.count > 2 { 163. } else { 140. };
        let top = self.height - height - 14.;
        self.stamp(
            PAPER,
            [middle, top + height * 0.5],
            [width, height],
            Color::WHITE,
        );
        let heading = top + 32.;
        if finale {
            let offset = (self.units(panel.heading) * 11.).min(content * 0.34) + 36.;
            for side in [-1., 1.] {
                self.icon(FLOURISH, [middle + side * offset, heading], 68.);
            }
            self.label(panel.heading, [middle, heading], 22., content * 0.68, GOLD);
        } else {
            self.icon(WHALE, [start + 16., heading - 1.], 38.);
            self.label(
                panel.heading,
                [
                    start + 44. + (self.units(panel.heading) * 10.).min(content * 0.4),
                    heading,
                ],
                20.,
                content * 0.8,
                GOLD,
            );
        }
        if !panel.hint.is_empty() {
            let bottom = top + height - 28.;
            let hint = (self.units(panel.hint) * 15.).min(content - 30.);
            self.icon(
                NEXT,
                [start + content - 7., bottom + (panel.time * 4.).sin() * 1.4],
                22.,
            );
            self.label(
                panel.hint,
                [start + content - 23. - hint * 0.5, bottom],
                15.,
                hint,
                GOLD,
            );
        }
        let baseline = top + height * 0.5 + 3. - paragraph.count.saturating_sub(1) as f32 * 12.;
        for (index, line) in paragraph.lines[..paragraph.count].iter().enumerate() {
            let row = baseline + index as f32 * 24.;
            if finale {
                self.label(line, [middle, row], paragraph.size, content, CREAM);
            } else {
                self.left(line, [start, row], paragraph.size, CREAM);
            }
        }
    }

    fn route_map(&mut self, panel: &Panel<'_>, center: Point, width: f32) {
        let height = width * 0.75;
        self.stamp(WHITE, center, [width + 6., height + 6.], GOLD);
        self.stamp(WHITE, center, [width + 4., height + 4.], NAVY);
        let image = Rectangle {
            x: 0.,
            y: 0.,
            width: self.map.width as f32,
            height: self.map.height as f32,
        };
        self.quad(self.map, image, center, [width, height], 0., Color::WHITE);
        let project = |[east, south]: Point| {
            [
                center[0] + width * (east.clamp(0., 1.) - 0.5),
                center[1] + height * (south.clamp(0., 1.) - 0.5),
            ]
        };
        let locations = [[0.20, 0.50], [0.34, 0.22], [0.85, 0.56]].map(project);
        let summit = project([0.57, 0.36]);
        let hero = project(panel.map_pos);
        for (index, point) in locations.iter().enumerate() {
            if panel.order.contains(&index) {
                let across = summit[0] - point[0];
                let down = summit[1] - point[1];
                let halfway = [point[0] + across * 0.5, point[1] + down * 0.5];
                let angle = down.atan2(across).to_degrees();
                self.quad(
                    self.atlas,
                    self.source(ROPE),
                    halfway,
                    [across.hypot(down), 6.],
                    angle,
                    Color::WHITE,
                );
            }
        }
        self.icon(COURSE, summit, 30.);
        let names = if panel.zh {
            ["旧磨坊", "白瀑崖", "潮汐堤"]
        } else {
            ["Old Mill", "Veil Falls", "Tideway"]
        };
        for (index, [across, down]) in locations.into_iter().enumerate() {
            let position = panel.order.iter().position(|bell| *bell == index);
            let marker = if position.is_some() {
                [48, 396, 48, 48]
            } else {
                [0, 396, 48, 48]
            };
            let near = (hero[0] - across).abs() < 48. && (hero[1] - down).abs() < 38.;
            let pin = if near { down - 15. } else { down };
            self.icon(marker, [across, pin - 15.], 36.);
            let label = [across, if near { down + 45. } else { down + 14. }];
            let extent = self.units(names[index]) * 14. + 26.;
            self.stamp(SHORT_TAG, label, [extent, 28.], Color::WHITE);
            if let Some(rank) = position {
                self.label(
                    ["1", "2", "3"][rank.min(2)],
                    [across, pin - 18.],
                    18.,
                    17.,
                    NAVY,
                );
            }
            self.label(names[index], label, 14., extent - 22., CREAM);
        }
        let pulse = 31. + 3. * (panel.time * 3.).sin();
        self.icon([144, 396, 48, 48], hero, pulse);
        self.icon([96, 396, 48, 48], hero, 26.);
    }

    fn pause(&mut self, panel: &Panel<'_>) {
        let middle = self.width * 0.5;
        let center = self.height * 0.5;
        let map_width = (self.width - 258.).min(432.);
        let menu_width = 198. + (self.width - 640.).clamp(0., 30.);
        let gap = 18. + (self.width - 640.).clamp(0., 18.);
        let width = map_width + menu_width + gap;
        let left = middle - width * 0.5;
        let right = left + width;
        let header = center - 198.;
        let area = center - 13.;
        self.stamp(WHITE, [middle, center], [self.width, self.height], NAVY);
        for offset in [0.14, 0.86] {
            self.stamp(
                WAVE,
                [self.width * offset, self.height - 40.],
                [304., 83.],
                Color::new(69, 172, 193, 68),
            );
        }
        self.icon(WHALE, [left + 28., header - 1.], 56.);
        let title = (self.units(panel.heading) * 26.).min(width - 315.);
        self.label(
            panel.heading,
            [left + 68. + title * 0.5, header],
            26.,
            title,
            GOLD,
        );
        self.progress(
            panel,
            [right - if panel.kite == 0 { 188. } else { 228. }, header],
        );
        self.route_map(panel, [left + map_width * 0.5, area], map_width);
        let count = panel.options.len().max(1) as f32;
        let spacing = (map_width * 0.75 / count).min(52.);
        self.menu(panel, [right - menu_width * 0.5, area], menu_width, spacing);
        let objective = center + 177.;
        let span = (self.units(panel.body) * 17.).min(width - 50.);
        if !panel.body.is_empty() {
            self.icon(COURSE, [middle - span * 0.5 - 14., objective], 20.);
            self.label(panel.body, [middle + 8., objective], 17., span, CREAM);
        }
        self.label(panel.hint, [middle, center + 213.], 15., width, MIST);
    }

    fn confirm(&mut self, panel: &Panel<'_>) {
        let middle = self.width * 0.5;
        let center = self.height * 0.5;
        let width = (self.width - 100.).min(622.);
        let content = width - 82.;
        let options = 44. * panel.options.len() as f32;
        let limit = ((306. - options) / 22.).floor().max(1.) as usize;
        let paragraph = self.wrap(panel.body, content, 17., limit);
        let body = 22. * paragraph.count as f32;
        let height = 128. + options + body;
        let top = center - height * 0.5;
        self.stamp(
            WHITE,
            [middle, center],
            [self.width, self.height],
            Color::new(3, 24, 47, 164),
        );
        self.stamp(
            [0, 224, 512, 34],
            [middle, top + 17.],
            [width, 34.],
            Color::WHITE,
        );
        self.stamp(
            [0, 258, 512, 22],
            [middle, center - 16.],
            [width, height - 100.],
            Color::WHITE,
        );
        self.stamp(
            [0, 280, 512, 68],
            [middle, top + height - 34.],
            [width, 68.],
            Color::WHITE,
        );
        let heading = (self.units(panel.heading) * 24.).min(content - 112.);
        for side in [-1., 1.] {
            self.icon(
                FLOURISH,
                [middle + (heading * 0.5 + 32.) * side, top + 36.],
                60.,
            );
        }
        self.label(panel.heading, [middle, top + 36.], 24., heading, GOLD);
        self.menu(panel, [middle, top + 81. + body + options * 0.5], 218., 44.);
        self.label(panel.hint, [middle, top + height - 29.], 15., content, MIST);
        for (index, line) in paragraph.lines[..paragraph.count].iter().enumerate() {
            let baseline = top + 74. + 22. * index as f32;
            if paragraph.count > 2 {
                self.left(
                    line,
                    [middle - content * 0.5, baseline],
                    paragraph.size,
                    CREAM,
                );
            } else {
                self.label(line, [middle, baseline], paragraph.size, content, CREAM);
            }
        }
    }
}
