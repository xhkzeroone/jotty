//! Tabs: the tab bar's layout and what the pointer is over in it, what a
//! tab is called, and moving a tab among the others.
//!
//! The bar looks like Windows 11's (and w11ui's): the tab shown is a card
//! of the terminal's background with rounded corners on the side away from
//! the terminal and curved feet joining it, the others are text on the
//! darker bar with lines between them, and a `+` follows the tabs. The
//! renderer draws it from a [`Layout`] made here, in physical pixels.
//!
//! With `window.decorations = "tabs"` the bar is the window's title bar too:
//! it holds the window buttons where KDE's window decoration puts them, in
//! its style ([`Buttons`]), and its empty part moves the window.

use std::ops::Range;
use std::path::Path;

use crate::config::{TabBar, TabBarPosition};

/// The sizes of the bar's parts, in logical pixels.
const BAR_HEIGHT: f64 = 36.0;
/// The room the bar keeps around a line of text, at the least.
const TEXT_ROOM: f64 = 14.0;
/// The gap between the tabs and the edge of the bar away from the terminal.
const GAP: f64 = 6.0;
const MIN_TAB_WIDTH: f64 = 72.0;
const MAX_TAB_WIDTH: f64 = 240.0;
const NEW_TAB_WIDTH: f64 = 40.0;
/// The space before the first tab.
const MARGIN: f64 = 6.0;
/// The radius of the tab's corners and feet.
const RADIUS: f64 = 7.0;
/// The close button: its side, and how far its center is from the tab's
/// right edge.
const CLOSE_SIDE: f64 = 22.0;
const CLOSE_INSET: f64 = 16.0;
/// Where the title starts in a tab.
const TEXT_INSET: f64 = 12.0;
/// How far the pointer moves on a pressed tab before it drags it, in
/// logical pixels.
const DRAG_THRESHOLD: f64 = 4.0;
/// The room a title bar keeps empty, at the least, to move the window by.
const MIN_DRAG_WIDTH: f64 = 48.0;
/// The width of a Windows button.
const WINDOWS_BUTTON_WIDTH: f64 = 46.0;
/// A Breeze button: a circle 18 pixels across in a slot 4 wider, 6 from
/// the window's edge.
pub const BREEZE_BUTTON: f64 = 18.0;
const BREEZE_SLOT: f64 = BREEZE_BUTTON + 4.0;
const BREEZE_MARGIN: f64 = 6.0;
/// How far from the window's edges the pointer resizes it.
const RESIZE_MARGIN: f64 = 6.0;

/// A window button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Minimize,
    Maximize,
    Close,
}

/// How the window buttons look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Windows 11: rectangles as high as the bar, gray under the pointer,
    /// red for close.
    Windows,
    /// KDE's Breeze: thin symbols that become filled circles under the
    /// pointer, red for close.
    Breeze,
}

/// The window buttons on each side of the title bar, and their style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buttons {
    pub left: Vec<Button>,
    pub right: Vec<Button>,
    pub style: ButtonStyle,
}

impl Default for Buttons {
    /// Windows 11's: the three buttons on the right.
    fn default() -> Buttons {
        Buttons {
            left: Vec::new(),
            right: vec![Button::Minimize, Button::Maximize, Button::Close],
            style: ButtonStyle::Windows,
        }
    }
}

impl Buttons {
    /// The buttons KDE's window decoration shows, from `kwinrc` in
    /// `config_home`; Windows 11's outside KDE.
    #[must_use]
    pub fn load(config_home: &Path, in_kde: bool) -> Buttons {
        let text = std::fs::read_to_string(config_home.join("kwinrc")).ok();
        if text.is_none() && !in_kde {
            return Buttons::default();
        }
        Buttons::from_kwinrc(text.as_deref().unwrap_or(""))
    }

