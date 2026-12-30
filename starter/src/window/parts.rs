//! The pieces that all pages are made of. A page never writes them out again: a copy drifts, an import can't.
//! Buttons, fields, menus, tooltips, progress and skeletons are the kit's.

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _, Toggle, ToggleGroup, ToggleVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, ExternalPaths, Hsla, Pixels, Rems, Role, ScrollHandle, SharedString, Stateful, Window, div, px, rems};
use std::time::Duration;

/// One rem at the usual text size of the system. Everything that holds text is measured in it, so it grows with the text.
pub const REM: f32 = 16.;

pub const fn size(pixels: f32) -> Rems {
    rems(pixels / REM)
}

pub const BODY: Rems = size(14.);
pub const SMALL: Rems = size(13.);
pub const TITLE: Rems = size(22.);

/// Corners: of small things inside of others, of what can be clicked, of what holds something, of what floats above a page.
/// The first and the last are the ones that the theme has no name for: `radius` is 6 and `radius_lg` 10.
pub const ROUND_SMALL: Pixels = px(4.);
pub const ROUND_FLOATING: Pixels = px(14.);

pub const SIDEBAR: Rems = size(240.);
/// A sentence and its button have to be seen together, so nothing on a page of settings gets wider.
pub const READABLE: Rems = size(680.);

/// How long something of our own takes; `load_theme` tells the kit the same. Without motion it is nothing, and nothing can move around
/// that.
#[derive(Clone, Copy, Debug)]
pub enum Motion {
    /// Something comes.
    Enter,
    /// Something goes. That interests nobody for long.
    Leave,
}

impl Motion {
    pub fn duration(self, cx: &App) -> Duration {
        if cx.reduce_motion() {
            return Duration::ZERO;
        }
        Duration::from_millis(match self {
            Self::Enter => 200,
            Self::Leave => 120,
        })
    }
}

/// Where a page begins: its name, how much is on it, and at the end what can be done with that. It has the same place and height on
/// every page, so that nothing jumps from one to the next.
pub fn page_head(name: impl Into<SharedString>, about: impl Into<SharedString>, tools: impl IntoElement, cx: &App) -> Div {
    let name = name.into();
    let title = div().id("title").role(Role::Heading).aria_level(1).aria_label(name.clone()).text_size(TITLE).font_semibold();
    // GPUI aligns boxes, not the lines that letters stand on. With these two heights both texts stand on the same one.
    let (title, about) = (title.line_height(size(28.)).child(name), muted(about, cx).line_height(size(20.)));
    let start = h_flex().flex_1().min_w_0().items_end().gap_3().child(title).child(about);
    h_flex().flex_none().min_h(size(32.)).gap_4().child(start).child(tools)
}

/// The group that every page is, for what shows inside of it that something is held over the page.
const PAGE: &str = "page";

/// The space that every page has around it, and between its parts.
pub fn page() -> Div {
    v_flex().group(PAGE).size_full().p_6().gap_4()
}

pub fn heading(text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div().id(text.clone()).role(Role::Heading).aria_level(2).aria_label(text.clone()).font_semibold().child(text)
}

/// What says more about something else.
pub fn muted(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_size(SMALL).text_color(cx.theme().muted_foreground).child(text.into())
}

/// Paths, names of files, codes and commands: what has to be typed exactly. One line that ends in dots if it has to, with the whole
/// text on hover.
pub fn mono(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let text = text.into();
    let whole = text.clone();
    let line = div().id(id.into()).min_w_0().truncate().font_family(cx.theme().mono_font_family.clone()).text_size(SMALL);
    line.tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx)).child(text)
}

/// A state with its color and its sign, so that the color isn't all there is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Good,
    Warning,
    Bad,
    Neutral,
}

impl Tone {
    pub fn color(self, cx: &App) -> Hsla {
        match self {
            Self::Good => cx.theme().success,
            Self::Warning => cx.theme().warning,
            Self::Bad => cx.theme().danger,
            Self::Neutral => cx.theme().muted_foreground,
        }
    }

    fn icon(self) -> Option<IconName> {
        match self {
            Self::Good => Some(IconName::CircleCheck),
            Self::Warning => Some(IconName::TriangleAlert),
            Self::Bad => Some(IconName::CircleX),
            Self::Neutral => None,
        }
    }
}

