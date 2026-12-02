//! Two fingers sideways across a trackpad, as back and forward — the way a
//! browser has it: an arrow slides in from the edge the fingers pull from,
//! saying which way it would go, ever slower the further they pull, and
//! lights once the pull is far enough; and the page goes only when the
//! fingers let go past that point. Short of it, nothing happens. The page
//! itself stays where it is.
//!
//! A browser does this by itself — but only over a page that lets the wheel
//! through, and a canvas app takes every wheel event, so the gesture never
//! reaches the browser; on the desktop there is no browser at all. So the
//! app feeds the wheel here ([`Swipe::feed`]), asks for a frame clock while
//! [`Swipe::active`], and on each frame asks [`Swipe::tick`] whether the
//! fingers have let go — and where to.
//!
//! **Letting go is the fingers lifting.** A wheel event here carries only a
//! distance, no touch phase — but where the system says when the fingers
//! lift (Wayland, macOS), that arrives as a wheel event that moved nowhere,
//! and that is the gesture's end. Fingers held still are still down. Where
//! no such event has ever come (X11, a browser), a gesture ends when no event
//! has come for [`LET_GO`] instead. A trackpad that coasts after the fingers
//! lift keeps sending; whatever still arrives after a gesture ends is its
//! coast, and is spent until the wheel has been quiet for [`QUIET`].
//!
//! The arrow shows, and a gesture goes, only the ways there is somewhere to
//! go ([`Swipe::allow`]).
use iced::mouse::ScrollDelta;
use iced::time::{Duration, Instant};
use iced::widget::{container, stack};
use iced::{Alignment, Background, Element, Length, Padding};

use crate::motion::{Slide, Spring};
use crate::{glyphs, icon, theme};

/// How far sideways, in pixels of the fingers' travel, a pull goes before
/// letting go would move.
pub fn far() -> f32 {
    crate::layout_tokens::swipe_far()
}

/// How long the wheel is still before the fingers count as lifted, where
/// the system never says.
pub const LET_GO: Duration = Duration::from_millis(150);

/// How long the wheel is still before what arrives is a new gesture rather
/// than the last one coasting.
pub const QUIET: Duration = Duration::from_millis(300);

/// What the pull springs back on: the shared move ([`crate::motion::smooth()`]),
/// critically damped, from where it was drawn when the fingers lifted.
pub fn back() -> Spring {
    crate::motion::smooth()
}

/// The furthest the pull is drawn, however far the fingers go: the rubber
/// band's length, which the arrow slides in by half of.
pub fn stretch() -> f32 {
    crate::layout_tokens::swipe_stretch()
}