    /// The buttons that `kwinrc` holding `text` sets: KWin's codes `I`
    /// (minimize), `A` (maximize) and `X` (close) in `ButtonsOnLeft` and
    /// `ButtonsOnRight` (others aren't drawn), with KWin's defaults, and
    /// the Breeze style for the Breeze decoration.
    #[must_use]
    pub fn from_kwinrc(text: &str) -> Buttons {
        let (mut left, mut right, mut library) = (None, None, None);
        let mut in_group = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                in_group = line == "[org.kde.kdecoration2]";
                continue;
            }
            if let Some((key, value)) = line.split_once('=').filter(|_| in_group) {
                match key.trim() {
                    "ButtonsOnLeft" => left = Some(value.trim()),
                    "ButtonsOnRight" => right = Some(value.trim()),
                    "library" => library = Some(value.trim()),
                    _ => {}
                }
            }
        }
        let parse = |codes: &str| {
            codes
                .chars()
                .filter_map(|c| match c {
                    'I' => Some(Button::Minimize),
                    'A' => Some(Button::Maximize),
                    'X' => Some(Button::Close),
                    _ => None,
                })
                .collect()
        };
        Buttons {
            left: parse(left.unwrap_or("MS")),
            right: parse(right.unwrap_or("HIAX")),
            style: match library.unwrap_or("org.kde.breeze") {
                "org.kde.breeze" => ButtonStyle::Breeze,
                _ => ButtonStyle::Windows,
            },
        }
    }

    fn slot(&self) -> f64 {
        match self.style {
            ButtonStyle::Windows => WINDOWS_BUTTON_WIDTH,
            ButtonStyle::Breeze => BREEZE_SLOT,
        }
    }

    /// The margin between the buttons and the window's edge.
    fn margin(&self) -> f64 {
        match self.style {
            ButtonStyle::Windows => 0.0,
            ButtonStyle::Breeze => BREEZE_MARGIN,
        }
    }
}

/// An edge or corner of the window, which the pointer resizes it by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// The edge of a window `size` logical pixels big that `pos` (logical,
/// surface-local) resizes it by, if any.
#[must_use]
pub fn edge((width, height): (f64, f64), (x, y): (f64, f64)) -> Option<Edge> {
    let m = RESIZE_MARGIN;
    let (left, right) = (x < m, x >= width - m);
    let (top, bottom) = (y < m, y >= height - m);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => Edge::TopLeft,
        (_, true, true, _) => Edge::TopRight,
        (true, _, _, true) => Edge::BottomLeft,
        (_, true, _, true) => Edge::BottomRight,
        (true, ..) => Edge::Left,
        (_, true, ..) => Edge::Right,
        (_, _, true, _) => Edge::Top,
        (_, _, _, true) => Edge::Bottom,
        _ => return None,
    })
}

/// Whether a window with `count` tabs shows the bar.
#[must_use]
pub fn shown(bar: TabBar, count: usize) -> bool {
    match bar {
        TabBar::Always => true,
        TabBar::Auto => count > 1,
        TabBar::Never => false,
    }
}

/// The height of the bar for cells `cell_height` pixels high at `scale`.
#[must_use]
pub fn bar_height(cell_height: u32, scale: f64) -> u32 {
    let px = |v: f64| (v * scale).round() as u32;
    px(BAR_HEIGHT).max(cell_height + px(TEXT_ROOM))
}

/// A rectangle in physical pixels: left, top, width and height.
pub type Rect = [f32; 4];

/// Where one tab and its parts are.
#[derive(Debug, Clone, PartialEq)]
pub struct TabRect {
    /// The card of the tab, without the gap.
    pub card: Rect,
    /// The pixel columns the title may take.
    pub text: Range<f32>,
    /// The close button.
    pub close: Rect,
}

/// Where the bar and its parts are, in physical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// The top of the bar and its height; the width is the window's.
    pub top: u32,
    pub height: u32,
    pub width: u32,
    pub position: TabBarPosition,
    /// The radius of the corners, and the thickness of thin lines.
    pub radius: f32,
    pub line: f32,
    /// The scale the sizes come from.
    pub scale: f32,
    /// The tabs shown, in order; those that don't fit are left out.
    pub tabs: Vec<TabRect>,
    /// The button that opens a tab: all of its room, and the part drawn
    /// when the pointer is over it.
    pub new_tab: Rect,
    pub new_tab_button: Rect,
    /// Whether tabs show close buttons: not when there is only one.
    pub closable: bool,
    /// In a title bar, the window buttons, each with its slot, and their
    /// style.
    pub buttons: Vec<(Button, Rect)>,
    pub button_style: ButtonStyle,
}

/// What a point of the bar is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    /// The tab at this place among all tabs.
    Tab(usize),
    /// The close button of the tab at this place.
    Close(usize),
    /// The button that opens a tab.
    NewTab,
    /// A window button.
    Window(Button),
    /// The rest of the bar.
    Bar,
}

fn contains([x, y, w, h]: Rect, (px, py): (f64, f64)) -> bool {
    let (px, py) = (px as f32, py as f32);
    px >= x && px < x + w && py >= y && py < y + h
}