/// A sentence with the sign of its tone in front.
pub fn note(tone: Tone, text: impl IntoElement, cx: &App) -> Div {
    let sign = |icon| h_flex().h(size(20.)).flex_none().child(Icon::new(icon).small());
    h_flex()
        .items_start()
        .gap_2()
        .text_size(SMALL)
        .line_height(size(20.))
        .text_color(tone.color(cx))
        // As high as a line, so that the sign stands beside the first one.
        .children(tone.icon().map(sign))
        .child(div().min_w_0().child(text))
}

/// What belongs together, like the rows of a list.
pub fn card(cx: &App) -> Div {
    let theme = cx.theme();
    v_flex().w_full().min_w_0().border_1().border_color(theme.border).rounded(theme.radius_lg).bg(theme.group_box)
}

/// Rows below each other with a line between two of them.
pub fn rows(rows: impl IntoIterator<Item = Div>, cx: &App) -> Div {
    let line = cx.theme().border;
    // With an ID each. Two rows that say the same would be one to a screen reader, and debug builds end there.
    let row =
        |(index, row): (usize, Div)| row.id(("row", index)).px_4().py_3().when(index > 0, |this| this.border_t_1().border_color(line));
    card(cx).children(rows.into_iter().enumerate().map(row))
}

/// The large area of an empty page: what goes there, what else there is to know, and the button that does the same.
pub fn drop_zone(what: &'static str, hint: &'static str, button: Button, cx: &App) -> Stateful<Div> {
    let accent = cx.theme().ring;
    let words = v_flex().items_center().gap_1().text_center().child(heading(what)).child(muted(hint, cx).max_w(size(440.)));
    v_flex()
        .id("drop-zone")
        .flex_1()
        .min_h(size(200.))
        .items_center()
        .justify_center()
        .gap_4()
        .p_6()
        .border_1()
        .border_dashed()
        .border_color(cx.theme().input)
        .rounded(cx.theme().radius_lg)
        // The whole page takes files, so the edge shows it wherever they are. Without a group of its own, GPUI wouldn't look at what is
        // held over this.
        .group("drop-zone")
        .group_drag_over::<ExternalPaths>(PAGE, move |style| style.border_color(accent))
        .child(Icon::new(IconName::FolderInput).size(size(24.)).text_color(cx.theme().muted_foreground))
        .child(words)
        .child(button)
}

/// A button that only shows an icon. Its name is in the tooltip, and a screen reader says it.
pub fn icon_button(id: impl Into<ElementId>, icon: IconName, label: impl Into<SharedString>) -> Button {
    let label = label.into();
    Button::new(id).ghost().small().icon(icon).accessibility_label(label.clone()).tooltip(label)
}

/// How red the ground of a button that takes something away gets under the pointer, and while it is pressed.
const RED: [f32; 2] = [0.1, 0.14];

/// Red, but quiet: for what takes something away. The word on it says what happens, the color only helps. Filled red, the
/// `danger` of the kit, is for the main button of a dialog about something that nobody can take back.
pub fn removing(button: Button, cx: &App) -> Button {
    let red = cx.theme().danger;
    button.custom(ButtonCustomVariant::new(cx).foreground(red).hover(red.opacity(RED[0])).active(red.opacity(RED[1])))
}

/// What lies behind something that is chosen. The kit's `accent` is what lies under the pointer, see `load_theme`.
pub fn chosen_ground(cx: &App) -> Hsla {
    cx.theme().sidebar_accent
}

