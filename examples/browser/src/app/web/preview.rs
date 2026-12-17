//! Static share cards drawn by iced without a display or a GPU.
mod scene;

use std::borrow::Cow;
use std::path::Path;
use std::{fs, io};

use iced::advanced::graphics::text::font_system;
use iced::advanced::image::{Handle, Image, Renderer as _};
use iced::advanced::layout::Limits;
use iced::advanced::renderer::{self, Headless, Renderer as _};
use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Widget};
use iced::futures::executor::block_on;
use iced::widget::svg;
use iced::{Bottom, Center, Degrees, Element, Fill, Rectangle, Renderer, Size, gradient, mouse};
use icedcn::Theme;
use icedcn::widget::{column, container, row, text};

use super::App;
use crate::app::route::Route;
use crate::examples::{glyphs, playground, receipts};
use crate::{Message, font, icon};

const PIXELS: Size<u32> = Size::new(1200, 630);
const CARD: Size = Size::new(PIXELS.width as f32, PIXELS.height as f32);
const TITLE_SIZE: f32 = 134.;

fn renderer() -> io::Result<Renderer> {
    font::use_geist_mono();
    {
        let mut fonts = font_system()
            .write()
            .map_err(|_| io::Error::other("font system unavailable"))?;
        for bytes in [
            icon::FONT,
            palette::icon::FONT,
            font::GEIST_MONO,
            include_bytes!("../../../fonts/Geist.ttf"),
        ] {
            fonts.load_font(Cow::Borrowed(bytes));
        }
    }
    let settings = renderer::Settings {
        font: font::BODY.into(),
        text_size: 14.into(),
        ..Default::default()
    };
    block_on(Renderer::new(settings, Some("software")))
        .ok_or_else(|| io::Error::other("share cards require the software renderer"))
}

pub(super) fn write(app: &mut App, directory: &Path) -> io::Result<()> {
    let titles = directory.join("titles");
    fs::create_dir_all(&titles)?;
    let mut renderer = renderer()?;
    let theme = Theme::dark();
    for route in app.routes.routes() {
        let name = route.path.trim_start_matches('/').replace('/', "-");
        let pixels = match route.destination {
            Route::Glyphs => example(
                &mut renderer,
                &theme,
                glyphs::State::default().view(CARD.width),
                1.,
            ),
            Route::Playground => {
                let width = 800.;
                let playground = playground::State::sample();
                example(
                    &mut renderer,
                    &theme,
                    playground.view(width),
                    CARD.width / width,
                )
            }
            Route::Receipts => {
                example(&mut renderer, &theme, receipts::State::sample().view(), 1.2)
            }
            Route::Page(index) if route.path.starts_with("/components/") => {
                let slug = route.path.trim_start_matches("/components/");
                let page = &mut app.pages[index];
                page.window_width(1440.);
                let _ = page.on_visible();
                let demo = scene::view(page.as_ref(), slug, &theme);
                poster(&mut renderer, &theme, page.meta().title, demo, slug)?
            }
            Route::Page(_) | Route::Create => {
                // Only the heading goes into the illustrated, light card template.
                let size = Size::new(672, 160);
                let pixels = guide_title(&mut renderer, route.name, size);
                save(&titles, &name, &pixels, size)?;
                continue;
            }
            _ => continue,
        };
        save(directory, &name, &pixels, PIXELS)?;
    }
    let home = home(&mut renderer, &theme, app)?;
    save(directory, "index", &home, PIXELS)?;
    let examples = examples(&mut renderer, &theme, directory)?;
    save(directory, "examples", &examples, PIXELS)?;
    renderer.reset(Rectangle::with_size(CARD));
    let _title = draw(
        &mut renderer,
        &theme,
        caption("404\nPage not found", 132.),
        CARD,
    );
    let missing = renderer.screenshot(PIXELS, 1., theme.neutral.base.into());
    save(directory, "404", &missing, PIXELS)
}