impl Layout {
    /// The layout of a bar for `count` tabs across a window of `size`
    /// physical pixels (all of it, padding included), with cells
    /// `cell_height` high, at `scale`. With `buttons`, it is the window's
    /// title bar, at the top.
    #[must_use]
    pub fn new(
        count: usize,
        (width, height): (u32, u32),
        cell_height: u32,
        scale: f64,
        position: TabBarPosition,
        buttons: Option<&Buttons>,
    ) -> Layout {
        let px = |v: f64| (v * scale) as f32;
        let position = if buttons.is_some() {
            TabBarPosition::Top
        } else {
            position
        };
        let bar = bar_height(cell_height, scale).min(height);
        let top = match position {
            TabBarPosition::Top => 0,
            TabBarPosition::Bottom => height - bar,
        };
        let gap = px(GAP).round();
        let card_top = match position {
            TabBarPosition::Top => top as f32 + gap,
            TabBarPosition::Bottom => top as f32,
        };
        let card_height = bar as f32 - gap;
        // The window buttons, from each edge inwards.
        let mut slots = Vec::new();
        let (mut start, mut end) = (0.0, width as f32);
        if let Some(buttons) = buttons {
            let slot = px(buttons.slot()).round();
            let margin = px(buttons.margin()).round();
            if !buttons.left.is_empty() {
                start = margin;
                for &button in &buttons.left {
                    slots.push((button, [start, top as f32, slot, bar as f32]));
                    start += slot;
                }
                start += px(8.0).round();
            }
            if !buttons.right.is_empty() {
                end -= margin;
                for &button in buttons.right.iter().rev() {
                    end -= slot;
                    slots.push((button, [end, top as f32, slot, bar as f32]));
                }
            }
            end -= px(MIN_DRAG_WIDTH);
        }
        let first = start + px(MARGIN).round();
        let room = end - first - px(NEW_TAB_WIDTH);
        let tab_width = (room / count.max(1) as f32)
            .clamp(px(MIN_TAB_WIDTH), px(MAX_TAB_WIDTH))
            .floor();
        let fits = ((room / tab_width).floor().max(0.0) as usize).min(count);
        let tabs: Vec<TabRect> = (0..fits)
            .map(|i| {
                let x = first + i as f32 * tab_width;
                let side = px(CLOSE_SIDE).round();
                let close = [
                    (x + tab_width - px(CLOSE_INSET) - side / 2.0).round(),
                    (card_top + (card_height - side) / 2.0).round(),
                    side,
                    side,
                ];
                TabRect {
                    card: [x, card_top, tab_width, card_height],
                    text: x + px(TEXT_INSET)..close[0] - px(2.0),
                    close,
                }
            })
            .collect();
        let start = first + fits as f32 * tab_width;
        let new_tab = [start, top as f32, px(NEW_TAB_WIDTH), bar as f32];
        let (bw, bh) = (px(30.0).round(), px(28.0).round().min(card_height));
        let new_tab_button = [
            (start + (new_tab[2] - bw) / 2.0).round(),
            (card_top + (card_height - bh) / 2.0).round(),
            bw,
            bh,
        ];
        Layout {
            top,
            height: bar,
            width,
            position,
            radius: px(RADIUS).round().max(1.0),
            line: px(1.0).round().max(1.0),
            scale: scale as f32,
            tabs,
            new_tab,
            new_tab_button,
            closable: count > 1,
            buttons: slots,
            button_style: buttons.map_or(ButtonStyle::Windows, |b| b.style),
        }
    }

    /// What is at `(x, y)`, in physical pixels, if it is in the bar.
    #[must_use]
    pub fn hit(&self, (x, y): (f64, f64)) -> Option<Hit> {
        let (top, bottom) = (f64::from(self.top), f64::from(self.top + self.height));
        if !(top..bottom).contains(&y) || x < 0.0 || x >= f64::from(self.width) {
            return None;
        }
        if let Some(&(button, _)) = self.buttons.iter().find(|(_, r)| contains(*r, (x, y))) {
            return Some(Hit::Window(button));
        }
        for (i, tab) in self.tabs.iter().enumerate() {
            let [cx, _, cw, _] = tab.card;
            // The gap above the cards belongs to them too.
            if (f64::from(cx)..f64::from(cx + cw)).contains(&x) {
                if self.closable && contains(tab.close, (x, y)) {
                    return Some(Hit::Close(i));
                }
                return Some(Hit::Tab(i));
            }
        }
        if contains(self.new_tab, (x, y)) {
            return Some(Hit::NewTab);
        }
        Some(Hit::Bar)
    }

