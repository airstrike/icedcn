use std::collections::HashSet;
use std::time::Instant;

use super::route::Route;
use browser_routing::Route as _;
use iced::advanced::widget::operation::{Animation, scrollable};
use iced::widget::Space;
use iced::widget::scrollable::AbsoluteOffset;
use iced::{Event, window};
use iced_test::core::Settings;
use iced_test::simulator::Simulator;
use icedcn::widget::Widget;

use super::not_found;
use crate::{Browser, Message, examples};

#[test]
fn every_registered_page_has_a_unique_round_trip_path() {
    let (browser, _) = Browser::new();
    let app = browser.app;
    let mut paths = HashSet::new();
    for definition in app.routes.routes() {
        let path = definition.path();
        assert!(paths.insert(path), "duplicate route: {path}");
        assert_eq!(Route::parse(path, &app.routes), definition.destination);
    }
}

#[test]
fn history_restores_components_guides_gallery_and_receipts() {
    let (browser, _) = Browser::new();
    let mut app = browser.app;
    let _ = app.update(Message::Example(examples::Event::OpenReceipts));
    assert_eq!(app.route(), Route::Receipts);
    let _ = app.update(Message::Example(examples::Event::Gallery));
    assert_eq!(app.route(), Route::Examples);
    let _ = app.update(Message::History("/examples/receipts".into()));
    assert_eq!(app.route(), Route::Receipts);
    let _ = app.update(Message::History("/examples/".into()));
    assert_eq!(app.route(), Route::Examples);
    let _ = app.update(Message::GoTo("/examples/glyphs"));
    assert_eq!(app.route(), Route::Glyphs);
    let _ = app.update(Message::History("/components/glyphs".into()));
    assert!(matches!(app.route(), Route::Page(_)));
    let _ = app.update(Message::History("/examples/glyphs".into()));
    assert_eq!(app.route(), Route::Glyphs);
    let _ = app.update(Message::History("/docs/installation".into()));
    assert_eq!(app.title(), "Installation — icedcn");
    let _ = app.update(Message::History("/components/button".into()));
    assert_eq!(app.title(), "Button — icedcn");
    let selected = app.route();
    let _ = app.update(Message::SelectPage(app.current_page));
    assert_eq!(app.route(), selected);
}

#[test]
fn not_found_survives_history_and_recovers_through_each_destination() {
    let (browser, _) = Browser::new();
    let mut app = browser.app;
    for path in [
        "/bad-route",
        "/components/missing/",
        "/docs/missing",
        "/examples/receipts/extra",
    ] {
        for (destination, title) in [
            ("/", "Home — icedcn"),
            ("/create", "Create — icedcn"),
            ("/docs/components", "Components — icedcn"),
            ("/examples", "Examples — icedcn"),
        ] {
            let _ = app.update(Message::History(path.into()));
            assert_eq!(app.route(), Route::NotFound(path.into()));
            assert_eq!(app.title(), "Page not found — icedcn");
            let _ = app.update(Message::ToggleTheme);
            let _ = app.update(Message::Search(true));
            let _ = app.update(Message::Search(false));
            assert_eq!(app.route(), Route::NotFound(path.into()));
            assert_eq!(app.route().path(&app.routes), Some(path));
            let _ = app.update(Message::GoTo(destination));
            assert_eq!(app.title(), title);
            assert!(!matches!(app.route(), Route::NotFound(_)));
            let _ = app.update(Message::History(path.into()));
            assert_eq!(app.route(), Route::NotFound(path.into()));
        }
    }
}

#[test]
fn not_found_displays_the_path_as_text_and_offers_working_recovery_buttons() {
    let path = "/<script>alert(1)</script>";
    for (label, destination) in [
        ("Home", "/"),
        ("Components", "/docs/components"),
        ("Examples", "/examples"),
    ] {
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(375., 700.),
            not_found::view(path),
        );
        ui.find("Page not found").unwrap();
        ui.find(path).unwrap();
        ui.click(label).unwrap();
        assert!(
            ui.into_messages()
                .any(|message| matches!(message, Message::GoTo(path) if path == destination))
        );
    }
}

