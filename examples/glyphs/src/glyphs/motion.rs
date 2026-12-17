//! Widget-local sampling offsets and redraw deadlines.

use std::f64::consts::TAU;

use iced_core::time::{Duration, Instant};
use iced_core::window::RedrawRequest;
use iced_core::{Event, Point, Rectangle, Vector, mouse, window};

#[derive(Debug, Default, Clone, Copy)]
pub struct Settings {
    pub lens: bool,
    pub drift: bool,
    pub reduced: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Offset {
    pub cursor: Option<Point>,
    pub drift: Vector,
}

#[derive(Default)]
pub struct State {
    pub offset: Offset,
    unfocused: bool,
    last: Option<Instant>,
    elapsed: Duration,
}

impl State {
    pub fn update(
        &mut self,
        settings: Settings,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) -> RedrawRequest {
        if let Event::Window(window::Event::Focused | window::Event::Unfocused) = event {
            self.unfocused = matches!(event, Event::Window(window::Event::Unfocused));
        }
        if settings.reduced || !bounds.intersects(viewport) {
            self.last = None;
            self.offset = Offset::default();
            return RedrawRequest::Wait;
        }

        let previous = self.offset;
        self.offset.cursor = if settings.lens
            && !self.unfocused
            && !matches!(event, Event::Mouse(mouse::Event::CursorLeft))
            && cursor.is_over(*viewport)
        {
            cursor.position_in(bounds)
        } else {
            None
        };

        if !settings.drift {
            self.offset.drift = Vector::ZERO;
        }
        let running = settings.drift && !self.unfocused;
        if !running {
            self.last = None;
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            if !running {
                return RedrawRequest::Wait;
            }
            if let Some(last) = self.last.replace(*now) {
                self.elapsed += now.saturating_duration_since(last);
            }
            let angle = TAU * (self.elapsed.as_secs_f64() % 18.0) / 18.0;
            self.offset.drift =
                Vector::new(6.0 * angle.sin() as f32, 3.0 * (2.0 * angle).sin() as f32);
            return RedrawRequest::At(*now + Duration::from_millis(33));
        }

        if self.offset != previous || (running && self.last.is_none()) {
            RedrawRequest::NextFrame
        } else {
            RedrawRequest::Wait
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::Size;

    use super::*;

    const BOUNDS: Rectangle = Rectangle::new(Point::new(50.0, 20.0), Size::new(100.0, 100.0));
    const VIEW: Rectangle = Rectangle::new(Point::new(80.0, 10.0), Size::new(100.0, 100.0));
    const POINT: Point = Point::new(90.0, 75.0);
    const CURSOR: mouse::Cursor = mouse::Cursor::Available(POINT);

    fn redraw(now: Instant) -> Event {
        Event::Window(window::Event::RedrawRequested(now))
    }

    #[test]
    fn a_clipped_lens_uses_the_widget_origin_and_only_redraws_on_change() {
        let settings = Settings {
            lens: true,
            ..Settings::default()
        };
        let mut state = State::default();
        let entered = Event::Mouse(mouse::Event::CursorEntered);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: POINT });
        let left = Event::Mouse(mouse::Event::CursorLeft);
        let mut send = |event: &Event, cursor| {
            let request = state.update(settings, event, BOUNDS, cursor, &VIEW);
            (request, state.offset.cursor)
        };
        let local = Some(Point::new(40.0, 55.0));
        assert_eq!(send(&entered, CURSOR), (RedrawRequest::NextFrame, local));
        assert_eq!(send(&moved, CURSOR), (RedrawRequest::Wait, local));
        assert_eq!(
            send(&redraw(Instant::now()), CURSOR),
            (RedrawRequest::Wait, local)
        );

        for outside in [Point::new(60.0, 75.0), Point::new(150.0, 75.0)] {
            let cursor = mouse::Cursor::Available(outside);
            assert_eq!(send(&moved, cursor), (RedrawRequest::NextFrame, None));
            assert_eq!(send(&moved, cursor), (RedrawRequest::Wait, None));
            assert_eq!(send(&moved, CURSOR), (RedrawRequest::NextFrame, local));
        }
        assert_eq!(send(&left, CURSOR), (RedrawRequest::NextFrame, None));
        assert_eq!(
            send(&left, mouse::Cursor::Unavailable),
            (RedrawRequest::Wait, None)
        );
    }

    #[test]
    fn hidden_and_unfocused_time_does_not_advance_drift() {
        let mut state = State::default();
        let settings = Settings {
            drift: true,
            ..Settings::default()
        };
        let now = Instant::now();
        let later = now + Duration::from_secs(2);
        assert!(
            matches!(state.update(settings, &redraw(now), BOUNDS, CURSOR, &VIEW),
            RedrawRequest::At(deadline) if deadline > now)
        );
        state.update(settings, &redraw(later), BOUNDS, CURSOR, &VIEW);
        let active = state.offset;
        assert_ne!(active.drift, Vector::ZERO);
        assert_eq!(active.cursor, None);

        let hidden = Rectangle::default();
        let paused = state.update(settings, &redraw(later), BOUNDS, CURSOR, &hidden);
        assert_eq!(paused, RedrawRequest::Wait);
        let resumed = later + Duration::from_secs(10);
        state.update(settings, &redraw(resumed), BOUNDS, CURSOR, &VIEW);
        assert_eq!(state.offset, active);

        let blur = Event::Window(window::Event::Unfocused);
        let both = Settings {
            lens: true,
            ..settings
        };
        state.update(both, &redraw(resumed), BOUNDS, CURSOR, &VIEW);
        assert_eq!(
            state.update(both, &blur, BOUNDS, CURSOR, &VIEW),
            RedrawRequest::NextFrame
        );
        let idle = redraw(resumed + Duration::from_secs(20));
        assert_eq!(
            state.update(both, &idle, BOUNDS, CURSOR, &VIEW),
            RedrawRequest::Wait
        );
        assert_eq!(state.offset, active);
        let focus = Event::Window(window::Event::Focused);
        assert_eq!(
            state.update(both, &focus, BOUNDS, CURSOR, &VIEW),
            RedrawRequest::NextFrame
        );
        state.update(both, &idle, BOUNDS, CURSOR, &VIEW);
        assert_eq!(state.offset.drift, active.drift);
        assert!(state.offset.cursor.is_some());
    }

    #[test]
    fn reduced_motion_clears_both_offsets_and_stays_idle() {
        let mut state = State::default();
        let active = Settings {
            lens: true,
            drift: true,
            reduced: false,
        };
        let now = Instant::now();
        let later = redraw(now + Duration::from_secs(2));
        state.update(active, &redraw(now), BOUNDS, CURSOR, &VIEW);
        state.update(active, &later, BOUNDS, CURSOR, &VIEW);
        assert_ne!(state.offset.drift, Vector::ZERO);
        assert!(state.offset.cursor.is_some());
        for settings in [
            Settings {
                reduced: true,
                ..active
            },
            Settings::default(),
        ] {
            let moved = Event::Mouse(mouse::Event::CursorMoved { position: POINT });
            for event in [&later, &moved, &later] {
                let request = state.update(settings, event, BOUNDS, CURSOR, &VIEW);
                assert_eq!(request, RedrawRequest::Wait);
                assert_eq!(state.offset, Offset::default());
            }
        }
    }
}