    /// The place a tab dragged to `x` takes among the tabs shown: that of
    /// the tab under it, the first or the last past the ends.
    #[must_use]
    pub fn drop_place(&self, x: f64) -> usize {
        let x = x as f32;
        self.tabs
            .iter()
            .position(|t| x < t.card[0] + t.card[2])
            .unwrap_or(self.tabs.len())
            .min(self.tabs.len().saturating_sub(1))
    }
}

/// A press on a tab in the bar: a click once released, a drag once the
/// pointer moves far enough.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Press {
    /// Where the press started, in physical pixels, and the scale.
    pub x: f64,
    pub scale: f64,
    pub dragging: bool,
}

impl Press {
    /// The pointer moved to `x`: whether that is a drag now.
    pub fn motion(&mut self, x: f64) -> bool {
        if !self.dragging && (x - self.x).abs() >= DRAG_THRESHOLD * self.scale {
            self.dragging = true;
        }
        self.dragging
    }
}

/// What a tab is called: the title the program set, else the name of what
/// runs in it, else a number.
#[must_use]
pub fn label(title: &str, program: Option<&str>, number: usize) -> String {
    let title = title.trim();
    if !title.is_empty() {
        return title.to_owned();
    }
    match program {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ => format!("Tab {}", number + 1),
    }
}

