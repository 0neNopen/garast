//! The ink for each place of a wide pane. Several windows are behind it, some of them white
//! and others black, and one ink for all of it would be lost above half of them.

use std::rc::Rc;

use crate::core::contrast::{AutoInk, LightMap};
use crate::core::dock_state::DockTarget;
use crate::core::geometry::{RectF, RectPx};
use crate::ui::compositor::Canvas;
use crate::ui::dock_layout::DockLayoutSnapshot;
use crate::ui::painter::Painter;
use crate::ui::theme::Ink;

pub struct Tones {
    /// `None` if the ink does not follow the light, or nothing was seen yet.
    pub light: Option<Rc<LightMap>>,
    /// The light one and the dark one.
    pub inks: [Ink; 2],
    /// Where the window is on the screen, in pixels.
    pub origin: (i32, i32),
    pub dpi_scale: f32,
}

impl Tones {
    /// The ink that can be read at a place, in window DIPs.
    fn ink(&self, place: &RectF) -> Option<Ink> {
        let place: RectPx = place.to_px(self.dpi_scale);
        let place = place.offset(self.origin.0, self.origin.1);
        let is_dark = self.light.as_ref()?.wants_dark_ink(&place)?;
        Some(self.inks[usize::from(is_dark)])
    }

    /// Draws with that ink. Without one, it is that of the whole pane.
    pub fn draw(&self, canvas: &mut Canvas, place: &RectF, draw: impl FnOnce(&mut Painter)) {
        let ink = self.ink(place).unwrap_or(canvas.ink());
        let scale = canvas.scale();
        canvas.with(ink, scale, |canvas| draw(&mut Painter::new(canvas)));
    }
}

/// Only the small fade states survive an observation. The screen map is
/// consumed once and released before the next animation frame.
#[derive(Default)]
pub struct DockTones(Vec<Option<AutoInk>>);

impl DockTones {
    fn index(target: DockTarget) -> usize {
        match target {
            DockTarget::Launcher => 0,
            DockTarget::Tray => 1,
            DockTarget::Controls => 2,
            DockTarget::NetSpeed => 3,
            DockTarget::Battery => 4,
            DockTarget::Clock => 5,
            DockTarget::App(i) => 6 + i,
        }
    }

    fn sample(&mut self, target: DockTarget, map: &LightMap, rect: RectPx, at_once: bool) -> bool {
        let Some(value) = map.across(&rect) else {
            return false;
        };
        let index = Self::index(target);
        if index >= self.0.len() {
            self.0.resize(index + 1, None);
        }
        let first = self.0[index].is_none();
        let ink = self.0[index].get_or_insert_with(AutoInk::default);
        ink.see(value, at_once || first) || first
    }

    pub fn observe(
        &mut self,
        layout: &DockLayoutSnapshot,
        map: &LightMap,
        origin: (i32, i32),
        dpi: f32,
        at_once: bool,
    ) -> bool {
        self.0.truncate(6 + layout.icons.len());
        let mut changed = false;
        let mut update = |target, rect: &RectF| {
            let part = rect.to_px(dpi).offset(origin.0, origin.1);
            changed |= self.sample(target, map, part, at_once);
        };
        if let Some(place) = &layout.launcher {
            update(DockTarget::Launcher, place);
        }
        for (i, icon) in layout.rest_icons.iter().enumerate() {
            update(DockTarget::App(i), icon);
        }
        for zone in layout.island.iter().flat_map(|x| &x.zones) {
            update(zone.target, &zone.area);
        }
        changed
    }

    pub fn needs_animation_tick(&self) -> bool {
        self.0.iter().flatten().any(AutoInk::needs_animation_tick)
    }
    pub fn tick(&mut self, dt: f32) {
        for ink in self.0.iter_mut().flatten() {
            ink.tick(dt);
        }
    }
    pub fn share(&self, target: DockTarget) -> Option<f32> {
        self.0
            .get(Self::index(target))?
            .as_ref()
            .map(AutoInk::share)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_zones_use_independent_ink_and_ignore_covered_cells() {
        let mut zones = DockTones::default();
        let mut see = |target, x, light: f32| {
            let map = LightMap::new(
                RectPx::new(100, 80, 164, 92),
                4,
                vec![0.02, -1., light, 0.92],
            );
            zones.sample(target, &map, RectPx::new(x, 100, x + 16, 152), true);
            zones.share(target)
        };
        for target in [DockTarget::Launcher, DockTarget::App(0)] {
            assert_eq!(see(target, 100, 0.9), Some(0.));
        }
        for target in [
            DockTarget::Tray,
            DockTarget::Controls,
            DockTarget::NetSpeed,
            DockTarget::Battery,
            DockTarget::Clock,
            DockTarget::App(1),
        ] {
            assert_eq!(see(target, 132, 0.9), Some(1.));
            assert_eq!(see(target, 132, 0.5), Some(1.));
            assert_eq!(see(target, 116, 0.1), Some(1.));
        }
        assert_eq!(zones.share(DockTarget::Launcher), Some(0.));
        assert_eq!(zones.share(DockTarget::App(0)), Some(0.));
    }

    #[test]
    fn each_place_has_the_ink_that_can_be_read_there() {
        let area = RectPx::new(100, 300, 420, 332);
        // White on the left half, black on the right one.
        let cells = (0..40).map(|cell| if cell % 20 < 10 { 0.9 } else { 0.02 });
        let mut tones = Tones {
            light: Some(Rc::new(LightMap::new(area, 20, cells.collect()))),
            inks: [Ink::LIGHT, Ink::DARK],
            origin: (100, 300),
            dpi_scale: 2.0,
        };
        let [left, right] = [10.0, 100.0].map(|x| RectF::new(x, 2.0, 40.0, 10.0));
        assert_eq!(tones.ink(&left), Some(Ink::DARK));
        assert_eq!(tones.ink(&right), Some(Ink::LIGHT));
        assert_eq!(tones.ink(&RectF::new(900.0, 0.0, 9.0, 9.0)), None);
        tones.light = None;
        assert_eq!(tones.ink(&left), None);
    }
}