#[test]
fn long_bad_paths_keep_recovery_buttons_in_the_viewport() {
    let path = format!("/{}", "missing/".repeat(1000));
    let mut ui = Simulator::with_size(
        Settings::default(),
        iced::Size::new(375., 700.),
        not_found::view(&path),
    );
    for label in ["Home", "Components", "Examples"] {
        let bounds = ui.find(label).unwrap().bounds();
        assert!(bounds.y >= 0. && bounds.y + bounds.height <= 700.);
        assert!(bounds.x >= 0. && bounds.x + bounds.width <= 375.);
    }
}

#[test]
fn home_is_the_start_page_and_create_history_keeps_its_state() {
    let (browser, _) = Browser::new();
    let mut app = browser.app;
    assert_eq!(app.route(), Route::Home);
    assert_eq!(app.title(), "Home — icedcn");
    assert_eq!(
        Route::parse("/components/accordion", &app.routes),
        Route::Page(0)
    );
    let initial_theme = app.theme();
    let docs_font = app.current_font.clone();
    let _ = app.update(Message::GoTo("/create"));
    assert_eq!(app.route(), Route::Create);
    assert_eq!(app.title(), "Create — icedcn");
    let _ = app.update(Message::Create(palette::Message::ChooseFont));
    assert!(app.fonts_open);
    assert_eq!(app.route(), Route::Create);
    let _ = app.update(Message::Fonts(false));
    let _ = app.update(Message::ToggleTheme);
    let docs_theme = app.snippet_viewer.theme().clone();
    assert_ne!(docs_theme, initial_theme);
    let _ = app.update(Message::Create(palette::Message::SetPreviewPage(
        palette::PreviewPage::Two,
    )));
    let create_theme = app.theme();
    let _ = app.update(Message::GoTo("/components/button"));
    assert_eq!(app.title(), "Button — icedcn");
    assert_eq!(app.theme(), docs_theme);
    assert_eq!(app.current_font, docs_font);
    let _ = app.update(Message::History("/create/".into()));
    assert_eq!(app.route(), Route::Create);
    assert_eq!(app.theme(), create_theme);
    assert_eq!(app.create.preview_page, palette::PreviewPage::Two);
    let _ = app.update(Message::History("/".into()));
    assert_eq!(app.route(), Route::Home);
    assert_eq!(app.theme(), docs_theme);
}

#[test]
fn home_actions_route_at_desktop_and_mobile_widths() {
    for width in [375., 1600.] {
        for (label, destination) in [
            ("Get Started", "/docs/installation"),
            ("View Components", "/docs/components"),
            ("Charts", "/components/chart"),
            ("Create your theme", "/create"),
        ] {
            let mut ui = Simulator::with_size(
                Settings::default(),
                iced::Size::new(width, 1000.),
                super::home::view(Space::new().boxed(), width),
            );
            let bounds = ui.find(label).unwrap().bounds();
            assert!(bounds.x >= 0. && bounds.x + bounds.width <= width);
            if ui.find(label).unwrap().visible_bounds().is_none() {
                ui.operate(&mut scrollable::scroll_to(
                    "home-gallery".into(),
                    AbsoluteOffset {
                        x: None,
                        y: Some(bounds.y - 100.),
                    },
                    Animation::Instant,
                ));
                let _ = ui.simulate([Event::Window(
                    window::Event::RedrawRequested(Instant::now()),
                )]);
            }
            ui.click(label).unwrap();
            assert!(
                ui.into_messages().any(|message| {
                    matches!(message, Message::GoTo(path) if path == destination)
                })
            );
        }
    }
}

#[test]
fn system_appearance_tracks_os_until_host_override_and_fixed_create_stays_fixed() {
    use iced::theme::Mode;

    let (browser, _) = Browser::new();
    let mut app = browser.app;
    let _ = app.update(Message::GoTo("/create"));
    for mode in [Mode::Dark, Mode::Light, Mode::None] {
        let _ = app.update(Message::SystemMode(mode));
        assert_eq!(app.is_dark(), mode == Mode::Dark);
        assert_eq!(app.theme().neutral.is_dark, mode == Mode::Dark);
    }
    let _ = app.update(Message::Create(palette::Message::SetAppearance(
        "Always light".into(),
    )));
    let _ = app.update(Message::SystemMode(Mode::Dark));
    assert!(app.is_dark());
    assert!(!app.theme().neutral.is_dark);
    let _ = app.update(Message::ToggleTheme);
    let _ = app.update(Message::SystemMode(Mode::Dark));
    assert!(
        !app.is_dark(),
        "an OS update must not undo the explicit header choice"
    );
    assert!(!app.theme().neutral.is_dark);
    let _ = app.update(Message::Create(palette::Message::SetAppearance(
        "Always dark".into(),
    )));
    assert!(app.theme().neutral.is_dark);
    let _ = app.update(Message::Create(palette::Message::SetAppearance(
        "System preference".into(),
    )));
    assert!(
        !app.theme().neutral.is_dark,
        "system policy uses the current host mode"
    );
}