fn save(directory: &Path, name: &str, pixels: &[u8], size: Size<u32>) -> io::Result<()> {
    image::save_buffer(
        directory.join(format!("{name}.png")),
        pixels,
        size.width,
        size.height,
        image::ColorType::Rgba8,
    )
    .map_err(io::Error::other)
}

fn home(renderer: &mut Renderer, theme: &Theme, app: &App) -> io::Result<Vec<u8>> {
    let mut items = Vec::new();
    for (slug, x, y, width) in [
        ("avatar", 62., 70., 510.),
        ("button", 62., 180., 252.),
        ("calendar", 671., 47., 453.),
    ] {
        let route = format!("/components/{slug}");
        let index = app
            .routes
            .routes()
            .find_map(|item| match item.destination {
                Route::Page(index) if item.path == route => Some(index),
                _ => None,
            })
            .ok_or_else(|| io::Error::other(format!("missing {slug} demo")))?;
        let demo = scene::view(app.pages[index].as_ref(), slug, theme);
        let (frame, _) = scene::capture(renderer, theme, demo, slug)?;
        let (w, h) = frame.dimensions();
        let height = width * h as f32 / w as f32;
        items.push((
            Handle::from_rgba(w, h, frame.into_raw()),
            Rectangle {
                x,
                y,
                width,
                height,
            },
        ));
    }
    renderer.reset(Rectangle::with_size(CARD));
    for (handle, area) in items {
        renderer.draw_image(Image::new(handle), area, area);
    }
    let _title = draw(renderer, theme, caption("Components\nfor iced.", 94.), CARD);
    Ok(renderer.screenshot(PIXELS, 1., theme.neutral.base.into()))
}

fn examples(renderer: &mut Renderer, theme: &Theme, directory: &Path) -> io::Result<Vec<u8>> {
    renderer.reset(Rectangle::with_size(CARD));
    for (slug, x, y, width) in [
        ("glyphs", 48., 44., 660.),
        ("receipts", 736., 72., 420.),
        ("playground", 736., 320., 420.),
    ] {
        let png = fs::read(directory.join(format!("examples-{slug}.png")))?;
        let area = Rectangle {
            x,
            y,
            width,
            height: width * CARD.height / CARD.width,
        };
        let mut screenshot = Image::new(Handle::from_bytes(png));
        screenshot.border_radius = 12.into();
        renderer.draw_image(screenshot, area, area);
    }
    let _title = draw(renderer, theme, caption("Examples", 100.), CARD);
    Ok(renderer.screenshot(PIXELS, 1., theme.neutral.base.into()))
}

fn example<Message>(
    renderer: &mut Renderer,
    theme: &Theme,
    view: Element<'_, Message, Theme>,
    scale: f32,
) -> Vec<u8> {
    let bounds = CARD / scale;
    renderer.reset(Rectangle::with_size(bounds));
    let _content = draw(renderer, theme, view, bounds);
    renderer.screenshot(PIXELS, scale, theme.neutral.base.into())
}

