use eframe::egui::{self, Pos2, Rect};
use glam::{Mat4, Quat, Vec3};

#[derive(Clone, Copy)]
pub struct Pose {
    pub center: Vec3,
    pub distance: f32,
    yaw: f32,
    pitch: f32,
}
impl Pose {
    pub fn front(center: Vec3, distance: f32) -> Self {
        Self {
            center,
            distance,
            yaw: 0.,
            pitch: 0.,
        }
    }
    #[cfg(test)]
    pub fn looking_at(eye: Vec3, center: Vec3) -> Self {
        let delta = eye - center;
        Self {
            center,
            distance: delta.length(),
            yaw: delta.x.atan2(delta.z),
            pitch: -delta.normalize().y.asin(),
        }
    }
    fn rotation(self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }
    pub fn eye(self) -> Vec3 {
        self.center + self.rotation() * Vec3::Z * self.distance
    }
    pub fn vp(self, rect: Rect) -> Mat4 {
        Mat4::perspective_rh(0.66, rect.aspect_ratio(), 0.05, 1000.)
            * Mat4::look_at_rh(self.eye(), self.center, self.rotation() * Vec3::Y)
    }
}
pub fn screen(vp: Mat4, r: Rect, p: Vec3) -> Option<Pos2> {
    let q = vp * p.extend(1.);
    (q.w > 0. && q.z > 0.)
        .then(|| r.center() + egui::vec2(q.x * r.width(), -q.y * r.height()) * (0.5 / q.w))
}
pub struct Camera {
    pub now: Pose,
    pub goal: Pose,
}
impl Camera {
    pub fn new(p: Pose) -> Self {
        Self { now: p, goal: p }
    }
    pub fn settled(&self) -> bool {
        self.now.center.distance(self.goal.center) < 0.001
            && (self.now.distance - self.goal.distance).abs() < 0.001
            && (self.now.yaw - self.goal.yaw).abs() < 0.0001
            && (self.now.pitch - self.goal.pitch).abs() < 0.0001
    }
    pub fn update(&mut self, resp: &egui::Response, dt: f32) {
        let t = 1. - (-dt * 10.).exp();
        let g = &mut self.goal;
        let d = resp.drag_delta();
        let gesture = resp.ctx.input(|i| i.multi_touch()).filter(|touch| {
            resp.rect.contains(touch.start_pos)
                && (resp.dragged() || resp.hovered() || resp.is_pointer_button_down_on())
        });
        if let Some(touch) = gesture {
            let pan = touch.translation_delta;
            g.distance = (g.distance / touch.zoom_delta.max(0.01)).clamp(0.4, 650.);
            g.center += g.rotation()
                * Vec3::new(-pan.x, pan.y, 0.)
                * (0.685 * g.distance / resp.rect.height());
        } else if resp.dragged_by(egui::PointerButton::Primary) {
            g.yaw -= d.x * 0.008;
            g.pitch += d.y * 0.008;
        } else if resp.dragged() {
            g.center +=
                g.rotation() * Vec3::new(-d.x, d.y, 0.) * (0.685 * g.distance / resp.rect.height());
        }
        if resp.hovered() {
            let wheel = resp.ctx.input(|i| i.smooth_scroll_delta.y);
            g.distance = (g.distance * (-wheel * 0.003).exp()).clamp(0.4, 650.);
        }
        self.now.center = self.now.center.lerp(g.center, t);
        self.now.distance += (g.distance - self.now.distance) * t;
        self.now.yaw += (g.yaw - self.now.yaw) * t;
        self.now.pitch += (g.pitch - self.now.pitch) * t;
    }
}
