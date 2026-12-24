//! Pen and touch: which pointer events reach the
//! tools, two-finger pinch-zoom and pan, long-press as the secondary action,
//! and palm rejection. Pure: the canvas feeds raw pointer events with their
//! `pointerId` and `pointerType`; [`Gestures`] routes each one.
//!
//! * **Mouse** events always go to the tools.
//! * **Pen**: hover is supported (the tools see `pointermove` without a
//!   button and hit with the pen radius, 20 px); pressure is ignored. While a
//!   pen is down, or was seen in the last [`PEN_GRACE_MS`], every touch is a
//!   palm and is ignored (K2); a pen that lands while a finger is editing
//!   cancels the finger's gesture.
//! * **Touch**: one finger edits (44 px targets, Voronoi below 44 px cells,
//!   10 px drag threshold — [`PointerKind`]); a second finger cancels the
//!   first finger's gesture and starts a pinch: the zoom follows the ratio of
//!   finger distances about their midpoint and the midpoint's motion pans
//!   (two-finger pan). Further fingers are ignored. A finger or pen held
//!   still for [`LONG_PRESS_MS`] is a long press: its tool gesture is
//!   cancelled and the secondary action runs (clear the Break, or the
//!   context menu).

use std::collections::BTreeSet;

use super::geometry::P2;
use super::grid_tool::PointerKind;

/// A finger or pen held this long without moving is a long press.
pub const LONG_PRESS_MS: f64 = 500.0;
/// Touches within this long of the last pen event are palms.
pub const PEN_GRACE_MS: f64 = 600.0;

impl PointerKind {
    /// The kind of a DOM `pointerType` (`"mouse"`, `"touch"`, `"pen"`;
    /// anything else is treated as a mouse).
    pub fn from_dom(s: &str) -> PointerKind {
        match s {
            "touch" => PointerKind::Touch,
            "pen" => PointerKind::Pen,
            _ => PointerKind::Mouse,
        }
    }
}

/// Where one raw pointer event goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    /// To the tools (the single-pointer reducers).
    Tool,
    /// To the tools, after cancelling the gesture in progress (a pen landed
    /// while a finger was editing).
    CancelThenTool,
    /// Nowhere: a palm, a third finger, or the end of a consumed press.
    Ignore,
    /// A second finger: cancel the tool gesture; a pinch begins.
    PinchStart,
    /// The pinch moved: zoom by `scale` about `centre` (canvas px) after
    /// panning by `pan` px.
    Pinch {
        /// The fingers' midpoint now.
        centre: P2,
        /// Ratio of finger distances since the last event.
        scale: f64,
        /// Motion of the midpoint since the last event.
        pan: P2,
    },
    /// The pinch ended (one finger lifted); the other finger stays inert.
    PinchEnd,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Touch {
    id: i32,
    px: P2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    id: i32,
    down_px: P2,
    t0: f64,
    kind: PointerKind,
    moved: bool,
}

/// The gesture recogniser's state.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Gestures {
    /// Fingers down that the recogniser tracks (at most two).
    touches: Vec<Touch>,
    /// A pinch is running (two fingers).
    pinching: bool,
    /// Ids whose remaining events are ignored (palms, extra fingers, the
    /// finger left after a pinch, a press consumed by a long press).
    ignored: BTreeSet<i32>,
    /// The pen is down.
    pen_down: bool,
    /// When the pen was last seen (hover or contact), ms.
    pen_seen: Option<f64>,
    /// The press that may become a long press.
    press: Option<Press>,
    /// The pointer whose events currently drive the tools.
    driver: Option<i32>,
}

impl Gestures {
    /// True while a pen is down or was seen within [`PEN_GRACE_MS`].
    pub fn pen_active(&self, t_ms: f64) -> bool {
        self.pen_down || self.pen_seen.is_some_and(|t| t_ms - t <= PEN_GRACE_MS)
    }

    /// True while two fingers pinch.
    pub fn pinching(&self) -> bool {
        self.pinching
    }

    fn centre_dist(&self) -> Option<(P2, f64)> {
        let [a, b] = self.touches.as_slice() else { return None };
        Some((P2::new((a.px.x + b.px.x) / 2.0, (a.px.y + b.px.y) / 2.0), a.px.dist(b.px)))
    }

