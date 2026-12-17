//! Prepare the demo in a headless window so overlays, focus and timers work as in the browser.
use std::io;

use ::image::{RgbaImage, imageops};
use iced::Widget;
use iced::advanced::renderer::{self, Headless};
use iced::advanced::shell;
use iced::advanced::widget::{
    Id, Operation,
    operation::{Text, TextInput},
};
use iced::alignment::{Horizontal::Right, Vertical::Bottom};
use iced::keyboard::{
    self,
    key::{NativeCode, Physical},
};
use iced::mouse::{self, Button, Cursor};
use iced::padding;
use iced::time::{Duration, Instant};
use iced::widget::{image, themer};
use iced::{Center, ContentFit, Element, Event, Fill, Point, Rectangle, Renderer, Size, window};
use iced_runtime::{UserInterface, user_interface};
use icedcn::Theme;
use icedcn::core::{Radius, border};
use icedcn::theme::container::Style;
use icedcn::widget::calendar::{Selection, today};
use icedcn::widget::{
    aspect_ratio, avatar, bubble, code_block, column, container, date_picker, field, input, marker,
    message, progress, resizable, row, select, space, text, toast, toaster, trace,
};

use crate::{Message, icon, page};

pub(super) fn view<'a>(
    page: &'a dyn page::Page,
    slug: &str,
    theme: &Theme,
) -> Element<'a, Message, Theme> {
    let id = match slug {
        "glyphs" => return page.preview("demo"),
        "toggle" => return row![page.preview("demo"), page.preview("demo")].spacing(20).into(),
        "carousel" | "spinner" => "size",
        "checkbox" => "checked-state",
        "bubble" => return column![
            bubble("It's 4:55 PM. On a Friday.").style(bubble::Muted),
            bubble("It's a one-line change.").align(Right),
            bubble("Alright, let me take a look.").style(bubble::Muted).reactions("👍", Right, Bottom),
        ].width(Fill).spacing(16).into(),
        "message" => {
            let photo = image::Handle::from_bytes(include_bytes!("../../../../assets/avatars/02.png").as_slice());
            return message(bubble("Alright, let me take a look.").style(bubble::Muted).reactions("👍", Right, Bottom))
                .avatar(avatar(photo)).header("Oliver").into();
        }
        "message-scroller" => "previous-context",
        "marker" => return column![
            marker("Switched to a new branch").icon(icon::git_branch()),
            marker("Explored 4 files").icon(icon::search()),
        ].spacing(18).into(),
        "progress" => return column![
            row![text::label("Upload progress"), space::horizontal(), text::label("66%")].width(Fill),
            progress(66.).width(Fill),
        ].width(320).spacing(10).into(),
        "field" => return field(input("Max Leiter").width(Fill))
            .label("Username")
            .description("Choose a unique username for your account.")
            .width(320).into(),
        "resizable" => {
            let panel = |name, color: icedcn::Color, radius: Radius| {
                container(text(name).semibold().size(16))
                    .center(Fill)
                    .style(move |_: &Theme| Style {
                        background: Some(color.into()),
                        border: border::rounded(radius),
                        ..Style::default()
                    })
            };
            let mut design = theme.design().clone();
            design.neutral.border = theme.neutral.foreground.alpha(0.72);
            let left = panel("Sidebar", theme.muted.base, border::left(8));
            let right = panel("Content", theme.card.base, border::right(8));
            let panes = resizable(
                container(left).center(Fill).padding(padding::right(2)),
                container(right).center(Fill).padding(padding::left(2)),
            )
                .default_value(0.34)
                .with_handle()
                .width(348)
                .height(126);
            let panes: Element<'_, Message, Theme> = panes.into();
            return themer(Some(Theme::new(design)), panes).boxed();
        }
        "table" => "footer",
        "trace" => return trace::disclosure(
            || trace::line("Ran rustc --version").icon(icon::terminal().size(16)).status(trace::Status::Complete),
            || code_block("$ rustc --version\nrustc 1.89.0").size(icedcn::Size::Sm),
        ).default_open(true).into(),
        "date-picker" => return date_picker().default_value(Selection::single(today())).close_on_select(false).into(),
        "select" => return select([select::group([
            select::label("Fruits"),
            select::item("apple", "Apple"),
            select::item("banana", "Banana"),
            select::item("blueberry", "Blueberry"),
            select::item("grapes", "Grapes"),
            select::item("pineapple", "Pineapple"),
        ])]).default_value("banana").width(192).into(),
        "aspect-ratio" => {
            let photo = image::Handle::from_bytes(include_bytes!("../../../../assets/artwork/ornella-binni.jpg").as_slice());
            let frame = |ratio, width| aspect_ratio(
                image(photo.clone()).width(Fill).height(Fill).content_fit(ContentFit::Cover).border_radius(10),
                ratio,
            ).max_width(width);
            return row![frame(16. / 9., 320), frame(1., 180)].spacing(16).align_y(Center).into();
        }
        "code-block" => {
            let source = "fn view() -> View<'static> {\n    button(\"Save\").on_press(Message::Save).into()\n}";
            return code_block(code_block::content(source).language("rust").line_numbers(true))
                .header(code_block::header(code_block::title("src/view.rs").icon(icon::file_code()))
                    .actions(code_block::actions(code_block::copy_button(source))))
                .into();
        }
        "typography" => return column![
            text::h1("The Joke Tax"),
            text("Once upon a time, in a far-off land, there was a very lazy king who spent all day lounging on his throne."),
            text::blockquote("After all, everyone enjoys a good joke."),
        ].spacing(20).into(),
        _ => "demo",
    };
    page.themed_preview(id, theme)
}

