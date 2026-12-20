use super::route::Route;
use super::{App, Message, find};
mod search;
use crate::{icon, page};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::widget::button::{Status, StyleFn};
use iced::widget::{stack, svg};
use iced::{Event, Subscription, event};
use icedcn::theme::button::ghost;
use icedcn::theme::{Bg, hover};
use icedcn::widget::{Row, Widget};
use icedcn::widget::{
    button, column, command, container, dialog, dropdown_menu, menu, row, rule, space, text,
    tooltip,
};
use icedcn::{Center, Element, Fill, Theme, View, radius};
use serde::Deserialize;
use std::time::Duration;

const GITHUB: &str = "https://github.com/airstrike/icedcn";

const NAVIGATION: &[(&str, &str)] = &[
    ("Home", "/"),
    ("Docs", "icedcn://guide/introduction"),
    ("Components", "icedcn://guide/components"),
    ("Examples", "icedcn://examples"),
    ("Charts", "icedcn://component/chart"),
    ("Typography", "icedcn://component/typography"),
    ("Create", "/create"),
];

pub(super) const GUIDES: &[(&str, &str)] = &[
    ("Introduction", "icedcn://guide/introduction"),
    ("Components", "icedcn://guide/components"),
    ("Conversations", "icedcn://guide/conversations"),
    ("Installation", "icedcn://guide/installation"),
    ("Theming", "icedcn://guide/theming"),
    ("Cargo", "icedcn://guide/cargo"),
    ("Typography", "icedcn://component/typography"),
    ("Changelog", "icedcn://guide/changelog"),
];

fn navigation(url: &'static str) -> Message {
    if url.starts_with('/') {
        Message::GoTo(url)
    } else {
        Message::OpenUrl(url)
    }
}

pub(super) async fn stars() -> Option<u64> {
    #[derive(Deserialize)]
    struct Repository {
        stargazers_count: u64,
    }
    let response = reqwest::Client::new()
        .get("https://api.github.com/repos/airstrike/icedcn")
        .header("User-Agent", "icedcn-component-browser")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .bytes()
        .await
        .ok()?;
    serde_json::from_slice::<Repository>(&response)
        .ok()
        .map(|repo| repo.stargazers_count)
}

pub(super) fn shortcuts() -> Subscription<Message> {
    event::listen_with(|event, status, _| {
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            return Some(Message::Shift(modifiers.shift()));
        }
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat: false,
            ..
        }) = event
        else {
            return None;
        };
        if status == event::Status::Captured {
            return None;
        }
        match key.as_ref() {
            Key::Named(Named::Escape) => Some(Message::Escape),
            Key::Named(Named::Tab) if modifiers.shift() => Some(Message::FocusPrevious),
            Key::Named(Named::Tab) => Some(Message::FocusNext),
            Key::Character("a") if modifiers == keyboard::Modifiers::COMMAND => {
                Some(Message::SelectArticle)
            }
            Key::Character("r") if modifiers == keyboard::Modifiers::COMMAND => {
                Some(Message::Reload)
            }
            Key::Character("k") if modifiers.command() || modifiers.control() => {
                Some(Message::SearchShortcut)
            }
            Key::Character("/") if modifiers.is_empty() => Some(Message::SearchShortcut),
            Key::Character("f") if modifiers.command() && !modifiers.shift() => {
                Some(Message::Find(find::Event::Open))
            }
            Key::Character("g") if modifiers.command() && modifiers.shift() => {
                Some(Message::Find(find::Event::Previous))
            }
            Key::Character("g") if modifiers.command() => Some(Message::Find(find::Event::Next)),
            _ => None,
        }
    })
}

fn symbol(bytes: &'static [u8], size: f32) -> View<'static, Message> {
    svg(svg::Handle::from_memory(bytes))
        .width(size)
        .height(size)
        .style(|theme: &Theme, _| svg::Style {
            color: Some(theme.neutral.foreground.into()),
        })
        .into()
}

fn divider() -> View<'static, Message> {
    container(Element::from(rule::vertical(1)))
        .height(16)
        .into()
}

