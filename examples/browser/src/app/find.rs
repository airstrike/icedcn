//! The find bar: Cmd+F finds text in the page's article, as a browser does.
use super::route::Route;
use super::{App, Message};
use crate::icon;
use iced::widget::operation::text_input;
use iced::{Subscription, Task, time};
use icedcn::core::{Border, Shadow};
use icedcn::theme::container::Style;
use icedcn::widget::operation::find::{self, Active, Found, Query, Scope};
use icedcn::widget::operation::{Source, focus_with};
use icedcn::widget::{container, input, input_group, row, rule};
use icedcn::{Center, Color, Element, Fill, Length, Padding, Right, Theme, Vector, radius, theme};
use std::time::Duration;

const INPUT: &str = "find";
const BAR: &str = "find-bar";

/// The find bar's state. The query outlives the bar, like a browser's.
#[derive(Debug, Default)]
pub struct Find {
    open: bool,
    query: String,
    found: Found,
}

/// What the find bar does.
#[derive(Debug, Clone)]
pub enum Event {
    /// Open the bar, or select its query if it is open.
    Open,
    Input(String),
    /// Enter in the field: Shift steps back.
    Submit,
    Next,
    Previous,
    Close,
    /// Search again where the user is, as the page may have changed.
    Refresh,
    Found(Found),
}

impl App {
    pub(super) fn find(&mut self, event: Event) -> Task<Message> {
        let Route::Page(_) = self.destination else {
            self.find.open = false;
            return Task::none();
        };

        match event {
            Event::Open => {
                let focus = Task::batch([
                    focus_with(INPUT, Source::Keyboard),
                    text_input::select_all(INPUT),
                ]);

                if self.find.open {
                    return focus;
                }

                self.find.open = true;
                Task::batch([focus, self.search(Active::Visible)])
            }
            Event::Input(query) => {
                self.find.query = query;
                self.search(Active::Visible)
            }
            Event::Submit if self.shift => self.find(Event::Previous),
            Event::Submit | Event::Next => self.step(1),
            Event::Previous => self.step(-1),
            Event::Close if self.find.open => {
                self.find.open = false;
                find::close(
                    self.scope(),
                    Query::new(&self.find.query),
                    self.find.found.active,
                )
            }
            Event::Close => Task::none(),
            Event::Refresh if self.find.open => {
                let active = self
                    .find
                    .found
                    .active
                    .map_or(Active::Visible, Active::Index);
                find::refresh(self.scope(), Query::new(&self.find.query), active)
                    .map(|found| Message::Find(Event::Found(found)))
            }
            Event::Refresh => Task::none(),
            Event::Found(found) => {
                self.find.found = found;
                Task::none()
            }
        }
    }

    /// Finds again from the top of a page just shown, if the bar is open.
    pub(super) fn refind(&mut self) -> Task<Message> {
        if !self.finding() {
            return Task::none();
        }

        self.find.found = Found::default();
        self.search(Active::Visible)
    }

    /// What the find bar found last.
    pub fn found(&self) -> Found {
        self.find.found
    }

    /// Whether the find bar is open, so Esc closes it.
    pub fn finding(&self) -> bool {
        self.find.open && matches!(self.destination, Route::Page(_))
    }

    pub(super) fn find_subscription(&self) -> Subscription<Message> {
        if self.finding() {
            time::every(Duration::from_secs(1)).map(|_| Message::Find(Event::Refresh))
        } else {
            Subscription::none()
        }
    }

    /// The whole window, less the find bar.
    fn scope(&self) -> Scope {
        Scope::window().except(BAR)
    }

    fn search(&self, active: Active) -> Task<Message> {
        find::search(self.scope(), Query::new(&self.find.query), active)
            .map(|found| Message::Find(Event::Found(found)))
    }

    fn step(&self, by: isize) -> Task<Message> {
        let Found { count, active } = self.find.found;

        if !self.find.open || count == 0 {
            return Task::none();
        }

        let active = active.map_or(0, |active| {
            (active as isize + by).rem_euclid(count as isize) as usize
        });

        self.search(Active::Index(active))
    }

    /// The bar, at the top right of the article column; full width on a phone.
    pub(super) fn find_bar(&self, width: f32) -> Option<Element<'_, Message, Theme>> {
        if !self.finding() {
            return None;
        }

        let phone = width < 768.0;
        let Found { count, active } = self.find.found;
        let none = count == 0 && !Query::new(&self.find.query).is_empty();

        let counter = match active {
            Some(active) if phone => format!("{}/{count}", active + 1),
            Some(active) => format!("{} of {count}", active + 1),
            None if none => String::from(if phone { "0/0" } else { "0 of 0" }),
            None => String::new(),
        };

        let step = |glyph, event: Event| {
            input_group::button(glyph)
                .square()
                .disabled(count == 0)
                .on_press(Message::Find(event))
        };

        let counter = input_group::text(counter);
        let counter = if none {
            counter.style(theme::text::Destructive)
        } else {
            counter
        };

        let controls = row![
            counter,
            container(Element::from(rule::vertical(1)))
                .height(16)
                .padding([0, 2]),
            step(icon::chevron_up(), Event::Previous),
            step(icon::chevron_down(), Event::Next),
            input_group::button(icon::x())
                .square()
                .on_press(Message::Find(Event::Close)),
        ]
        .spacing(2)
        .align_y(Center);

        let field = input("Find in page")
            .id(INPUT)
            .value(self.find.query.as_str())
            .on_input(|query| Message::Find(Event::Input(query)))
            .on_submit(Message::Find(Event::Submit));

        let mut group = input_group(field)
            .addon(input_group::addon(icon::search()))
            .addon(input_group::addon(controls).align(input_group::Align::InlineEnd));

        if none {
            group = group.style(theme::Invalid);
        }

        let bar = container(group)
            .id(BAR)
            .width(if phone {
                Length::Fill
            } else {
                Length::Fixed(360.0)
            })
            .style(|theme: &Theme| Style {
                background: Some(theme.popover.base.into()),
                border: Border::default().rounded(theme.control_radius(radius::LG)),
                shadow: Shadow {
                    color: Color::BLACK.alpha(if theme.neutral.is_dark { 0.4 } else { 0.12 }),
                    offset: Vector::new(0.0, 8.0),
                    blur_radius: 24.0,
                },
                ..Style::default()
            });

        // The article column's centering and gutters, below the header and
        // clear of the sidebar, so the bar sits at its right edge.
        let wide = width >= 1280.0;
        let desktop = width >= 1024.0;
        let placed = container(bar)
            .width(Fill.max(crate::page::WIDE))
            .align_x(Right);
        let gutter = if phone { 8.0 } else { 0.0 };

        Some(
            container(placed)
                .center_x(Fill)
                .padding(
                    Padding::ZERO
                        .top(super::header_height(width) + 12.0)
                        .right(if wide { 296.0 } else { 8.0 } + gutter)
                        .left(if desktop { 296.0 } else { 8.0 } + gutter),
                )
                .into(),
        )
    }
}
