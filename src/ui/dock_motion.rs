//! Keep the drag thresholds fixed at press time, even as neighboring slots move.
use super::dock_layout::DockLayoutSnapshot;
use crate::{
    config::Config,
    core::{
        animation::Spring1D,
        dock_layout_config::{self as modules, DockModuleToken as Token},
        dock_state::DockTarget,
        geometry::RectF,
    },
};

pub struct ModuleDrag {
    pub token: Token,
    order: Vec<Token>,
    slots: Vec<(Token, f32)>,
    pub x: f32,
    offset: f32,
}
impl ModuleDrag {
    pub fn start(
        c: &Config,
        layout: &DockLayoutSnapshot,
        target: DockTarget,
        x: f32,
    ) -> Option<Self> {
        let token = Token::from_target(target);
        if token == Token::Apps {
            return None;
        }
        let order = modules::order(c);
        let slots = order
            .iter()
            .filter_map(|&t| Some((t, layout.module_rect(t)?.center_x())))
            .collect();
        let center = layout.module_rect(token)?.center_x();
        Some(Self {
            token,
            order,
            slots,
            x: center,
            offset: center - x,
        })
    }
    pub fn position(&mut self, x: f32) -> Vec<Token> {
        self.x = x + self.offset;
        let mut to = self.token;
        if let Some(i) = self.slots.iter().position(|s| s.0 == self.token) {
            for (j, &(token, center)) in self.slots.iter().enumerate() {
                if j < i && self.x <= center {
                    to = token;
                    break;
                }
                if j > i && self.x >= center {
                    to = token;
                }
            }
        }
        modules::moved(&self.order, self.token, to)
    }
}

/// Only retain the last layout during a transition.
pub struct Reflow {
    before: DockLayoutSnapshot,
    sources: Option<Vec<Option<usize>>>,
    leaving: Vec<(String, String, RectF)>,
    spring: Spring1D,
}
impl Reflow {
    pub fn new(before: &DockLayoutSnapshot) -> Self {
        let mut spring = Spring1D::new(0., 36., 0.002);
        spring.set_target(1.);
        Self {
            before: before.clone(),
            sources: None,
            leaving: Vec::new(),
            spring,
        }
    }
    pub fn reconcile(
        before: &DockLayoutSnapshot,
        old: &[(String, String)],
        items: &[crate::core::dock_state::DockItem],
    ) -> Self {
        let mut flow = Self::new(before);
        let sources: Vec<_> = items
            .iter()
            .map(|item| old.iter().position(|(key, _)| key == item.key()))
            .collect();
        flow.leaving = old
            .iter()
            .zip(&before.icons)
            .enumerate()
            .filter(|(i, _)| !sources.contains(&Some(*i)))
            .map(|(_, ((key, name), r))| (key.clone(), name.clone(), *r))
            .collect();
        flow.sources = Some(sources);
        flow
    }
    pub fn tick(&mut self, dt: f32) -> bool {
        self.spring.tick(dt);
        !self.spring.is_settled()
    }
    pub fn apply(&self, layout: &mut DockLayoutSnapshot) {
        let old = &self.before;
        let t = 1. - self.spring.value();
        let blend = |a: &mut RectF, b: RectF| {
            a.x += (b.x - a.x) * t;
            a.w += (b.w - a.w) * t;
        };
        if layout.groups.len() == old.groups.len() {
            for (a, b) in layout.groups.iter_mut().zip(&old.groups) {
                blend(a, *b);
            }
        } else {
            // Divide the previous extent in the same proportions as the new
            // groups so a split opens from one shared edge.
            let origin = old.bounds();
            let dest = layout.bounds();
            let total = layout.groups.iter().map(|g| g.w).sum::<f32>().max(1.);
            let mut x = origin.x;
            for a in &mut layout.groups {
                let w = origin.w * a.w / total;
                blend(a, RectF { x, w, ..dest });
                x += w;
            }
        }
        for (a, b) in layout.dividers.iter_mut().zip(&old.dividers) {
            a.x += (b.x - a.x) * t;
        }
        for (i, a) in layout.icons.iter_mut().enumerate() {
            let from = self
                .sources
                .as_ref()
                .map_or(Some(i), |sources| sources.get(i).copied().flatten());
            if let Some(b) = from.and_then(|i| old.icons.get(i)) {
                a.x += (b.x - a.x) * t;
            }
        }
        for (key, name, r) in &self.leaving {
            let shrink = r.w * 0.28 * (1. - t);
            layout
                .leaving
                .push((key.clone(), name.clone(), r.inset(shrink, shrink), t));
        }
        for (dot, icon) in layout.dots.iter_mut().zip(&layout.icons) {
            if let Some(d) = dot {
                d.cx = icon.center_x();
            }
        }
        for token in modules::DEFAULT {
            let Some(target) = token.target() else {
                continue;
            };
            if let (Some(a), Some(b)) = (layout.target_rect(target), old.target_rect(target)) {
                translate(
                    layout,
                    target,
                    (b.center_x() - a.center_x()) * t,
                    (b.y - a.y) * t,
                );
            }
        }
    }
}
fn translate(layout: &mut DockLayoutSnapshot, target: DockTarget, dx: f32, dy: f32) {
    let shift = |r: &mut RectF| {
        r.x += dx;
        r.y += dy;
    };
    if target == DockTarget::Launcher {
        if let Some(slot) = layout.launcher.as_mut() {
            shift(slot);
        }
    } else if let Some(z) = layout
        .island
        .iter_mut()
        .flat_map(|i| &mut i.zones)
        .find(|z| z.target == target)
    {
        shift(&mut z.area);
        z.content.iter_mut().for_each(shift);
    }
}
pub fn lift(layout: &mut DockLayoutSnapshot, drag: &ModuleDrag, share: f32) {
    let Some(t) = drag.token.target() else { return };
    if let Some(source) = layout.target_rect(t) {
        let s = layout.scale;
        let mut rect = source;
        rect.w = rect.w.max(56. * s);
        rect.h = layout.pill.h - 6. * s;
        rect.x = drag.x - rect.w / 2.;
        rect.y = layout.pill.y + (3. - 7. * share) * s;
        translate(layout, t, drag.x - source.center_x(), -7. * share * s);
        layout.lifted = Some(rect);
        layout.tooltip = None;
    }
}