/// A line of a wheel that turns in lines, in pixels, as a browser counts it.
fn line() -> f32 {
    crate::layout_tokens::swipe_line()
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum State {
    #[default]
    Idle,
    /// The fingers are down: `x` is how far they have gone.
    Pulling { x: f32 },
    /// Let go at `x`, springing back from where that was drawn; what still
    /// arrives is the gesture coasting.
    Settling { x: f32, back: Slide },
}

/// One gesture, from the first sideways motion to the page settling.
#[derive(Debug, Default)]
pub struct Swipe {
    state: State,
    last: Option<Instant>,
    /// How far it has gone down, to tell a sideways pull from a scroll.
    y: f32,
    /// The fingers lifted since the last event.
    lifted: bool,
    /// The system has said when fingers lift, so only that ends a gesture.
    told: bool,
    /// Whether there is somewhere back, and somewhere forward.
    back: bool,
    forward: bool,
}

/// Pulled `x`, drawn: as far as the fingers at first, and ever less for
/// each pixel more, never past [`stretch()`] — a rubber band.
pub fn band(x: f32) -> f32 {
    x.signum() * stretch() * (1.0 - (-x.abs() / stretch()).exp())
}

impl Swipe {
    /// One wheel event.
    pub fn feed(&mut self, delta: ScrollDelta, now: Instant) {
        let (dx, dy) = match delta {
            ScrollDelta::Pixels { x, y } => (x, y),
            ScrollDelta::Lines { x, y } => (x * line(), y * line()),
        };
        // Moved nowhere: the fingers lifted. It is not motion, so it neither
        // starts a gesture nor keeps a coast going.
        if dx == 0.0 && dy == 0.0 {
            self.told = true;
            self.lifted = matches!(self.state, Pulling { .. });
            return;
        }
        self.lifted = false;
        let quiet = self.last.is_none_or(|t| now.duration_since(t) > QUIET);
        self.last = Some(now);
        match self.state {
            Settling { .. } if !quiet => {}
            Pulling { x } => {
                self.y += dy.abs();
                self.state = Pulling { x: x + dx };
            }
            _ => {
                self.y = dy.abs();
                self.state = Pulling { x: dx };
            }
        }
    }

    /// A frame: `Some(-1)` back or `Some(1)` forward when the fingers have
    /// just let go far enough sideways — fingers to the right are back, as a
    /// browser has it.
    pub fn tick(&mut self, now: Instant) -> Option<isize> {
        let let_go = match self.told {
            true => self.lifted,
            false => self.last.is_some_and(|t| now.duration_since(t) > LET_GO),
        };
        match self.state {
            Pulling { x } if let_go => {
                self.lifted = false;
                self.state = Settling {
                    x,
                    back: Slide::new(band(x), 0.0, now, back().or_instant()),
                };
                (self.armed_at(x)).then_some(Self::way(x))
            }
            Settling { back, .. } if !back.moving(now) && self.last.is_some_and(|t| now.duration_since(t) > QUIET) => {
                self.state = Idle;
                None
            }
            _ => None,
        }
    }

    /// Say which ways there is somewhere to go: an arrow is drawn, and a
    /// gesture goes, only those ways.
    pub fn allow(&mut self, back: bool, forward: bool) {
        self.back = back;
        self.forward = forward;
    }

    /// Fingers to the right are back, as a browser has it.
    fn way(x: f32) -> isize {
        if x > 0.0 {
            -1
        } else {
            1
        }
    }

    fn open(&self, x: f32) -> bool {
        match Self::way(x) {
            -1 => self.back,
            _ => self.forward,
        }
    }

    fn armed_at(&self, x: f32) -> bool {
        x.abs() >= far() && x.abs() >= 2.0 * self.y && self.open(x)
    }

    /// Whether a gesture is under way, and so frames are wanted.
    pub fn active(&self) -> bool {
        self.state != Idle
    }

    /// How far the pull is drawn now, banded: right is positive.
    pub fn offset(&self, now: Instant) -> f32 {
        match self.state {
            Idle => 0.0,
            Pulling { x } if x.abs() < 2.0 * self.y || !self.open(x) => 0.0,
            Pulling { x } => band(x),
            Settling { back, .. } => back.at(now),
        }
    }

    /// Which way the arrow points and how far towards going it is, 0 to 1,
    /// and whether letting go now would go: `None` while there is no pull.
    pub fn arrow(&self) -> Option<(isize, f32, bool)> {
        match self.state {
            Pulling { x } if x.abs() >= 2.0 * self.y && x != 0.0 && self.open(x) => {
                Some((Self::way(x), (x.abs() / far()).min(1.0), self.armed_at(x)))
            }
            _ => None,
        }
    }
}

use State::{Idle, Pulling, Settling};

/// `page` with the swipe's arrow over it, at the edge the fingers pull
/// from: a circle sliding in and growing as the pull does, filled with the
/// accent once letting go would go. The page is not moved.
pub fn view<'a, M: 'a>(page: Element<'a, M>, swipe: &Swipe, now: Instant) -> Element<'a, M> {
    // The page is always the stack's first child, arrow or not: a widget's
    // state is kept by where it sits in the tree, so wrapping it only while
    // there is an arrow would make it a new page — scrolled to the top — the
    // moment a pull began.
    let Some((by, progress, armed)) = swipe.arrow() else {
        return stack![page, iced::widget::Space::new()].into();
    };
    let off = swipe.offset(now);
    let side = 24.0 + 20.0 * progress;
    let glyph = if by < 0 { glyphs::BACK } else { glyphs::CHEVRON };
    let mark = icon::tinted(glyph, side * 0.5, move |p| match armed {
        true => p.primary.base.text,
        false => p.background.base.text.scale_alpha(0.4 + 0.5 * progress),
    });
    let disc = container(mark)
        .width(Length::Fixed(side))
        .height(Length::Fixed(side))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |t| {
            let p = theme::of(t);
            container::Style {
                background: Some(Background::Color(match armed {
                    true => p.primary.base.color,
                    false => p.background.strong.color.scale_alpha(0.6 + 0.4 * progress),
                })),
                border: iced::border::rounded(side / 2.0),
                ..container::Style::default()
            }
        });
    // In from the edge as the band stretches: half of it.
    let inset = (off.abs() / 2.0 - side / 2.0).max(4.0);
    let place = container(disc)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Alignment::Center)
        .align_x(if by < 0 { Alignment::Start } else { Alignment::End })
        .padding(Padding {
            left: if by < 0 { inset } else { 0.0 },
            right: if by > 0 { inset } else { 0.0 },
            ..Padding::ZERO
        });
    stack![page, place].into()
}