fn poster(
    renderer: &mut Renderer,
    theme: &Theme,
    title: &str,
    demo: Element<'_, Message, Theme>,
    slug: &str,
) -> io::Result<Vec<u8>> {
    let bounds = Rectangle::with_size(CARD);
    let (image, area, span) = if slug == "glyphs" {
        let pixels = example(renderer, theme, demo, 2.5);
        (
            Handle::from_rgba(PIXELS.width, PIXELS.height, pixels),
            bounds,
            1068.,
        )
    } else {
        let (frame, density) = scene::capture(renderer, theme, demo, slug)?;
        let (w, h) = frame.dimensions();
        let (x, y, width, height, span) = if matches!(
            slug,
            "dialog" | "drawer" | "sheet" | "trace" | "message" | "bubble" | "empty"
        ) {
            (540., 48., 610., 534., 436.)
        } else if w > 2 * h {
            (60., 40., 1080., 304., 1068.)
        } else {
            (640., 44., 510., 542., 539.)
        };
        let max_zoom = match slug {
            "toggle" => 3.75,
            "button" | "toggle-group" | "spinner" | "native-select" => 4.75,
            "marker" | "combobox" | "switch" => 4.25,
            _ => 5.,
        };
        let scale = (width / w as f32)
            .min(height / h as f32)
            .min(max_zoom / density);
        let area = Rectangle {
            x: x + (width - scale * w as f32) / 2.,
            y: y + (height - scale * h as f32) / 2.,
            width: scale * w as f32,
            height: scale * h as f32,
        };
        (Handle::from_rgba(w, h, frame.into_raw()), area, span)
    };
    renderer.reset(bounds);
    let mut demo = Image::new(image);
    if matches!(slug, "drawer" | "dialog" | "sheet" | "alert-dialog") {
        demo.border_radius = 18.into();
    }
    renderer.draw_image(demo, area, area);
    renderer.start_layer(bounds);
    if slug == "glyphs" {
        let shade = gradient::Linear::new(Degrees(15.))
            .add_stop(0.09, iced::color!(0x090909))
            .add_stop(0.22, iced::color!(0x090909, 0.9))
            .add_stop(0.51, iced::color!(0x090909, 0.));
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                ..Default::default()
            },
            shade,
        );
    }
    let font_size = title_size(renderer, title, span);
    let _title = draw(renderer, theme, caption(title, font_size), CARD);
    renderer.end_layer();
    Ok(renderer.screenshot(PIXELS, 1., theme.neutral.base.into()))
}

fn guide_title(renderer: &mut Renderer, title: &str, pixels: Size<u32>) -> Vec<u8> {
    let size = Size::new(pixels.width as f32, pixels.height as f32);
    renderer.reset(Rectangle::with_size(size));
    let font_size = title_size(renderer, title, 650.);
    let label = container(headline(title, font_size)).center_y(Fill);
    let _title = draw::<Message>(renderer, &Theme::light(), label.into(), size);
    renderer.screenshot(pixels, 1., iced::color!(0xfafafa))
}

fn title_size(renderer: &Renderer, title: &str, span: f32) -> f32 {
    let mut label: Element<'_, Message, Theme> = headline(title, TITLE_SIZE).into();
    let mut metrics = Tree::empty();
    metrics.diff(&mut label);
    label.layout(
        &mut metrics,
        renderer,
        &Limits::new(Size::ZERO, Size::new(3100., 350.)),
    );
    TITLE_SIZE * (span / metrics.size.width.max(1.)).min(1.)
}

// Keep the tree alive through screenshot(). iced records weak references to paragraphs and editors.
fn draw<Message>(
    renderer: &mut Renderer,
    theme: &Theme,
    mut view: Element<'_, Message, Theme>,
    size: Size,
) -> Tree {
    let mut tree = Tree::empty();
    tree.diff(&mut view);
    view.layout(&mut tree, renderer, &Limits::new(Size::ZERO, size));
    let style = renderer::Style {
        text_color: theme.neutral.foreground.into(),
    };
    view.draw(
        &tree,
        renderer,
        theme,
        &style,
        Layout::new(tree.size),
        mouse::Cursor::Unavailable,
        &Rectangle::with_size(size),
    );
    tree
}

fn headline(title: &str, size: f32) -> text::Text<'_> {
    text(title)
        .size(size)
        .semibold()
        .line_height(1.05)
        .letter_spacing(-0.052)
}

fn caption(title: &str, font_size: f32) -> Element<'_, Message, Theme> {
    let mark = svg::Handle::from_memory(include_bytes!("../../../../../assets/logo.svg"));
    container(
        column![
            row![
                svg(mark).width(54).height(54),
                text("icedcn").size(38).semibold().letter_spacing(-0.04)
            ]
            .spacing(12)
            .align_y(Center),
            headline(title, font_size),
        ]
        .spacing(8),
    )
    .width(Fill)
    .height(Fill)
    .align_y(Bottom)
    .padding([54, 62])
    .into()
}