fn viewport(slug: &str) -> Size {
    let (width, height) = match slug {
        "dialog" => (540, 445),
        "alert-dialog" => (544, 296),
        "drawer" => (386, 616),
        "sheet" => (478, 486),
        "hover-card" => (400, 400),
        "aspect-ratio" | "carousel" | "code-block" => (600, 320),
        "navigation-menu" => (600, 460),
        "data-table" | "table" => (680, 520),
        "message-scroller" => (470, 538),
        "context-menu" => (656, 500),
        "sidebar" => (840, 454),
        "trace" => (300, 240),
        "resizable" => (390, 180),
        "combobox" | "field" | "progress" | "message" => (380, 225),
        "bubble" => (325, 210),
        "marker" => (268, 180),
        "tooltip" => (250, 180),
        "native-select" | "avatar" | "button" | "badge" | "checkbox" | "switch" | "slider"
        | "toggle" | "toggle-group" | "spinner" | "radio-group" | "label" => (450, 180),
        _ => (480, 560),
    };
    Size::new(width as f32, height as f32)
}

fn interaction(slug: &str, size: Size) -> (Vec<(Event, Cursor)>, Cursor) {
    let mut events = Vec::new();
    let mut send = |event, cursor| events.push((event, cursor));
    let now = Instant::now();
    let redraw = |ms| {
        Event::Window(window::Event::RedrawRequested(
            now + Duration::from_millis(ms),
        ))
    };
    send(redraw(0), Cursor::Unavailable);
    let center = Point::new(size.width / 2., size.height / 2.);
    let position = match slug {
        "navigation-menu" => Point::new(195., 28.),
        "toggle" => Point::new(center.x + 60., center.y),
        "toggle-group" => Point::new(center.x - 34., center.y),
        "scroll-area" => Point::new(center.x + 65., center.y),
        "message-scroller" => Point::new(center.x, center.y - 40.),
        "context-menu" => Point::new(404., 192.),
        "data-table" => Point::new(36., 132.),
        "questionnaire" => Point::new(center.x, 130.),
        "date-picker" | "popover" | "select" | "combobox" | "dropdown-menu" | "toast" => {
            Point::new(center.x, 28.)
        }
        _ => center,
    };
    let mut cursor = Cursor::Available(position);
    let moved = |position| Event::Mouse(mouse::Event::CursorMoved { position });
    send(redraw(1), Cursor::Unavailable);
    send(moved(position), cursor);
    match slug {
        "tooltip" | "hover-card" | "navigation-menu" => {}
        "scroll-area" | "message-scroller" => {
            let delta = mouse::ScrollDelta::Pixels {
                x: 0.,
                y: if slug == "scroll-area" { -214. } else { 110. },
            };
            send(Event::Mouse(mouse::Event::WheelScrolled { delta }), cursor);
        }
        "dialog" | "alert-dialog" | "drawer" | "sheet" | "context-menu" | "popover"
        | "dropdown-menu" | "toast" | "select" | "date-picker" | "combobox" | "toggle"
        | "toggle-group" | "data-table" | "questionnaire" => {
            let button = if slug == "context-menu" {
                Button::Right
            } else {
                Button::Left
            };
            send(Event::Mouse(mouse::Event::ButtonPressed(button)), cursor);
            send(Event::Mouse(mouse::Event::ButtonReleased(button)), cursor);
            if slug == "combobox" {
                for letter in ["i", "c"] {
                    let key = keyboard::Key::Character(letter.into());
                    send(
                        Event::Keyboard(keyboard::Event::KeyPressed {
                            modified_key: key.clone(),
                            key,
                            physical_key: Physical::Unidentified(NativeCode::Unidentified),
                            location: keyboard::Location::Standard,
                            modifiers: keyboard::Modifiers::default(),
                            repeat: false,
                            text: Some(letter.into()),
                        }),
                        cursor,
                    );
                }
            }
            cursor = Cursor::Unavailable;
        }
        _ => cursor = Cursor::Unavailable,
    }
    // Advance transitions and charts using the frame clock.
    if slug == "scroll-area" {
        send(redraw(32), cursor);
        return (events, cursor);
    }
    for ms in [16, 250, 600, 960, 1300] {
        send(redraw(ms), cursor);
    }
    (events, cursor)
}