/// `label` cut to `cells` cells, with an ellipsis when it doesn't fit.
#[must_use]
pub fn fit(label: &str, cells: usize) -> String {
    use unicode_width::UnicodeWidthChar;
    let width: usize = label.chars().filter_map(UnicodeWidthChar::width).sum();
    if width <= cells {
        return label.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in label.chars() {
        let w = c.width().unwrap_or(0);
        if used + w + 1 > cells {
            break;
        }
        used += w;
        out.push(c);
    }
    if cells > 0 {
        out.push('…');
    }
    out
}

/// The place of a tab at `from` moved by `by` places among `count`,
/// wrapping around the ends.
#[must_use]
pub fn step(from: usize, by: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    (from as isize + by).rem_euclid(count as isize) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_shows_the_bar_from_two_tabs() {
        assert!(!shown(TabBar::Auto, 1));
        assert!(shown(TabBar::Auto, 2));
        assert!(shown(TabBar::Always, 1));
        assert!(!shown(TabBar::Never, 5));
    }

    #[test]
    fn the_bar_has_room_for_the_text() {
        assert_eq!(bar_height(20, 1.0), 36);
        assert_eq!(bar_height(30, 1.0), 44);
        assert_eq!(bar_height(40, 2.0), 72);
    }

    #[test]
    fn tabs_share_the_width_up_to_a_limit() {
        let l = Layout::new(3, (1000, 400), 20, 1.0, TabBarPosition::Top, None);
        assert_eq!(l.tabs.len(), 3);
        assert_eq!(l.tabs[1].card, [246.0, 6.0, 240.0, 30.0]);
        assert_eq!(l.tabs[1].close, [459.0, 10.0, 22.0, 22.0]);
        assert_eq!(l.tabs[1].text, 258.0..457.0);
        assert_eq!(l.new_tab[0], 726.0);
        assert_eq!((l.top, l.height), (0, 36));
        // 10 tabs share 954 pixels.
        let l = Layout::new(10, (1000, 400), 20, 1.0, TabBarPosition::Bottom, None);
        assert_eq!(l.tabs.len(), 10);
        assert_eq!(l.tabs[0].card, [6.0, 364.0, 95.0, 30.0]);
        assert_eq!(l.top, 364);
    }

    #[test]
    fn tabs_that_do_not_fit_are_left_out() {
        // 254 pixels for tabs of at least 72: 3 fit.
        let l = Layout::new(8, (300, 400), 20, 1.0, TabBarPosition::Top, None);
        assert_eq!(l.tabs.len(), 3);
        assert_eq!(l.new_tab[0], 222.0);
    }

    #[test]
    fn hits() {
        let l = Layout::new(2, (1000, 400), 20, 1.0, TabBarPosition::Top, None);
        assert_eq!(l.hit((10.0, 2.0)), Some(Hit::Tab(0)));
        assert_eq!(l.hit((300.0, 35.0)), Some(Hit::Tab(1)));
        assert_eq!(l.hit((230.0, 20.0)), Some(Hit::Close(0)));
        assert_eq!(l.hit((500.0, 20.0)), Some(Hit::NewTab));
        assert_eq!(l.hit((900.0, 10.0)), Some(Hit::Bar));
        assert_eq!(l.hit((5.0, 36.0)), None);
        // A lone tab has no close button.
        let l = Layout::new(1, (1000, 400), 20, 1.0, TabBarPosition::Bottom, None);
        assert_eq!(l.hit((5.0, 5.0)), None);
        assert_eq!(l.hit((230.0, 380.0)), Some(Hit::Tab(0)));
    }

    #[test]
    fn drops_go_to_the_tab_under_the_pointer() {
        let l = Layout::new(3, (1000, 400), 20, 1.0, TabBarPosition::Top, None);
        assert_eq!(l.drop_place(-50.0), 0);
        assert_eq!(l.drop_place(300.0), 1);
        assert_eq!(l.drop_place(5000.0), 2);
    }

    #[test]
    fn presses_drag_past_the_threshold() {
        let mut press = Press {
            x: 100.0,
            scale: 2.0,
            dragging: false,
        };
        assert!(!press.motion(105.0));
        assert!(press.motion(92.0));
        assert!(press.motion(100.0));
    }

    #[test]
    fn labels_fall_back_to_the_program_then_a_number() {
        assert_eq!(label(" vim notes.md ", Some("vim"), 0), "vim notes.md");
        assert_eq!(label("", Some("htop"), 0), "htop");
        assert_eq!(label("", None, 2), "Tab 3");
    }

    #[test]
    fn long_labels_get_an_ellipsis() {
        assert_eq!(fit("fish", 6), "fish");
        assert_eq!(fit("~/Projects/jotty", 6), "~/Pro…");
        assert_eq!(fit("日本語のタイトル", 6), "日本…");
        assert_eq!(fit("abc", 0), "");
    }

    #[test]
    fn title_bars_hold_the_window_buttons() {
        let breeze = Buttons::from_kwinrc(
            "[org.kde.kdecoration2]\nButtonsOnLeft=\nButtonsOnRight=IAX\nlibrary=org.kde.breeze\n",
        );
        assert_eq!(
            breeze,
            Buttons {
                left: Vec::new(),
                right: vec![Button::Minimize, Button::Maximize, Button::Close],
                style: ButtonStyle::Breeze,
            }
        );
        // The bar goes to the top, whatever the config says.
        let l = Layout::new(
            2,
            (1000, 400),
            20,
            1.0,
            TabBarPosition::Bottom,
            Some(&breeze),
        );
        assert_eq!(l.top, 0);
        // Close is 22 pixels from the right edge's 6-pixel margin.
        assert_eq!(l.buttons[0], (Button::Close, [972.0, 0.0, 22.0, 36.0]));
        assert_eq!(l.hit((980.0, 20.0)), Some(Hit::Window(Button::Close)));
        assert_eq!(l.hit((930.0, 20.0)), Some(Hit::Window(Button::Minimize)));
        // Tabs leave room to move the window by.
        assert_eq!(l.hit((900.0, 20.0)), Some(Hit::Bar));
        let windows = Buttons::from_kwinrc(
            "[org.kde.kdecoration2]\nButtonsOnLeft=X\nButtonsOnRight=\nlibrary=org.kde.kwin.aurorae\n",
        );
        assert_eq!(windows.left, [Button::Close]);
        assert_eq!(windows.style, ButtonStyle::Windows);
        let l = Layout::new(1, (1000, 400), 20, 1.0, TabBarPosition::Top, Some(&windows));
        assert_eq!(l.buttons[0].1, [0.0, 0.0, 46.0, 36.0]);
        assert_eq!(l.tabs[0].card[0], 60.0);
        // KWin's defaults when kwinrc says nothing.
        assert_eq!(Buttons::from_kwinrc("").right.len(), 3);
    }

    #[test]
    fn edges_resize() {
        let size = (800.0, 600.0);
        assert_eq!(edge(size, (2.0, 2.0)), Some(Edge::TopLeft));
        assert_eq!(edge(size, (400.0, 597.0)), Some(Edge::Bottom));
        assert_eq!(edge(size, (797.0, 300.0)), Some(Edge::Right));
        assert_eq!(edge(size, (400.0, 300.0)), None);
    }

    #[test]
    fn steps_wrap_around() {
        assert_eq!(step(0, -1, 3), 2);
        assert_eq!(step(2, 1, 3), 0);
        assert_eq!(step(1, 1, 3), 2);
    }
}
