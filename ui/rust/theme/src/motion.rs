//! How everything moves, for every platform: the one place a spring, a
//! fade, a flick or a press is written down (ui/docs/motion.md says when
//! each is used). The springs are said by stiffness and damping; Apple's
//! response is worked out from the stiffness ([`Motion::settle`]).

crate::tokens! {
    /// How everything moves (ui/docs/motion.md): every spring, fade, flick and press.
    Motion {
        /// The one stiffness every move rides: a page, the player, a sheet, a row.
        stiffness: f32 = 700.0,
        /// The damping of a move nothing threw: arrives and stops.
        r#move: f32 = 1.0,
        /// The damping of a move a flick threw: its momentum spending itself.
        momentum: f32 = 0.8,
        /// The damping of how large a thing is and what of it shows: never past its size.
        size: f32 = 1.0,
        /// The stiffness of a fade, a hover, and the stand-in when motion is reduced.
        fade_stiffness: f32 = 2500.0,
        /// Where a 0..1 progress counts as there.
        rest: f32 = 0.0005,
        /// Where a move in pixels counts as there.
        rest_px: f32 = 0.5,
        /// The most a settle may take, in milliseconds.
        cap_ms: u64 = 450,
        /// A release at least this fast, a second, was a flick.
        flick: f32 = 500.0,
        /// How much of its speed a projected release keeps each millisecond.
        deceleration: f32 = 0.998,
        /// The same, for a release that decides an act: a skip, going back.
        snappy: f32 = 0.99,
        /// A sideways swipe at least this share of what was swiped, where it was going, skips.
        skip: f32 = 0.25,
        /// The most a back gesture's preview comes, as a share of what it previews.
        preview: f32 = 0.1,
        /// How much of the gesture brings the preview 63% of the way.
        give: f32 = 0.12,
        /// How small a pressed cover or chip gives.
        press: f32 = 0.97,
        /// The least a thing scales from when it enters.
        enter_scale: f32 = 0.95,
        /// How hard a drag past its edge pulls back: Apple's rubber band's constant.
        rubber_band: f32 = 0.55,
        /// How large a row held to be dragged grows.
        lift: f32 = 1.02,
        /// How far open a dialog is when the page under it is all the way dimmed.
        dim_lead: f32 = 0.75,
        /// The most a pinched photo grows, as a multiple of the size it is fitted at.
        zoom_max: f32 = 4.0,
        /// What a double tap zooms a photo to.
        zoom_tap: f32 = 2.5,
        /// How far a page or a step slides as it comes or goes, as a share of its width.
        shift: f32 = 0.2,
        /// How small a cover is drawn while what it plays is paused.
        paused_scale: f32 = 0.9,
        /// How far a thing that comes in where it stays rises as it comes: a nudge.
        rise: f32 = 8.0,
        /// How hard a scroll past its end is pulled: Gecko's resistance, 1/this of a pixel at the edge.
        band_resistance: f32 = 16.0,
        /// How many of Gecko's pixels of pull one trackpad pixel is.
        band_gain: f32 = 4.0,
        /// The most one move draws a band further, in pixels.
        band_step: f32 = 8.0,
        /// The stiffness a band springs back on: Firefox's overscroll spring.
        band_stiffness: f32 = 200.0,
        /// The damping a band springs back with: a touch over critically damped.
        band_damping: f32 = 1.1,
        /// The share of a release's speed a band springs back set off at.
        band_throw: f32 = 0.5,
        /// The fastest a band springs back set off, a second.
        band_fling_max: f32 = 10000.0,
        /// Within this of the edge, in pixels, a band has sprung back.
        band_rest: f32 = 1.0,
        /// A coast slower than this, a second, has stopped.
        coast_stop: f32 = 10.0,
        /// A release slower than this, a second, does not coast.
        coast_min: f32 = 125.0,
        /// How far back a release's speed is read from its moves, in milliseconds.
        velocity_ms: u64 = 100,
        /// A pause this long between a drag's moves, in milliseconds, means it had stopped.
        velocity_gap_ms: u64 = 40,
        /// With no word from the system, a trackpad still this long has been let go, in milliseconds.
        lift_ms: u64 = 50,
        /// The same, while it is pulled past an end, in milliseconds.
        band_lift_ms: u64 = 800,
        /// A lift seen only by its stillness, slower than this share of the gesture's fastest, has run down by itself: no coast after it.
        coast_spent: f32 = 0.25,
        /// A move's response, Apple's period of the spring: 2π/√stiffness, in seconds. Worked out, never given ([`Motion::settle`]).
        #[serde(default)]
        response: f32 = 0.237482,
        /// A fade's response.
        #[serde(default)]
        fade_response: f32 = 0.125664,
        /// A band's response as it springs back.
        #[serde(default)]
        band_response: f32 = 0.444288,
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
