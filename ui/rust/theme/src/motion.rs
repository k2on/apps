//! How everything moves, for every platform: the one place a spring, a
//! fade, a flick or a press is written down (ui/docs/motion.md says when
//! each is used). The springs are said by stiffness and damping; Apple's
//! response is worked out from the stiffness ([`Motion::settle`]).

crate::tokens! {
    $
    /// How everything moves (ui/docs/motion.md): every spring, fade, flick and press.
    Motion motion_accessors {
        /// The one stiffness every move rides: a page, the player, a sheet, a row.
        stiffness: f32,
        /// The damping of a move nothing threw: arrives and stops.
        r#move: f32,
        /// The damping of a move a flick threw: its momentum spending itself.
        momentum: f32,
        /// The damping of how large a thing is and what of it shows: never past its size.
        size: f32,
        /// The stiffness of a fade, a hover, and the stand-in when motion is reduced.
        fade_stiffness: f32,
        /// Where a 0..1 progress counts as there.
        rest: f32,
        /// Where a move in pixels counts as there.
        rest_px: f32,
        /// The most a settle may take, in milliseconds.
        cap_ms: u64,
        /// A release at least this fast, a second, was a flick.
        flick: f32,
        /// How much of its speed a projected release keeps each millisecond.
        deceleration: f32,
        /// The same, for a release that decides an act: a skip, going back.
        snappy: f32,
        /// A sideways swipe at least this share of what was swiped, where it was going, skips.
        skip: f32,
        /// The most a back gesture's preview comes, as a share of what it previews.
        preview: f32,
        /// How much of the gesture brings the preview 63% of the way.
        give: f32,
        /// How small a pressed cover or chip gives.
        press: f32,
        /// The least a thing scales from when it enters.
        enter_scale: f32,
        /// How hard a drag past its edge pulls back: Apple's rubber band's constant.
        rubber_band: f32,
        /// How large a row held to be dragged grows.
        lift: f32,
        /// How far open a dialog is when the page under it is all the way dimmed.
        dim_lead: f32,
        /// The most a pinched photo grows, as a multiple of the size it is fitted at.
        zoom_max: f32,
        /// What a double tap zooms a photo to.
        zoom_tap: f32,
        /// How far a page or a step slides as it comes or goes, as a share of its width.
        shift: f32,
        /// How small a cover is drawn while what it plays is paused.
        paused_scale: f32,
        /// How far a thing that comes in where it stays rises as it comes: a nudge.
        rise: f32,
        /// How hard a scroll past its end is pulled: Gecko's resistance, 1/this of a pixel at the edge.
        band_resistance: f32,
        /// How many of Gecko's pixels of pull one trackpad pixel is.
        band_gain: f32,
        /// The most one move draws a band further, in pixels.
        band_step: f32,
        /// The stiffness a band springs back on: Firefox's overscroll spring.
        band_stiffness: f32,
        /// The damping a band springs back with: a touch over critically damped.
        band_damping: f32,
        /// The share of a release's speed a band springs back set off at.
        band_throw: f32,
        /// The fastest a band springs back set off, a second.
        band_fling_max: f32,
        /// Within this of the edge, in pixels, a band has sprung back.
        band_rest: f32,
        /// A coast slower than this, a second, has stopped.
        coast_stop: f32,
        /// A release slower than this, a second, does not coast.
        coast_min: f32,
        /// How far back a release's speed is read from its moves, in milliseconds.
        velocity_ms: u64,
        /// A pause this long between a drag's moves, in milliseconds, means it had stopped.
        velocity_gap_ms: u64,
        /// With no word from the system, a trackpad still this long has been let go, in milliseconds.
        lift_ms: u64,
        /// The same, while it is pulled past an end, in milliseconds.
        band_lift_ms: u64,
        /// A lift seen only by its stillness, slower than this share of the gesture's fastest, has run down by itself: no coast after it.
        coast_spent: f32,
        /// A move's response, Apple's period of the spring: 2π/√stiffness, in seconds.
        #[serde(default)]
        response: f32,
        /// A fade's response.
        #[serde(default)]
        fade_response: f32,
        /// A band's response as it springs back.
        #[serde(default)]
        band_response: f32,
    }
}

impl Motion {
    /// Work out the springs' responses from their stiffness, refusing a
    /// spring that would never move.
    pub fn settle(&mut self) -> Result<(), &'static str> {
        if !(self.stiffness > 0.0 && self.fade_stiffness > 0.0 && self.band_stiffness > 0.0) {
            return Err("a spring's stiffness is above nothing");
        }
        let response = |k: f32| 2.0 * std::f32::consts::PI / k.sqrt();
        self.response = response(self.stiffness);
        self.fade_response = response(self.fade_stiffness);
        self.band_response = response(self.band_stiffness);
        Ok(())
    }
}

/// A spring from rest to rest, sampled: how long it takes to come within
/// `rest` of where it goes, in ms, and where it is at 24 even steps of
/// that. The same spring as every toolkit's (unit mass, critically damped
/// or under); what the browser draws it by (CSS's `linear()`), since CSS
/// has no spring.
pub fn spring_samples(stiffness: f64, damping: f64, rest: f64) -> (i64, [f64; 24]) {
    let w = stiffness.sqrt();
    let x = |t: f64| {
        if damping >= 1.0 {
            1.0 - (1.0 + w * t) * (-w * t).exp()
        } else {
            let wd = w * (1.0 - damping * damping).sqrt();
            1.0 - (-damping * w * t).exp() * ((wd * t).cos() + damping * w / wd * (wd * t).sin())
        }
    };
    let (mut t, step, mut end) = (0.0, 0.001, 0.0);
    while t < 5.0 {
        if (1.0 - x(t)).abs() > rest {
            end = t;
        }
        t += step;
    }
    end += step;
    ((end * 1000.0).round() as i64, std::array::from_fn(|i| x(end * i as f64 / 24.0)))
}
