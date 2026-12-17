//! Widget-local sampling offsets and redraw deadlines.

use std::f64::consts::TAU;

use iced_core::time::{Duration, Instant};
use iced_core::window::RedrawRequest;
use iced_core::{Event, Point, Rectangle, Vector, mouse, window};

use super::Source;

#[derive(Debug, Default, Clone, Copy)]
pub struct Settings<'a> {
    pub clip: Option<&'a Source>,
    pub playback: bool,
    pub lens: bool,
    pub drift: bool,
    pub reduced: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Offset {
    pub frame: usize,
    pub cursor: Option<Point>,
    pub drift: Vector,
}

#[derive(Default)]
pub struct State {
    pub offset: Offset,
    unfocused: bool,
    drift: Clock,
    source: Option<u64>,
    playback: Clock,
    ended: bool,
}

#[derive(Default)]
struct Clock {
    last: Option<Instant>,
    elapsed: Duration,
}

impl Clock {
    fn advance(&mut self, now: Instant) -> Duration {
        if let Some(last) = self.last.replace(now) {
            self.elapsed += now.saturating_duration_since(last);
        }
        self.elapsed
    }
}

impl State {
    pub fn select(&mut self, settings: Settings<'_>) {
        let source = settings.clip.map(Source::id);
        if source != self.source {
            self.source = source;
            self.playback = Clock::default();
            self.offset.frame = 0;
            self.ended = false;
        }
        if !settings.playback {
            self.playback.last = None;
        }
    }