impl App {
    pub(super) fn header(&self, width: f32) -> Element<'_, Message, Theme> {
        let desktop = width >= 1024.;
        let full = width >= 1280.;
        let mobile = width < 768.;
        let nav: View<'_, Message> = if desktop {
            Row::with_children(NAVIGATION.iter().map(|&(label, url)| {
                let link = button(label).anchor();
                let active = match url {
                    "/" => self.destination == Route::Home,
                    "/create" => self.destination == Route::Create,
                    "icedcn://examples" => self.showing_examples(),
                    _ => false,
                };
                let link = if active {
                    link.style(button::Secondary)
                } else {
                    link.style(button::Ghost + hover(Bg::Muted))
                };
                link.height(32).translate(false).on_press(navigation(url))
            }))
            .into()
        } else {
            dropdown_menu(
                |menu| {
                    menu.trigger(
                        button(row![icon::list().size(16), "Menu"].spacing(8)).style(button::Ghost),
                    )
                },
                |_| {
                    let search = menu::item("Search documentation...")
                        .on_select(Message::Search(true))
                        .into();
                    let links = NAVIGATION.iter().map(|&(label, url)| {
                        menu::item(label).anchor().on_select(navigation(url)).into()
                    });
                    column([search, menu::separator()].into_iter().chain(links))
                },
            )
            .align(dropdown_menu::Align::Start)
            .width(176)
            .into()
        };
        let search = dialog(
            move |d| -> View<'_, Message> {
                if mobile {
                    return space().into();
                }
                let label = if full {
                    "Search documentation..."
                } else {
                    "Search..."
                };
                let style: StyleFn<'_, Theme> = Box::new(|theme, status| {
                    let mut style = ghost(theme, status);
                    style.border.radius = radius::LG.into();
                    let surface = if theme.neutral.is_dark {
                        theme.card.base
                    } else {
                        theme.muted.base
                    };
                    style.background = Some(
                        surface
                            .scale_alpha(if status == Status::Hovered { 0.5 } else { 1.0 })
                            .into(),
                    );
                    style.into()
                });
                d.trigger(
                    button(text::small(label).width(Fill))
                        .width(if full {
                            256
                        } else if desktop {
                            160
                        } else {
                            192
                        })
                        .style(style)
                        .focus_ring(3, |theme| {
                            theme.neutral.ring.scale_alpha(0.5).over(theme.neutral.base)
                        })
                        .translate(false),
                )
                .into()
            },
            |_| self.palette(),
        )
        .open(self.search)
        .on_open_change(Message::Search)
        .show_close_button(false)
        .padding(search::INSET + search::RIM)
        .max_width(512. + 2. * f32::from(search::RIM))
        .margin(16. - f32::from(search::RIM))
        .backdrop(false)
        .style(search::panel);
        let github = symbol(include_bytes!("../../../../assets/github.svg"), 16.);
        let mut repo = row![github].spacing(6);
        if let Some(stars) = self.stars {
            let count = if stars >= 1000 {
                format!("{}k", (stars + 500) / 1000)
            } else {
                stars.to_string()
            };
            repo = repo.push(text::muted(count).size(12).into());
        }
        let github = button(repo)
            .anchor()
            .style(button::Ghost)
            .translate(false)
            .on_press(Message::OpenUrl(GITHUB));
        let theme = tooltip(
            button(symbol(
                include_bytes!("../../assets/navigation/theme.svg"),
                18.,
            ))
            .square()
            .style(button::Ghost)
            .on_press(Message::ToggleTheme),
            "Toggle theme",
        );
        let fonts = command::dialog(
            |_| space(),
            || {
                command(self.font_list.iter().map(|name| {
                    let item =
                        command::item(name.clone()).on_select(Message::FontSelected(name.clone()));
                    if name == &self.current_font {
                        item.shortcut("Current")
                    } else {
                        item
                    }
                }))
                .placeholder("Search fonts…")
                .empty("No fonts found.")
                .limit(50)
            },
        )
        .open(self.fonts_open)
        .on_open_change(Message::Fonts)
        .max_width(384.);
        let mut tools = row![nav, space::horizontal()]
            .width(Fill)
            .height(if desktop { 64 } else { 56 })
            .align_y(Center)
            .spacing(8)
            .padding([0, 24]);
        let hidden_search = if mobile {
            Some(search)
        } else {
            tools = tools.push(search.into());
            if desktop {
                tools = tools.push(
                    container(rule::vertical(1).boxed())
                        .padding([0, 0, 0, 8])
                        .height(16)
                        .into(),
                );
            }
            None
        };
        let toolbar = tools.push(github.into()).push(divider()).push(theme.into());
        let mut layers = stack![Element::from(toolbar), Element::from(fonts)];
        if let Some(search) = hidden_search {
            layers = layers.push(Element::from(search));
        }
        layers.boxed()
    }

    fn palette(&self) -> View<'_, Message> {
        let glyphs = command::item("Glyphs · Image playground")
            .group("Examples")
            .icon(icon::image)
            .on_select(Message::GoTo("/examples/glyphs"));
        let receipts = command::item("Receipts")
            .group("Examples")
            .icon(icon::book_open)
            .on_select(Message::OpenUrl("icedcn://examples/receipts"));
        let settings = command::item("Change font…")
            .group("Settings")
            .icon(icon::settings)
            .on_select(Message::Fonts(true));
        let pages = self.pages.iter().enumerate().map(|(i, page)| {
            command::item(page.meta().title)
                .group(if i < self.component_count {
                    "Components"
                } else {
                    "Guides"
                })
                .icon(icon::book_open)
                .on_select(Message::Navigate(i, None))
        });
        let sections = self.pages.iter().enumerate().flat_map(|(i, page)| {
            let component = page.meta().title;
            page::sections(&**page).map(move |section| {
                let title = section.title;
                command::item(match section.group {
                    Some(group) => format!("{component} › {group} › {title}"),
                    None => format!("{component} › {title}"),
                })
                .group("Sections")
                .on_select(Message::Navigate(i, Some(section.anchor.to_owned())))
            })
        });
        let links = NAVIGATION.iter().map(|&(label, url)| {
            command::item(label)
                .group("Navigation")
                .on_select(navigation(url))
        });
        let guides = GUIDES
            .iter()
            .filter(|(_, url)| !NAVIGATION.iter().any(|(_, nav)| *nav == *url))
            .map(|&(label, url)| {
                command::item(label)
                    .group("Documentation")
                    .on_select(navigation(url))
            });
        command(
            pages
                .chain([settings, receipts, glyphs])
                .chain(links)
                .chain(guides)
                .chain(sections),
        )
        .limit(8)
        .placeholder("Search documentation...")
        .empty("No results found.")
        .embedded(search::field)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::key::Named;
    use iced::time::Instant;
    use iced::window;
    use iced_test::core::Settings;
    use iced_test::simulator::Simulator;
    use icedcn::widget::markdown::highlighter::Map;

    fn app() -> App {
        App::new(Map::from(&Theme::light()), Map::from(&Theme::dark())).0
    }

    fn header(app: &App, width: f32) -> Simulator<'_, Message, Theme> {
        Simulator::with_size(
            Settings::default(),
            iced::Size::new(width, 640.),
            app.header(width),
        )
    }

    #[test]
    fn desktop_links_and_mobile_menu_publish_the_same_destinations() {
        let app = app();
        let mut desktop = header(&app, 1440.);
        desktop.click("Charts").unwrap();
        assert!(
            desktop
                .drain()
                .any(|m| matches!(m, Message::OpenUrl("icedcn://component/chart")))
        );
        assert!(desktop.find("New").is_err());
        desktop.click("Examples").unwrap();
        assert!(
            desktop
                .drain()
                .any(|m| matches!(m, Message::OpenUrl("icedcn://examples")))
        );
        let mut mobile = header(&app, 375.);
        mobile.click("Menu").unwrap();
        mobile.click("Charts").unwrap();
        assert!(
            mobile
                .drain()
                .any(|m| matches!(m, Message::OpenUrl("icedcn://component/chart")))
        );
    }

    #[test]
    fn home_and_create_work_in_desktop_navigation_mobile_menu_and_search() {
        let initial = app();
        for (label, destination) in [("Home", "/"), ("Create", "/create")] {
            for width in [375., 1440.] {
                let mut ui = header(&initial, width);
                if width < 1024. {
                    ui.click("Menu").unwrap();
                }
                ui.click(label).unwrap();
                assert!(ui.into_messages().any(|message| {
                    matches!(message, Message::GoTo(path) if path == destination)
                }));
            }
            let mut app = app();
            let _ = app.update(Message::Search(true));
            let mut ui = header(&app, 1440.);
            ui.simulate([Event::Window(
                window::Event::RedrawRequested(Instant::now()),
            )]);
            ui.typewrite(label);
            ui.tap_key(Named::Enter);
            assert!(
                ui.into_messages().any(|message| {
                    matches!(message, Message::GoTo(path) if path == destination)
                })
            );
        }
    }

    #[test]
    fn examples_open_in_app_and_docs_navigation_returns_to_the_article() {
        let mut app = app();
        let _ = app.update(Message::OpenUrl("icedcn://examples"));
        assert!(app.showing_examples());
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1200., 900.),
            app.view(),
        );
        ui.click("Receipts").unwrap();
        let open = ui
            .into_messages()
            .find(|m| matches!(m, Message::Example(_)))
            .unwrap();
        let _ = app.update(open);
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1200., 900.),
            app.view(),
        );
        ui.click("Create your first sale →").unwrap();
        let show = ui
            .into_messages()
            .find(|m| matches!(m, Message::Example(_)))
            .unwrap();
        let _ = app.update(show);
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1200., 900.),
            app.view(),
        );
        ui.find("Cancel").unwrap();
        ui.find("Save").unwrap();
        drop(ui);
        let _ = app.update(Message::OpenComponent("introduction".into()));
        assert!(!app.showing_examples());
        assert_eq!(app.pages[app.current_page].meta().title, "Introduction");
    }

    #[test]
    fn documentation_links_work_before_the_markdown_finishes_loading() {
        let mut app = app();
        for page in app.pages.iter().take(app.component_count) {
            assert!(page.state().anchor("installation").is_none());
        }
        for &(_, url) in NAVIGATION.iter().chain(GUIDES) {
            if let Some(target) = url
                .strip_prefix("icedcn://component/")
                .or_else(|| url.strip_prefix("icedcn://guide/"))
            {
                let _ = app.update(Message::OpenComponent(target.to_owned()));
                let current = &app.pages[app.current_page];
                let (name, fragment) = target.split_once('#').unwrap_or((target, ""));
                assert_eq!(page::slug(current.meta().title), name);
                assert!(fragment.is_empty() || current.state().anchor(fragment).is_some());
            }
        }
        let _ = app.update(Message::OpenComponent("installation#icons".into()));
        let current = &app.pages[app.current_page];
        assert_eq!(current.meta().title, "Installation");
        assert!(current.state().anchor("icons").is_some());
        assert_eq!(app.location().as_deref(), Some("/docs/installation#icons"));
        assert_eq!(
            app.pages
                .iter()
                .filter(|page| page.meta().title == "Typography")
                .count(),
            1,
        );
        let _ = app.update(Message::OpenComponent("attachment#trigger".into()));
        let current = &app.pages[app.current_page];
        assert_eq!(current.meta().title, "Attachment");
        assert!(current.state().anchor("trigger").is_some());
        let _ = app.update(Message::OpenComponent("missing".into()));
        assert_eq!(app.pages[app.current_page].meta().title, "Attachment");
    }

    #[test]
    fn keyboard_search_filters_sections_and_selects_the_correct_installed_page() {
        let mut app = app();
        let mut ui = header(&app, 1440.);
        ui.click("Search documentation...").unwrap();
        let open = ui
            .into_messages()
            .find(|m| matches!(m, Message::Search(true)))
            .unwrap();
        let _ = app.update(open);
        let mut ui = header(&app, 1440.);
        ui.simulate([Event::Window(
            window::Event::RedrawRequested(Instant::now()),
        )]);
        ui.typewrite("message opening saved");
        ui.find("Message Scroller › Core Concepts › Opening Saved Threads")
            .unwrap();
        ui.tap_key(Named::Enter);
        let target = ui
            .into_messages()
            .find_map(|m| match m {
                Message::Navigate(page, Some(anchor)) => Some((page, anchor)),
                _ => None,
            })
            .expect("Enter chooses the matching example");
        assert_eq!(app.pages[target.0].meta().title, "Message Scroller");
        assert!(
            page::sections(&*app.pages[target.0])
                .any(|section| section.anchor == target.1
                    && section.title == "Opening Saved Threads")
        );
        let _ = app.update(Message::Navigate(target.0, Some(target.1.clone())));
        assert_eq!(app.current_page, target.0);
        assert!(!app.search);
    }

    #[test]
    fn cold_markdown_sections_load_once_and_scroll_after_the_body_is_ready() {
        use iced::futures::StreamExt;
        use iced_test::runtime::{Action, task};
        use tokio::runtime::Builder;

        let mut app = app();
        let index = app
            .pages
            .iter()
            .position(|page| page.meta().title == "Button Group")
            .unwrap();
        let page = &app.pages[index];
        assert!(page.state().unvisited());
        assert!(page.state().md_raw.is_empty());
        let cold: Vec<_> = page::sections(&**page)
            .map(|section| (section.anchor.to_owned(), section.title.to_owned()))
            .collect();
        let path = "examples/browser/snippets/button-group-api-text.md";
        let heading = include_str!("../../snippets/button-group-api-text.md")
            .lines()
            .find_map(|line| line.strip_prefix("### "))
            .unwrap();
        let anchor = page
            .state()
            .anchor(&format!("api-{}", heading.to_lowercase()))
            .expect("unloaded file has its actual heading")
            .clone();
        let target = anchor.block;
        assert!(matches!(page::flatten(page.blocks())[target].0, page::Block::Md(p) if *p == path));
        assert!(
            cold.iter()
                .any(|(id, title)| *id == anchor.id && title == heading)
        );
        assert_eq!(
            app.pages
                .iter()
                .filter(|page| !page.state().unvisited())
                .count(),
            0
        );
        let first = app.update(Message::SelectPage(index));
        let revisit = app.update(Message::SelectPage(index));
        assert_eq!(revisit.units(), 0);
        let queued = app.update(Message::Page(index, page::Message::ScrollTo(target)));
        assert_eq!(queued.units(), 0, "wait for real block heights");

        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let mut reads = task::into_stream(first).unwrap();
            let Some(Action::Output(result)) = reads.next().await else { panic!("expected page markdown"); };
            let mut pending = task::into_stream(app.update(result)).unwrap();
            assert!(matches!(pending.next().await, Some(Action::Output(Message::Page(p, page::Message::ScrollTo(block)))) if p == index && block == target));
            assert!(reads.next().await.is_none());
        });
        let loaded = &app.pages[index];
        assert!(!loaded.state().md_items.is_empty());
        let after: Vec<_> = page::sections(&**loaded)
            .map(|section| (section.anchor.to_owned(), section.title.to_owned()))
            .collect();
        assert_eq!(
            cold, after,
            "search indices and section targets stay stable"
        );
        let _ = app.update(Message::SelectPage(0));
        assert_eq!(app.update(Message::SelectPage(index)).units(), 0);
    }

    #[test]
    fn api_badge_fragment_resolves_to_the_api_file_not_the_example() {
        let app = app();
        let avatar = app
            .pages
            .iter()
            .find(|page| page.meta().title == "Avatar")
            .unwrap();
        let blocks = page::flatten(avatar.blocks());
        let api = avatar.state().anchor("api-badge").unwrap();
        assert!(matches!(
            blocks[api.block].0,
            page::Block::Md("examples/browser/snippets/avatar-api-badge.md")
        ));
        assert_eq!(api.place, page::Place::Title);
        let example = avatar.state().anchor("badge").unwrap();
        assert!(matches!(
            blocks[example.block].0,
            page::Block::Example { id: "badge", .. }
        ));
        assert!(page::sections(&**avatar).any(|section| {
            section.anchor == "api-badge"
                && section.group == Some("API Reference")
                && section.title == "Badge"
        }));
    }
}