    /// A pointer went down (primary contact or any button).
    pub fn down(&mut self, id: i32, kind: PointerKind, px: P2, t_ms: f64) -> Route {
        self.ignored.remove(&id);
        match kind {
            PointerKind::Mouse => {
                self.driver = Some(id);
                Route::Tool
            }
            PointerKind::Pen => {
                self.pen_down = true;
                self.pen_seen = Some(t_ms);
                self.press = Some(Press { id, down_px: px, t0: t_ms, kind, moved: false });
                // Palm rejection: fingers already down stop editing.
                let finger_driving = self.driver.is_some_and(|d| self.touches.iter().any(|t| t.id == d));
                for t in self.touches.drain(..) {
                    self.ignored.insert(t.id);
                }
                self.pinching = false;
                self.driver = Some(id);
                if finger_driving { Route::CancelThenTool } else { Route::Tool }
            }
            PointerKind::Touch => {
                if self.pen_active(t_ms) || self.touches.len() >= 2 {
                    self.ignored.insert(id);
                    return Route::Ignore;
                }
                self.touches.push(Touch { id, px });
                if self.touches.len() == 2 {
                    self.pinching = true;
                    self.press = None;
                    self.driver = None;
                    return Route::PinchStart;
                }
                self.press = Some(Press { id, down_px: px, t0: t_ms, kind, moved: false });
                self.driver = Some(id);
                Route::Tool
            }
        }
    }

    /// A pointer moved (with or without contact: a hovering pen or mouse).
    pub fn moved(&mut self, id: i32, kind: PointerKind, px: P2, t_ms: f64) -> Route {
        if kind == PointerKind::Pen {
            self.pen_seen = Some(t_ms);
        }
        if self.ignored.contains(&id) {
            return Route::Ignore;
        }
        if let Some(p) = self.press.as_mut().filter(|p| p.id == id)
            && px.dist(p.down_px) > p.kind.threshold_px()
        {
            p.moved = true;
        }
        if kind == PointerKind::Touch {
            if self.pinching {
                let Some((c0, d0)) = self.centre_dist() else { return Route::Ignore };
                let Some(t) = self.touches.iter_mut().find(|t| t.id == id) else { return Route::Ignore };
                t.px = px;
                let Some((c1, d1)) = self.centre_dist() else { return Route::Ignore };
                let scale = if d0 > 1.0 && d1 > 1.0 { d1 / d0 } else { 1.0 };
                return Route::Pinch { centre: c1, scale, pan: P2::new(c1.x - c0.x, c1.y - c0.y) };
            }
            if let Some(t) = self.touches.iter_mut().find(|t| t.id == id) {
                t.px = px;
            } else {
                // A finger the recogniser never saw go down (e.g. it started off the canvas).
                return Route::Ignore;
            }
        }
        Route::Tool
    }

    /// A pointer went up.
    pub fn up(&mut self, id: i32, kind: PointerKind, t_ms: f64) -> Route {
        if kind == PointerKind::Pen {
            self.pen_down = false;
            self.pen_seen = Some(t_ms);
        }
        if self.press.is_some_and(|p| p.id == id) {
            self.press = None;
        }
        if self.driver == Some(id) {
            self.driver = None;
        }
        let was_touch = self.touches.iter().position(|t| t.id == id);
        if let Some(i) = was_touch {
            self.touches.remove(i);
        }
        if self.ignored.remove(&id) {
            return Route::Ignore;
        }
        if was_touch.is_some() && self.pinching {
            self.pinching = false;
            // The other finger stays inert until it lifts.
            if let Some(t) = self.touches.first() {
                self.ignored.insert(t.id);
            }
            self.touches.clear();
            return Route::PinchEnd;
        }
        Route::Tool
    }

    /// The pointer was cancelled by the browser (`pointercancel`).
    pub fn cancel(&mut self, id: i32) -> Route {
        let was = self.driver == Some(id);
        self.touches.retain(|t| t.id != id);
        if self.press.is_some_and(|p| p.id == id) {
            self.press = None;
        }
        if self.pinching {
            self.pinching = false;
            for t in self.touches.drain(..) {
                self.ignored.insert(t.id);
            }
            return Route::PinchEnd;
        }
        self.ignored.remove(&id);
        if was {
            self.driver = None;
            Route::CancelThenTool
        } else {
            Route::Ignore
        }
    }