#[test]
fn every_page_has_unique_anchors_that_survive_loading() {
    use crate::page::{self, Block, Place, flatten};
    use std::fs;
    use std::path::Path;

    let (browser, _) = Browser::new();
    let mut app = browser.app;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for index in 0..app.pages.len() {
        let page = &app.pages[index];
        let title = page.meta().title;
        let cold = page.state().anchors.clone();
        let ids: HashSet<_> = cold.iter().map(|anchor| anchor.id.as_str()).collect();
        assert_eq!(ids.len(), cold.len(), "{title}: {cold:?}");
        let sources = flatten(page.blocks())
            .into_iter()
            .filter_map(|(block, _)| match block {
                Block::Md(path) => Some((*path, fs::read_to_string(root.join(path)).ok()?)),
                _ => None,
            })
            .collect();
        let _ = app.update(Message::Page(index, page::Message::Loaded(sources)));
        assert_eq!(app.pages[index].state().anchors, cold, "{title}");
    }

    let find = |title: &str, id: &str| {
        let page = app.pages.iter().find(|page| page.meta().title == title);
        let anchor = page.and_then(|page| page.state().anchor(id)).cloned();
        anchor.map(|anchor| (anchor.id, anchor.place))
    };
    let title = |id: &str| Some((id.to_owned(), Place::Title));
    assert_eq!(find("Avatar", "api-badge"), title("api-badge"));
    assert_eq!(find("Avatar", "badge"), title("badge"));
    assert_eq!(find("Avatar", "badge-with-icon"), title("badge-icon"));
    assert_eq!(
        find("Accordion", "api-item"),
        Some(("api-item".into(), Place::Body(3)))
    );
    assert_eq!(
        find("Code Block", "trace"),
        Some(("trace".into(), Place::Card))
    );
    assert_eq!(find("Code Block", "trace-1"), title("trace-1"));
}

#[test]
fn a_cold_page_opens_at_a_heading_in_a_markdown_body_once_loaded() {
    use crate::page;
    use iced::futures::StreamExt;
    use iced_test::runtime::{Action, task};
    use tokio::runtime::Builder;

    let (browser, _) = Browser::new();
    let mut app = browser.app;
    let index = app
        .pages
        .iter()
        .position(|page| page.meta().title == "Accordion")
        .unwrap();
    assert!(app.pages[index].state().unvisited());
    let open = app.update(Message::History("/components/accordion#api-item".into()));
    assert_eq!(app.route(), Route::Page(index));
    assert_eq!(
        app.location().as_deref(),
        Some("/components/accordion#api-item")
    );

    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let revealed = runtime.block_on(async {
        let mut outputs = task::into_stream(open).unwrap();
        let mut revealed = Vec::new();
        while let Some(action) = outputs.next().await {
            let Action::Output(message) = action else {
                continue;
            };
            if matches!(message, Message::Page(_, page::Message::Reveal(_))) {
                revealed.push(message.clone());
            }
            let mut follow = match task::into_stream(app.update(message)) {
                Some(follow) => follow,
                None => continue,
            };
            while let Some(action) = follow.next().await {
                if let Action::Output(message) = action {
                    revealed.push(message);
                }
            }
        }
        revealed
    });
    // The jump waits for the article: the first `Reveal` is held, and the
    // load publishes it again.
    assert!(
        matches!(
            revealed.as_slice(),
            [
                Message::Page(a, page::Message::Reveal(first)),
                Message::Page(b, page::Message::Reveal(second)),
            ] if *a == index && *b == index && first == "api-item" && second == "api-item"
        ),
        "{revealed:?}"
    );
    assert!(!app.pages[index].state().md_items.is_empty());
    assert!(
        app.update(revealed[1].clone()).units() > 0,
        "the loaded page scrolls"
    );
}