    pub fn update(
        &mut self,
        settings: Settings<'_>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) -> RedrawRequest {
        self.select(settings);
        if let Event::Window(window::Event::Focused | window::Event::Unfocused) = event {
            self.unfocused = matches!(event, Event::Window(window::Event::Unfocused));
        }
        if settings.reduced || !bounds.intersects(viewport) {
            self.drift.last = None;
            self.playback.last = None;
            self.offset.drift = Vector::ZERO;
            self.offset.cursor = None;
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
        let drift = settings.drift && !self.unfocused;
        let playback = settings
            .clip
            .filter(|_| settings.playback && !self.unfocused && !self.ended);
        if !drift {
            self.drift.last = None;
        }
        if self.unfocused {
            self.playback.last = None;
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let mut request = RedrawRequest::Wait;
            if let Some(source) = playback {
                let (frame, delay) = source.frame(self.playback.advance(*now));
                self.offset.frame = frame;
                if let Some(delay) = delay {
                    request = RedrawRequest::At(*now + delay);
                } else {
                    self.ended = true;
                }
            }
            if drift {
                let elapsed = self.drift.advance(*now);
                let angle = TAU * (elapsed.as_secs_f64() % 18.0) / 18.0;
                self.offset.drift =
                    Vector::new(6.0 * angle.sin() as f32, 3.0 * (2.0 * angle).sin() as f32);
                request = request.min(RedrawRequest::At(*now + Duration::from_millis(33)));
            }
            return request;
        }

        if self.offset != previous
            || (drift && self.drift.last.is_none())
            || (playback.is_some() && self.playback.last.is_none())
        {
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
    use crate::glyphs::{glyphs, source};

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
            ..Settings::default()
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

    fn clip(repeat: source::Repeat) -> Source {
        let mut frames = source::Frames::new([1, 1], 2).unwrap();
        for delay in [100, 150] {
            frames.push([255; 4], Duration::from_millis(delay)).unwrap();
        }
        frames.finish(repeat).unwrap()
    }

    #[test]
    fn two_loops_and_a_cursor_sweep_reuse_the_same_bake() {
        let source = clip(source::Repeat::Infinite);
        let mut state = State::default();
        let mut still = State::default();
        let start = Instant::now();
        let ms = Duration::from_millis;
        for tick in 0..=50 {
            let time = tick * 10;
            let now = start + ms(time);
            let position = Point::new(90.0 + tick as f32, 75.0);
            let event = Event::Mouse(mouse::Event::CursorMoved { position });
            let cursor = mouse::Cursor::Available(position);
            let current = source.clone();
            let settings = glyphs(&current).playback(true).lens(true).motion;
            state.update(settings, &event, BOUNDS, cursor, &VIEW);
            assert_eq!(state.offset.cursor, cursor.position_in(BOUNDS));
            let request = state.update(settings, &redraw(now), BOUNDS, cursor, &VIEW);
            let index = usize::from(time % 250 >= 100);
            let end = time / 250 * 250 + [100, 250][index];
            assert_eq!(request, RedrawRequest::At(start + ms(end)));
            assert_eq!(state.offset.frame, index);
            assert_eq!(state.source, Some(source.id()));
            assert!(std::ptr::eq(current.pixels(), source.pixels()));
            assert_eq!(
                still.update(glyphs(&source).motion, &redraw(now), BOUNDS, cursor, &VIEW),
                RedrawRequest::Wait
            );
            assert_eq!(still.offset.frame, 0);
        }
    }

    #[test]
    fn pause_preserves_the_remaining_delay_and_drift_uses_the_earlier_deadline() {
        let source = clip(source::Repeat::Infinite);
        let settings = glyphs(&source).playback(true).motion;
        let reduced = Settings {
            reduced: true,
            ..settings
        };
        let drift = Settings {
            drift: true,
            ..settings
        };
        let mut state = State::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut send = |settings, ms, viewport: Rectangle| {
            let request = state.update(settings, &redraw(at(ms)), BOUNDS, CURSOR, &viewport);
            (state.offset.frame, request)
        };
        assert_eq!(send(drift, 0, VIEW), (0, RedrawRequest::At(at(33))));
        assert_eq!(send(drift, 90, VIEW), (0, RedrawRequest::At(at(100))));
        assert_eq!(send(settings, 1410, VIEW), (1, RedrawRequest::At(at(1500))));
        assert_eq!(
            send(settings, 1420, Rectangle::default()),
            (1, RedrawRequest::Wait)
        );
        assert_eq!(send(settings, 5500, VIEW), (1, RedrawRequest::At(at(5590))));
        assert_eq!(send(reduced, 5530, VIEW), (1, RedrawRequest::Wait));
        assert_eq!(send(settings, 8600, VIEW), (1, RedrawRequest::At(at(8690))));
        assert_eq!(send(settings, 8690, VIEW), (0, RedrawRequest::At(at(8790))));
    }

    #[test]
    fn playback_resumes_in_place_after_rebuilds_and_independent_drift() {
        let source = clip(source::Repeat::Finite(1));
        let playing = glyphs(&source).playback(true).motion;
        let mut state = State::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        state.update(playing, &redraw(start), BOUNDS, CURSOR, &VIEW);
        state.update(playing, &redraw(at(160)), BOUNDS, CURSOR, &VIEW);

        let rebuilt = source.clone();
        let paused = glyphs(&rebuilt).playback(false).motion;
        state.select(paused);
        assert_eq!(state.offset.frame, 1);
        assert_eq!(state.playback.last, None);
        for event in [redraw(at(250)), Event::Mouse(mouse::Event::CursorEntered)] {
            let request = state.update(paused, &event, BOUNDS, CURSOR, &VIEW);
            assert_eq!(request, RedrawRequest::Wait);
        }

        let drift = glyphs(&rebuilt).drift(true).playback(false).motion;
        for ms in [500, 533] {
            let request = state.update(drift, &redraw(at(ms)), BOUNDS, CURSOR, &VIEW);
            assert_eq!(request, RedrawRequest::At(at(ms + 33)));
            assert_eq!(state.offset.frame, 1);
        }
        assert_ne!(state.offset.drift, Vector::ZERO);
        assert_eq!(state.playback.elapsed, Duration::from_millis(160));

        let mut resume = |ms| {
            let request = state.update(playing, &redraw(at(ms)), BOUNDS, CURSOR, &VIEW);
            (state.offset.frame, request)
        };
        assert_eq!(resume(1000), (1, RedrawRequest::At(at(1090))));
        assert_eq!(resume(1090), (0, RedrawRequest::At(at(1190))));
        assert_eq!(resume(1190), (1, RedrawRequest::Wait));
    }

    #[test]
    fn stopped_clips_stay_idle_and_source_changes_restart_at_zero() {
        let once = clip(source::Repeat::Finite(0));
        let other = clip(source::Repeat::Infinite);
        let still = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let mut state = State::default();
        let start = Instant::now();
        let mut send = |settings, ms| {
            let event = redraw(start + Duration::from_millis(ms));
            let request = state.update(settings, &event, BOUNDS, CURSOR, &VIEW);
            (state.offset.frame, request)
        };
        let playing = glyphs(&once).playback(true).motion;
        assert_eq!(send(playing, 0).0, 0);
        assert_eq!(send(playing, 100), (1, RedrawRequest::Wait));
        assert_eq!(send(glyphs(&once).motion, 200), (1, RedrawRequest::Wait));
        assert_eq!(send(playing, 1100), (1, RedrawRequest::Wait));
        assert_eq!(send(glyphs(&other).motion, 1150), (0, RedrawRequest::Wait));
        let next = glyphs(&other).playback(true).motion;
        assert_eq!(send(next, 1200).0, 0);
        assert_eq!(send(next, 1350).0, 1);
        assert_eq!(
            send(glyphs(&still).playback(true).motion, 1400),
            (0, RedrawRequest::Wait)
        );
    }
}