    /// The long-press timer of pointer `id` fired at `t_ms`: `Some(px)` when
    /// it is still down, has not moved past its drag threshold, is not part
    /// of a pinch and has been down for [`LONG_PRESS_MS`]; its remaining
    /// events are then ignored (the tap must not also cycle).
    pub fn long_press(&mut self, id: i32, t_ms: f64) -> Option<P2> {
        let p = self.press.filter(|p| p.id == id)?;
        if p.moved || self.pinching || t_ms - p.t0 < LONG_PRESS_MS - 1.0 {
            return None;
        }
        self.press = None;
        self.ignored.insert(id);
        if self.driver == Some(id) {
            self.driver = None;
        }
        Some(p.down_px)
    }

    /// True when a long press may start for this pointer (touch and pen).
    pub fn wants_timer(&self, id: i32) -> bool {
        self.press.is_some_and(|p| p.id == id && p.kind != PointerKind::Mouse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: PointerKind = PointerKind::Touch;
    const PEN: PointerKind = PointerKind::Pen;

    #[test]
    fn pointer_kinds_radii_and_thresholds() {
        assert_eq!(PointerKind::from_dom("touch"), PointerKind::Touch);
        assert_eq!(PointerKind::from_dom("pen"), PointerKind::Pen);
        assert_eq!(PointerKind::from_dom("mouse"), PointerKind::Mouse);
        assert_eq!(PointerKind::from_dom(""), PointerKind::Mouse);
        // Radii max(12, .35c) mouse, max(44, .45c) touch, max(20, .35c) pen.
        assert_eq!(PointerKind::Mouse.hit_radius_px(10.0), 12.0);
        assert_eq!(PointerKind::Touch.hit_radius_px(10.0), 44.0);
        assert_eq!(PointerKind::Pen.hit_radius_px(10.0), 20.0);
        assert_eq!(PointerKind::Mouse.hit_radius_px(100.0), 35.0);
        assert_eq!(PointerKind::Touch.hit_radius_px(200.0), 90.0);
        assert_eq!(PointerKind::Pen.hit_radius_px(100.0), 35.0);
        // Drag thresholds: 6 px mouse, 10 px touch and pen.
        assert_eq!(PointerKind::Mouse.threshold_px(), 6.0);
        assert_eq!(PointerKind::Touch.threshold_px(), 10.0);
        assert_eq!(PointerKind::Pen.threshold_px(), 10.0);
    }

    #[test]
    fn one_finger_edits_two_fingers_pinch_and_pan() {
        let mut g = Gestures::default();
        assert_eq!(g.down(1, T, P2::new(100.0, 100.0), 0.0), Route::Tool);
        assert_eq!(g.moved(1, T, P2::new(103.0, 100.0), 10.0), Route::Tool);
        assert_eq!(g.moved(1, T, P2::new(100.0, 100.0), 11.0), Route::Tool);
        assert_eq!(g.down(2, T, P2::new(200.0, 100.0), 20.0), Route::PinchStart);
        assert!(g.pinching());
        // Spread to double the distance, midpoint moves 50 px right.
        let r = g.moved(2, T, P2::new(300.0, 100.0), 30.0);
        let Route::Pinch { centre, scale, pan } = r else { panic!("{r:?}") };
        assert!((scale - 2.0).abs() < 1e-9, "{scale}");
        assert_eq!(centre, P2::new(200.0, 100.0));
        assert_eq!(pan, P2::new(50.0, 0.0));
        // Two-finger pan: both move by the same amount → scale 1, pan.
        let r = g.moved(1, T, P2::new(113.0, 110.0), 40.0);
        let Route::Pinch { scale, pan, .. } = r else { panic!("{r:?}") };
        assert!(scale < 1.0 && pan.x > 0.0 && pan.y > 0.0);
        // A third finger is ignored.
        assert_eq!(g.down(3, T, P2::new(0.0, 0.0), 50.0), Route::Ignore);
        assert_eq!(g.up(3, T, 51.0), Route::Ignore);
        // Lifting one finger ends the pinch; the other stays inert.
        assert_eq!(g.up(2, T, 60.0), Route::PinchEnd);
        assert_eq!(g.moved(1, T, P2::new(150.0, 150.0), 70.0), Route::Ignore);
        assert_eq!(g.up(1, T, 80.0), Route::Ignore);
        // And the next single finger edits again.
        assert_eq!(g.down(4, T, P2::new(10.0, 10.0), 90.0), Route::Tool);
    }

    #[test]
    fn palm_rejection_ignores_touch_while_a_pen_is_active() {
        let mut g = Gestures::default();
        assert_eq!(g.down(7, PEN, P2::new(50.0, 50.0), 0.0), Route::Tool);
        assert_eq!(g.down(1, T, P2::new(300.0, 300.0), 5.0), Route::Ignore, "palm while the pen is down");
        assert_eq!(g.moved(1, T, P2::new(310.0, 300.0), 6.0), Route::Ignore);
        assert_eq!(g.moved(7, PEN, P2::new(60.0, 50.0), 7.0), Route::Tool);
        assert_eq!(g.up(7, PEN, 8.0), Route::Tool);
        assert_eq!(g.up(1, T, 9.0), Route::Ignore);
        // Within the grace period after the pen lifts: still a palm.
        assert_eq!(g.down(2, T, P2::new(0.0, 0.0), 300.0), Route::Ignore);
        g.up(2, T, 301.0);
        // A hovering pen keeps it active too.
        assert_eq!(g.moved(7, PEN, P2::new(0.0, 0.0), 1000.0), Route::Tool);
        assert_eq!(g.down(3, T, P2::new(0.0, 0.0), 1200.0), Route::Ignore);
        g.up(3, T, 1201.0);
        // Long after: fingers edit again.
        assert_eq!(g.down(4, T, P2::new(0.0, 0.0), 5000.0), Route::Tool);
        // A pen landing while that finger edits cancels the finger's gesture.
        assert_eq!(g.down(8, PEN, P2::new(5.0, 5.0), 5010.0), Route::CancelThenTool);
        assert_eq!(g.up(4, T, 5020.0), Route::Ignore);
    }

    #[test]
    fn long_press_fires_once_for_a_still_finger_or_pen() {
        let mut g = Gestures::default();
        g.down(1, T, P2::new(10.0, 10.0), 0.0);
        assert!(g.wants_timer(1));
        assert_eq!(g.long_press(1, 200.0), None, "too early");
        g.moved(1, T, P2::new(14.0, 12.0), 300.0); // within 10 px
        assert_eq!(g.long_press(1, 500.0), Some(P2::new(10.0, 10.0)));
        // Consumed: the rest of the press is ignored, no tap follows.
        assert_eq!(g.up(1, T, 600.0), Route::Ignore);
        // Moving past the threshold cancels it.
        g.down(2, T, P2::new(10.0, 10.0), 1000.0);
        g.moved(2, T, P2::new(30.0, 10.0), 1100.0);
        assert_eq!(g.long_press(2, 1500.0), None);
        assert_eq!(g.up(2, T, 1600.0), Route::Tool);
        // A pinch is never a long press.
        g.down(3, T, P2::new(0.0, 0.0), 2000.0);
        g.down(4, T, P2::new(100.0, 0.0), 2001.0);
        assert_eq!(g.long_press(3, 2600.0), None);
        // Mice have no long press (they have a right button).
        let mut g = Gestures::default();
        g.down(9, PointerKind::Mouse, P2::default(), 0.0);
        assert!(!g.wants_timer(9));
        assert_eq!(g.long_press(9, 900.0), None);
        // Pens do.
        g.down(5, PEN, P2::default(), 1000.0);
        assert_eq!(g.long_press(5, 1500.0), Some(P2::default()));
    }

    #[test]
    fn cancel_ends_pinches_and_tool_gestures() {
        let mut g = Gestures::default();
        g.down(1, T, P2::default(), 0.0);
        assert_eq!(g.cancel(1), Route::CancelThenTool);
        g.down(2, T, P2::default(), 10.0);
        g.down(3, T, P2::new(50.0, 0.0), 11.0);
        assert_eq!(g.cancel(2), Route::PinchEnd);
        assert_eq!(g.moved(3, T, P2::new(60.0, 0.0), 12.0), Route::Ignore);
    }
}