/// One of a few values, all in sight. Four at most, more go into a select.
pub fn segments(
    id: &'static str,
    label: &'static str,
    options: impl IntoIterator<Item = &'static str>,
    chosen: usize,
    choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> ToggleGroup {
    let toggle = |(index, option)| {
        let is_chosen = index == chosen;
        Toggle::new((id, index)).label(option).checked(is_chosen).when(is_chosen, |this| this.bg(chosen_ground(cx)))
    };
    ToggleGroup::new(id)
        .segmented()
        .single()
        .outline()
        .accessibility_label(label)
        .children(options.into_iter().enumerate().map(toggle))
        // A click on the chosen one would leave none, but a value stays chosen.
        .on_click(move |states, window, cx| {
            states.iter().enumerate().filter(|(index, is_on)| **is_on && *index != chosen).for_each(|(index, _)| choose(index, window, cx));
        })
}

/// A piece of the shape that something has while it loads.
pub fn bar(width: f32, height: f32) -> Skeleton {
    Skeleton::new().w(size(width)).max_w_full().h(size(height)).rounded(ROUND_SMALL)
}

/// An area that scrolls, with its bar beside it.
pub fn scrolled(id: impl Into<ElementId>, scroll: &ScrollHandle, content: impl IntoElement) -> Div {
    let area = div().id(id.into()).size_full().overflow_y_scroll().track_scroll(scroll).child(content);
    div().relative().flex_1().w_full().min_h_0().child(area).vertical_scrollbar(scroll)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Appearance, Motion as Moves};
    use crate::window::{apply_appearance, apply_motion, load_theme};
    use gpui_kit::{Rgba, TestAppContext};

    /// WCAG 2.1 AA: for text, and for what isn't text but says something.
    const TEXT: f32 = 4.5;
    const SHAPE: f32 = 3.;

    fn contrast(front: Hsla, ground: Hsla) -> f32 {
        let light = |color: Hsla| {
            let part = |value: f32| if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) };
            let Rgba { r, g, b, .. } = color.into();
            0.2126 * part(r) + 0.7152 * part(g) + 0.0722 * part(b) + 0.05
        };
        let (front, ground) = (light(front), light(ground));
        front.max(ground) / front.min(ground)
    }

    /// Whatever is drawn on something else, as the kit reads it from the theme. A new pair belongs in here.
    #[gpui_kit::test]
    fn everything_can_be_read_in_light_and_dark(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            load_theme(cx);
            for appearance in [Appearance::Light, Appearance::Dark] {
                apply_appearance(appearance, cx);
                let t = cx.theme();
                let mut pairs = Vec::new();
                for (name, ground) in [
                    ("page", t.background),
                    ("frame", t.sidebar),
                    ("card", t.group_box),
                    ("popover", t.popover),
                    ("muted", t.muted),
                    ("what is under the pointer", t.accent),
                    ("chosen", chosen_ground(cx)),
                ] {
                    pairs.push((format!("text on {name}"), t.foreground, ground, TEXT));
                    pairs.push((format!("quiet text on {name}"), t.muted_foreground, ground, TEXT));
                    pairs.push((format!("ring on {name}"), t.ring, ground, SHAPE));
                }
                for (name, ground) in
                    [("page", t.background), ("frame", t.sidebar), ("card", t.group_box), ("popover", t.popover), ("muted", t.muted)]
                {
                    pairs.push((format!("link on {name}"), t.link, ground, TEXT));
                    for tone in [Tone::Good, Tone::Warning, Tone::Bad] {
                        pairs.push((format!("{tone:?} on {name}"), tone.color(cx), ground, TEXT));
                    }
                    for part in RED {
                        pairs.push((format!("removing on {name}, {part}"), t.danger, ground.blend(t.danger.opacity(part)), TEXT));
                    }
                }
                for (name, front, grounds) in [
                    ("primary", t.primary_foreground, [t.primary, t.primary_hover, t.primary_active]),
                    ("secondary", t.secondary_foreground, [t.secondary, t.secondary_hover, t.secondary_active]),
                    ("danger", t.button_danger_foreground, [t.button_danger, t.button_danger_hover, t.button_danger_active]),
                ] {
                    pairs.extend(grounds.map(|ground| (format!("the button {name}"), front, ground, TEXT)));
                }
                let pale = pairs.into_iter().filter(|(_, front, ground, least)| contrast(*front, *ground) < *least);
                let pale: Vec<_> = pale.map(|(name, front, ground, _)| format!("{name}: {:.2}", contrast(front, ground))).collect();
                assert!(pale.is_empty(), "{appearance:?}: {pale:#?}");
            }
        });
    }

    #[gpui_kit::test]
    fn nothing_moves_if_nothing_should(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            apply_motion(Moves::On, cx);
            let motions = [Motion::Enter, Motion::Leave];
            assert!(motions.iter().all(|motion| (100..=250).contains(&motion.duration(cx).as_millis())));
            apply_motion(Moves::Off, cx);
            assert!(motions.iter().all(|motion| motion.duration(cx).is_zero()));
        });
    }
}
