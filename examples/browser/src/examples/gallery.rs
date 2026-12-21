//! The examples index.
use icedcn::core::border;
use icedcn::theme::container::{Style, card};
use icedcn::widget::glyphs::{Filter, Source};
use icedcn::widget::{
    badge, button, code_block, column, container, glyphs, row, scrollable, separator, space, text,
};
use icedcn::{Center, ContentFit, Element, Fill, Pixels, Shrink, Size, Theme, View, Weight, theme};

use super::Event;
use super::window::Platform;
use crate::{Message, icon};

pub(crate) const GLYPHS: &str =
    "Turn a photo into a grid of characters and adjust the colors, light, and motion.";
pub(crate) const RECEIPTS: &str =
    "Build a multi-screen iced app with shared state, screen transitions and form handling.";
pub(crate) const PLAYGROUND: &str =
    "Edit a Rust program and see its output or errors alongside the code as you type.";

pub(super) fn view<'a>(
    image: &'a Source,
    width: f32,
    platform: Platform,
    header: Element<'a, Message, Theme>,
) -> Element<'a, Message, Theme> {
    let nebula = glyphs(image)
        .content_fit(ContentFit::Cover)
        .filter(Filter {
            exposure: 1.,
            ..Filter::default()
        })
        .lens(true)
        .reduced_motion(platform == Platform::Mobile);
    let glyphs = tile(
        "Glyphs",
        GLYPHS,
        ["Drag and drop", "Shaders", "Animation"],
        cover(nebula, true),
        Event::OpenGlyphs,
        "https://github.com/airstrike/icedcn/blob/master/examples/browser/src/examples/glyphs.rs",
    );
    let receipts = tile(
        "Receipts",
        RECEIPTS,
        ["State", "Navigation", "Forms"],
        cover(receipt(), false),
        Event::OpenReceipts,
        "https://github.com/airstrike/icedcn/blob/master/examples/browser/src/examples/receipts.rs",
    );
    let playground = tile(
        "Playground",
        PLAYGROUND,
        ["Rust", "Code editor", "rawr"],
        cover(editor(), false),
        Event::OpenPlayground,
        "https://github.com/airstrike/icedcn/blob/master/examples/browser/src/examples/playground.rs",
    );
    let tiles: View<'_, Message> = if width >= 1000. {
        row![glyphs, receipts, playground]
            .spacing(24)
            .width(Fill)
            .into()
    } else if width >= 680. {
        column![glyphs, row![receipts, playground].width(Fill).spacing(24)]
            .width(Fill)
            .spacing(24)
            .into()
    } else {
        column![glyphs, receipts, playground]
            .width(Fill)
            .spacing(28)
            .into()
    };

    let heading = text::h1("Examples")
        .size(if width < 680. { 32 } else { 40 })
        .semibold()
        .letter_spacing(-0.045)
        .line_height(1.15);
    let content = column![heading, tiles]
        .spacing(28)
        .width(Fill)
        .max_width(1100.);
    let page = container(content)
        .padding(if width < 680. { 16 } else { 32 })
        .center_x(Fill);
    scrollable::scrollable(column![header, page].width(Fill))
        .keyboard_default(true)
        .height(Fill)
        .width(Fill)
        .into()
}

fn tile<'a>(
    title: &'static str,
    description: &'static str,
    tags: [&'static str; 3],
    preview: View<'a, Message>,
    open: Event,
    source: &'static str,
) -> View<'a, Message> {
    let heading = row![
        text(title).size(20).semibold().letter_spacing(-0.03),
        icon::arrow_up_right().size(16),
    ]
    .align_y(Center)
    .spacing(6);
    let caption = column![
        heading,
        text(description)
            .size(14)
            .line_height(Pixels(21.))
            .style(theme::text::Muted),
    ]
    .spacing(4)
    .width(Fill);
    let tags = row(tags.map(|label| badge(label).style(badge::Secondary)))
        .spacing(6)
        .wrap();
    let open = button(column![preview, caption, tags].spacing(14).width(Fill))
        .anchor()
        .style(button::Ghost)
        .weight(Weight::Normal)
        .map_style(|mut style| {
            if style.background.take().is_some() {
                style.text_color = style.text_color.scale_alpha(0.75);
            }
            style
        })
        .padding(0)
        .width(Fill)
        .height(Shrink)
        .translate(false)
        .on_press(Message::Example(open));
    let source = button![icon::code().size(15), "View source"]
        .anchor()
        .style(button::Ghost)
        .map_style(|mut style| {
            if style.background.is_none() {
                style.text_color = style.text_color.scale_alpha(0.72);
            }
            style
        })
        .size(Size::Sm)
        .padding(0)
        .on_press(Message::OpenUrl(source));
    column![open, source].spacing(8).width(Fill).into()
}

fn cover<'a>(content: impl Into<View<'a, Message>>, dark: bool) -> View<'a, Message> {
    container(content.into())
        .width(Fill)
        .height(248)
        .align_x(Center)
        .align_y(Center)
        .padding(if dark { 8 } else { 12 })
        .style(move |theme: &Theme| Style {
            background: Some(
                if dark {
                    icedcn::Color::BLACK
                } else {
                    theme.muted.base
                }
                .into(),
            ),
            border: border::rounded(14)
                .width(1)
                .color(theme.neutral.foreground.alpha(0.1)),
            ..Style::default()
        })
        .into()
}

fn receipt<'a>() -> View<'a, Message> {
    let item = |name, amount| {
        row![
            text(name).size(13),
            space::horizontal(),
            text(amount).size(13),
        ]
        .width(Fill)
    };
    container(
        column![
            text("Morning coffee").semibold().size(15),
            separator(),
            item("Cappuccino", "$4.50"),
            item("Cold brew", "$5.00"),
            item("Almond croissant", "$4.75"),
            separator(),
            row![
                text("Total").semibold(),
                space::horizontal(),
                text("$14.25").semibold()
            ]
            .width(Fill),
        ]
        .spacing(10)
        .width(Fill),
    )
    .width(Fill.max(254))
    .padding(18)
    .style(card)
    .into()
}

fn editor<'a>() -> View<'a, Message> {
    let code = "struct Planet {\n    name: &'static str,\n    moons: u32,\n    day: f64,\n}";
    container(
        code_block(
            code_block::content(code)
                .language("rust")
                .focusable(false)
                .line_numbers(true),
        )
        .style(code_block::Spec::new(card))
        .header(code_block::header(
            code_block::title("main.rs").icon(icon::file_code()),
        )),
    )
    .width(Fill.max(274))
    .into()
}