// Clear text ranges without changing keyboard focus or the selected menu item.
struct CollapseSelection;

impl Operation for CollapseSelection {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn text_input(&mut self, _: Option<&Id>, _: Rectangle, input: &mut dyn TextInput) {
        input.move_cursor_to_end();
    }

    fn text(&mut self, _: Option<&Id>, _: Rectangle, text: &mut dyn Text) {
        text.deselect();
    }
}

pub(super) fn capture(
    renderer: &mut Renderer,
    theme: &Theme,
    demo: Element<'_, Message, Theme>,
    slug: &str,
) -> io::Result<(RgbaImage, f32)> {
    let size = viewport(slug);
    let content = container(demo).center_x(Fill).padding(12);
    let root: Element<'_, Message, Theme> = match slug {
        "toast" => toaster(content.height(Fill))
            .position(toast::Position::BottomCenter)
            .into(),
        "date-picker" | "popover" | "select" | "combobox" | "dropdown-menu" | "data-table"
        | "navigation-menu" | "questionnaire" => content.height(Fill).into(),
        _ => content.center_y(Fill).into(),
    };
    let mut ui = UserInterface::build(root, size, Default::default(), renderer);
    let mut bus = shell::Bus::new();
    let (events, cursor) = interaction(slug, size);
    for (event, pointer) in events {
        let moved = matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }));
        let (state, _) = ui.update(
            &window::Headless,
            &shell::Waker::noop(),
            &[event],
            pointer,
            renderer,
            &mut bus,
        );
        if matches!(state, user_interface::State::Outdated) {
            ui = ui.relayout(size, renderer);
        }
        // Anchored measures pointer dwell with Instant::elapsed(), independently of redraw timestamps.
        if moved {
            match slug {
                "hover-card" => std::thread::sleep(Duration::from_millis(12)),
                "navigation-menu" => std::thread::sleep(Duration::from_millis(185)),
                _ => {}
            }
        }
    }
    ui.operate(renderer, &mut CollapseSelection);
    ui.draw(
        renderer,
        theme,
        &renderer::Style {
            text_color: theme.neutral.foreground.into(),
        },
        cursor,
    );

    // Physical pixel scale also scales the radii of tracks, thumbs and radio indicators.
    let scale = pixel_scale(slug, size);
    let width = (size.width * scale) as u32;
    let height = (size.height * scale) as u32;
    let pixels = renderer.screenshot(
        Size::new(width, height),
        scale,
        if matches!(slug, "dialog" | "alert-dialog" | "drawer" | "sheet") {
            iced::color!(0x242424)
        } else {
            theme.neutral.base.into()
        },
    );
    let frame = RgbaImage::from_raw(width, height, pixels)
        .ok_or_else(|| io::Error::other("invalid preview dimensions"))?;
    if slug == "sheet" {
        // The edge of the window distinguishes a sheet from a centered dialog.
        return Ok((frame, scale));
    }
    let margin = match slug {
        "dialog" | "alert-dialog" => 24.,
        "drawer" => 40.,
        _ => 0.,
    };
    // Omit the toast trigger and stop the data table after three rows.
    let start = if slug == "toast" {
        (70. * scale) as u32
    } else {
        0
    };
    let end = if slug == "data-table" {
        (240. * scale) as u32
    } else {
        height
    };
    let content = trim(&frame, start, end, (margin * scale) as u32)
        .ok_or_else(|| io::Error::other(format!("no visible demo in {slug}")))?;
    Ok((content, scale))
}

fn pixel_scale(slug: &str, size: Size) -> f32 {
    match slug {
        "button" | "toggle" | "toggle-group" | "spinner" | "native-select" | "combobox"
        | "label" | "badge" | "switch" | "checkbox" | "tooltip" => 5.,
        "field" | "progress" | "bubble" | "message" => 4.,
        _ if size.height <= 180. => 4.,
        _ => 2.,
    }
}

// Measure the visible bounds including overlays, which can extend beyond the trigger's layout.
fn trim(frame: &RgbaImage, start: u32, end: u32, margin: u32) -> Option<RgbaImage> {
    let (width, height) = frame.dimensions();
    let background = frame.get_pixel(0, 0);
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for (x, y, pixel) in frame.enumerate_pixels() {
        if (start..end).contains(&y) && (0..3).any(|i| pixel[i].abs_diff(background[i]) > 3) {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if right <= left || bottom <= top {
        return None;
    }
    let x = left.saturating_sub(margin);
    let y = top.saturating_sub(margin);
    let w = (right + margin).min(width) - x;
    let h = (bottom + margin).min(height) - y;
    Some(imageops::crop_imm(frame, x, y, w, h).to_image())
}
