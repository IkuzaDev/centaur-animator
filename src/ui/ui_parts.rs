use anim_studio::bodyparts;
use anim_studio::project::Project;
use eframe::egui;
use egui::{Color32, Pos2, Rect, Stroke, Vec2};
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Grab {
    Nothing,
    HeroObject(usize),
    Bone {
        hero: usize,
        bone: usize,
    },
    PropObject(usize),
    PropScale(usize),
    PropRotate(usize),
}
pub struct PartStage<'a> {
    pub project: &'a mut Project,
    pub texture: Option<&'a egui::TextureHandle>,
    pub selected_hero: &'a mut Option<usize>,
    pub selected_prop: &'a mut Option<usize>,
    pub selected_bone: &'a mut Option<(usize, usize)>,
    pub status: &'a mut String,
    pub dirty: &'a mut bool,
    pub show_handles: bool,
    pub show_bones: bool,
    pub pose_mode: bool,
    pub joint_move: bool,
    pub snap: bool,
    pub t: f32,
}
struct Xf {
    left: f32,
    top: f32,
    scale: f32,
}
impl Xf {
    fn to_screen(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.left + x * self.scale, self.top + y * self.scale)
    }
    fn from_screen(&self, p: Pos2) -> (f32, f32) {
        (
            (p.x - self.left) / self.scale,
            (p.y - self.top) / self.scale,
        )
    }
}
pub fn draw(ui: &mut egui::Ui, st: &mut PartStage) {
    let avail = ui.available_size();
    if avail.x < 60.0 || avail.y < 60.0 {
        return;
    }
    let pw = st.project.width as f32;
    let ph = st.project.height as f32;
    let scale = (avail.x / pw).min(avail.y / ph).max(0.05);
    let size = Vec2::new(pw * scale, ph * scale);
    let origin = ui.max_rect().center() - Vec2::new(size.x * 0.5, size.y * 0.5);
    let frame = Rect::from_min_size(origin, size);
    let xf = Xf {
        left: frame.left(),
        top: frame.top(),
        scale,
    };
    let resp = ui.allocate_rect(frame.expand(4.0), egui::Sense::click_and_drag());
    if let Some(payload) = resp.dnd_release_payload::<crate::AssetDrop>() {
        if let Some(pointer) = resp.interact_pointer_pos() {
            let (x, y) = xf.from_screen(pointer);
            match payload.as_ref() {
                crate::AssetDrop::Hero(name) => {
                    if let Some(preset) = anim_studio::heroes::all()
                        .into_iter()
                        .find(|p| p.name == name)
                    {
                        let hero_index = st.project.heroes.len();
                        st.project.heroes.push((preset.make)());
                        st.project
                            .hero_placements
                            .push(anim_studio::project::HeroPlacement {
                                hero_index,
                                x,
                                y,
                                scale: 1.16,
                                flip: false,
                                visible: true,
                            });
                        *st.selected_hero = Some(st.project.hero_placements.len() - 1);
                        *st.status = format!("{name} ditaruh pada titik drop");
                    }
                }
                crate::AssetDrop::Prop(prop_index) => {
                    st.project
                        .prop_placements
                        .push(anim_studio::project::PropPlacement {
                            prop_index: *prop_index,
                            x,
                            y,
                            scale: 1.0,
                            rotation: 0.0,
                            visible: true,
                            t_in: 0.0,
                            t_out: st.project.duration,
                        });
                    *st.selected_prop = Some(st.project.prop_placements.len() - 1);
                    *st.status = "Properti ditaruh pada titik drop".into();
                }
            }
            *st.dirty = true;
        }
    }
    let painter = ui.painter_at(frame.expand(120.0));
    painter.rect_filled(
        frame.translate(Vec2::new(3.0, 4.0)),
        2.0,
        Color32::from_black_alpha(60),
    );
    if let Some(tex) = st.texture {
        painter.image(
            tex.id(),
            frame,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        painter.rect_filled(frame, 2.0, Color32::from_rgb(239, 228, 203));
    }
    painter.rect_stroke(
        frame,
        2.0,
        Stroke::new(1.0, Color32::from_rgb(70, 62, 80)),
        egui::StrokeKind::Outside,
    );
    for (i, _) in st.project.hero_placements.iter().enumerate() {
        let Some(pl) = anim_studio::anim::placement_at(st.project, i, st.t) else {
            continue;
        };
        if !pl.visible {
            continue;
        }
        let Some(hero) = st.project.heroes.get(pl.hero_index) else {
            continue;
        };
        let w = 340.0 * pl.scale;
        let h = 660.0 * pl.scale;
        let r = Rect::from_min_max(
            xf.to_screen(pl.x - w * 0.5, pl.y - h),
            xf.to_screen(pl.x + w * 0.5, pl.y),
        );
        let sel = *st.selected_hero == Some(i);
        if st.show_handles && sel {
            painter.rect_stroke(
                r,
                2.0,
                Stroke::new(1.4, Color32::from_rgb(80, 200, 255)),
                egui::StrokeKind::Inside,
            );
            painter.text(
                Pos2::new(r.left(), r.top() - 10.0),
                egui::Align2::LEFT_BOTTOM,
                &hero.name,
                egui::FontId::proportional(11.0),
                Color32::from_rgb(150, 225, 255),
            );
        } else if st.show_handles {
            painter.rect_stroke(
                r,
                2.0,
                Stroke::new(0.7, Color32::from_rgba_unmultiplied(120, 160, 200, 70)),
                egui::StrokeKind::Outside,
            );
        }
    }
    if st.show_handles {
        for (i, _) in st.project.prop_placements.iter().enumerate() {
            let Some(prop) = st
                .project
                .props
                .get(st.project.prop_placements[i].prop_index)
            else {
                continue;
            };
            let Some((px, py, scale, rotation, flip)) = st.project.prop_transform_at(i, None, st.t)
            else {
                continue;
            };
            if !st.project.prop_placements[i].visible {
                continue;
            }
            let b = anim_studio::attachment::bounds(prop);
            let half_w = (b[2] - b[0]).max(40.0) * scale * 0.5;
            let half_h = (b[3] - b[1]).max(30.0) * scale * 0.5;
            let facing = if flip { -1.0 } else { 1.0 };
            let corner = |lx: f32, ly: f32| {
                let x = lx * facing;
                let (sin, cos) = rotation.sin_cos();
                xf.to_screen(px + x * cos - ly * sin, py + x * sin + ly * cos)
            };
            let corners = [
                corner(-half_w, -half_h),
                corner(half_w, -half_h),
                corner(half_w, half_h),
                corner(-half_w, half_h),
            ];
            let selected = *st.selected_prop == Some(i);
            let color = if selected {
                Color32::from_rgb(90, 215, 170)
            } else {
                Color32::from_rgba_unmultiplied(120, 160, 200, 80)
            };
            for k in 0..4 {
                painter.line_segment(
                    [corners[k], corners[(k + 1) % 4]],
                    Stroke::new(if selected { 1.4 } else { 0.7 }, color),
                );
            }
            if selected {
                let scale_handle = corners[2];
                let top = corners[1];
                let rotate_handle = Pos2::new(top.x, top.y - 18.0);
                painter.line_segment(
                    [top, rotate_handle],
                    Stroke::new(1.0, Color32::from_rgb(135, 175, 255)),
                );
                painter.circle_filled(scale_handle, 5.0, color);
                painter.circle_stroke(scale_handle, 5.0, Stroke::new(1.0, Color32::BLACK));
                painter.circle_filled(rotate_handle, 5.0, Color32::from_rgb(135, 175, 255));
                painter.circle_stroke(rotate_handle, 5.0, Stroke::new(1.0, Color32::BLACK));
            }
        }
    }
    if st.show_handles {
        for (i, placement) in st.project.prop_placements.iter().enumerate() {
            if !placement.visible {
                continue;
            }
            let Some(prop) = st.project.props.get(placement.prop_index) else {
                continue;
            };
            let Some((px, py, prop_scale, rotation, flip)) =
                st.project.prop_transform_at(i, None, st.t)
            else {
                continue;
            };
            let b = anim_studio::attachment::bounds(prop);
            let hw = (b[2] - b[0]).max(40.0) * prop_scale * 0.5;
            let hh = (b[3] - b[1]).max(30.0) * prop_scale * 0.5;
            let face = if flip { -1.0 } else { 1.0 };
            let point = |x: f32, y: f32| {
                let x = x * face;
                let (sin, cos) = rotation.sin_cos();
                xf.to_screen(px + x * cos - y * sin, py + x * sin + y * cos)
            };
            let corners = [
                point(-hw, -hh),
                point(hw, -hh),
                point(hw, hh),
                point(-hw, hh),
            ];
            let selected = *st.selected_prop == Some(i);
            let color = if selected {
                Color32::from_rgb(90, 215, 170)
            } else {
                Color32::from_rgba_unmultiplied(150, 170, 195, 55)
            };
            for k in 0..4 {
                painter.line_segment(
                    [corners[k], corners[(k + 1) % 4]],
                    Stroke::new(if selected { 1.4 } else { 0.7 }, color),
                );
            }
            if selected {
                let top = corners[1];
                let rotate = Pos2::new(top.x, top.y - 18.0);
                painter.line_segment(
                    [top, rotate],
                    Stroke::new(1.0, Color32::from_rgb(135, 175, 255)),
                );
                painter.circle_filled(corners[2], 5.0, color);
                painter.circle_stroke(corners[2], 5.0, Stroke::new(1.0, Color32::BLACK));
                painter.circle_filled(rotate, 5.0, Color32::from_rgb(135, 175, 255));
                painter.circle_stroke(rotate, 5.0, Stroke::new(1.0, Color32::BLACK));
            }
        }
    }
    if st.show_bones {
        for (pi, _) in st.project.hero_placements.iter().enumerate() {
            let Some(pl) = anim_studio::anim::placement_at(st.project, pi, st.t) else {
                continue;
            };
            if !pl.visible {
                continue;
            }
            let Some(hero) = st.project.heroes.get(pl.hero_index) else {
                continue;
            };
            let sk = &hero.skeleton;
            for (bi, b) in sk.bones.iter().enumerate() {
                if !b.visible || b.role == anim_studio::skeleton::BoneRole::Root {
                    continue;
                }
                let (ax, ay) = sk.world(bi);
                let (bx, by) = sk.bone_tip_world(bi);
                let facing = if pl.flip { -1.0 } else { 1.0 };
                let p0 = xf.to_screen(pl.x + ax * pl.scale * facing, pl.y + ay * pl.scale);
                let p1 = xf.to_screen(pl.x + bx * pl.scale * facing, pl.y + by * pl.scale);
                let is_sel = *st.selected_bone == Some((pi, bi));
                let col = if is_sel {
                    Color32::from_rgb(255, 214, 60)
                } else {
                    Color32::from_rgb(90, 220, 255)
                };
                let w = if is_sel { 3.0 } else { 2.0 };
                painter.line_segment(
                    [p0, p1],
                    Stroke::new(w + 2.0, Color32::from_black_alpha(210)),
                );
                painter.line_segment([p0, p1], Stroke::new(w, col));
                painter.circle_filled(p0, if is_sel { 6.0 } else { 5.0 }, Color32::BLACK);
                painter.circle_filled(p0, if is_sel { 4.5 } else { 3.5 }, col);
                if is_sel {
                    painter.circle_stroke(
                        p0,
                        6.5,
                        Stroke::new(1.2, Color32::from_rgb(255, 240, 160)),
                    );
                    painter.text(
                        p0 + Vec2::new(8.0, -8.0),
                        egui::Align2::LEFT_BOTTOM,
                        b.role.label(),
                        egui::FontId::proportional(10.5),
                        Color32::from_rgb(255, 226, 120),
                    );
                }
            }
        }
    }
    let pointer = ui.ctx().pointer_interact_pos();
    let mut grab = Grab::Nothing;
    if let Some(p) = pointer {
        if resp.hovered() || resp.dragged() {
            let (rx, ry) = xf.from_screen(p);
            grab = pick_at(
                st.project,
                &xf,
                rx,
                ry,
                p,
                st.show_handles,
                st.pose_mode,
                st.selected_prop.unwrap_or(usize::MAX),
                st.t,
            );
        }
    }
    let drag_id = ui.scope_id().with("stage_grab");
    if resp.drag_started() {
        if let Some(start) = ui.ctx().input(|i| i.pointer.press_origin()) {
            let (rx, ry) = xf.from_screen(start);
            grab = pick_at(
                st.project,
                &xf,
                rx,
                ry,
                start,
                st.show_handles,
                st.pose_mode,
                st.selected_prop.unwrap_or(usize::MAX),
                st.t,
            );
        }
        ui.ctx().data_mut(|data| data.insert_temp(drag_id, grab));
    }
    if resp.dragged() {
        grab = ui
            .ctx()
            .data(|data| data.get_temp::<Grab>(drag_id))
            .unwrap_or(Grab::Nothing);
    }
    if resp.drag_stopped() {
        ui.ctx().data_mut(|data| data.remove::<Grab>(drag_id));
    }
    let hover_cursor = match grab {
        Grab::Bone { .. } => egui::CursorIcon::Grab,
        Grab::HeroObject(_) | Grab::PropObject(_) => egui::CursorIcon::Move,
        Grab::PropScale(_) => egui::CursorIcon::ResizeNwSe,
        Grab::PropRotate(_) => egui::CursorIcon::Crosshair,
        Grab::Nothing => egui::CursorIcon::Default,
    };
    if resp.drag_started() || resp.clicked() {
        match grab {
            Grab::Bone { hero, bone } => {
                *st.selected_hero = Some(hero);
                *st.selected_bone = Some((hero, bone));
                *st.selected_prop = None;
                let sk = &st.project.heroes[st.project.hero_placements[hero].hero_index].skeleton;
                *st.status = format!(
                    "{} dipilih — gunakan Geser / IK atau Putar di panel bawah",
                    sk.bones[bone].role.label()
                );
            }
            Grab::HeroObject(i) => {
                *st.selected_hero = Some(i);
                *st.selected_prop = None;
                *st.selected_bone = None;
            }
            Grab::PropObject(i) | Grab::PropScale(i) | Grab::PropRotate(i) => {
                *st.selected_prop = Some(i);
                *st.selected_hero = None;
                *st.selected_bone = None;
            }
            _ => {}
        }
    }
    if resp.dragged() {
        if let Some(p) = pointer {
            let (rx, ry) = xf.from_screen(p);
            let delta = ui.ctx().input(|i| i.pointer.delta()) / xf.scale;
            match grab {
                Grab::Bone { hero, bone } => {
                    let pl = anim_studio::anim::placement_at(st.project, hero, st.t).unwrap();
                    let hidx = pl.hero_index;
                    let (lx, ly) = (rx - pl.x, ry - pl.y);
                    let nx = lx / pl.scale * if pl.flip { -1.0 } else { 1.0 };
                    let ny = ly / pl.scale;
                    if let Some(h) = st.project.heroes.get_mut(hidx) {
                        if st.joint_move {
                            anim_studio::posing::move_joint(&mut h.skeleton, bone, nx, ny);
                        } else {
                            anim_studio::posing::rotate_delta(
                                &mut h.skeleton,
                                bone,
                                ui.ctx().input(|i| i.pointer.delta().x),
                                ui.ctx().input(|i| i.modifiers.shift),
                                pl.flip,
                            );
                        }
                    }
                    *st.dirty = true;
                }
                Grab::HeroObject(i) => {
                    let pl = anim_studio::anim::placement_at(st.project, i, st.t).unwrap();
                    let mut nx = pl.x + delta.x;
                    let mut ny = pl.y + delta.y;
                    if st.snap {
                        nx = (nx / 10.0).round() * 10.0;
                        ny = (ny / 10.0).round() * 10.0;
                    }
                    let xy = [
                        nx.clamp(-200.0, st.project.width as f32 + 200.0),
                        ny.clamp(-100.0, st.project.height as f32 + 300.0),
                    ];
                    let _ = anim_studio::anim::set_position_at(st.project, i, st.t, xy);
                    *st.dirty = true;
                }
                Grab::PropObject(i) => {
                    if let Some(a) = st.project.attachments.get(&i).cloned() {
                        let pl = &st.project.hero_placements[a.hero];
                        let sk = &st.project.heroes[pl.hero_index].skeleton;
                        if let Some(id) = sk.find(a.bone) {
                            let angle = sk.world_angle(id);
                            let (sin, cos) = angle.sin_cos();
                            let dx = delta.x / pl.scale * if pl.flip { -1.0 } else { 1.0 };
                            let dy = delta.y / pl.scale;
                            if let Some(fit) = st.project.attachments.get_mut(&i) {
                                fit.offset[0] += dx * cos + dy * sin;
                                fit.offset[1] += -dx * sin + dy * cos;
                            }
                        }
                        *st.dirty = true;
                    } else {
                        let pp = &mut st.project.prop_placements[i];
                        pp.x += delta.x;
                        pp.y += delta.y;
                        if st.snap {
                            pp.x = (pp.x / 10.0).round() * 10.0;
                            pp.y = (pp.y / 10.0).round() * 10.0;
                        }
                        *st.dirty = true;
                    }
                }
                Grab::PropScale(i) => {
                    if let Some((px, py, _, _, _)) = st.project.prop_transform_at(i, None, st.t) {
                        let center = xf.to_screen(px, py);
                        let before = p - delta * xf.scale;
                        let before_distance =
                            (before.x - center.x).hypot(before.y - center.y).max(1.0);
                        let current_distance = (p.x - center.x).hypot(p.y - center.y).max(1.0);
                        let ratio = current_distance / before_distance;
                        if let Some(pp) = st.project.prop_placements.get_mut(i) {
                            pp.scale = (pp.scale * ratio).clamp(0.1, 5.0);
                        }
                        *st.dirty = true;
                    }
                }
                Grab::PropRotate(i) => {
                    if let Some((px, py, _, _, _)) = st.project.prop_transform_at(i, None, st.t) {
                        let center = xf.to_screen(px, py);
                        let angle =
                            (p.y - center.y).atan2(p.x - center.x) + std::f32::consts::FRAC_PI_2;
                        if let Some(pp) = st.project.prop_placements.get_mut(i) {
                            pp.rotation = angle;
                        }
                        *st.dirty = true;
                    }
                }
                Grab::Nothing => {}
            }
        }
    }
    if let Some((pi, bi)) =
        (*st.selected_bone).filter(|_| st.pose_mode && !ui.ctx().egui_wants_keyboard_input())
    {
        let step = ui.ctx().input(|i| {
            if i.modifiers.shift {
                NUDGE_FINE
            } else {
                NUDGE_STEP
            }
        });
        let mut dv = 0.0f32;
        ui.ctx().input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) {
                dv += step;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                dv -= step;
            }
        });
        if dv != 0.0 {
            if let Some(pl) = st.project.hero_placements.get(pi) {
                let hidx = pl.hero_index;
                if let Some(h) = st.project.heroes.get_mut(hidx) {
                    if bi < h.skeleton.bones.len() && !h.skeleton.bones[bi].locked {
                        h.skeleton.bones[bi].angle += dv;
                        *st.dirty = true;
                        *st.status =
                            format!("{} {:+.2} rad", h.skeleton.bones[bi].role.label(), dv);
                    }
                }
            }
        }
    }
    if resp.clicked() {
        match grab {
            Grab::Bone { hero, bone } => {
                *st.selected_hero = Some(hero);
                *st.selected_bone = Some((hero, bone));
                *st.selected_prop = None;
            }
            Grab::HeroObject(i) => {
                *st.selected_hero = Some(i);
                *st.selected_bone = None;
            }
            Grab::PropObject(i) => {
                *st.selected_prop = Some(i);
                *st.selected_bone = None;
            }
            _ => {
                *st.selected_bone = None;
            }
        }
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(hover_cursor);
    }
    let hint = match *st.selected_bone {
        Some((_, b)) => {
            let name = st.project.hero_placements.get(0).and_then(|pl| st.project.heroes.get(pl.hero_index)).map(|_| "").unwrap_or("");
            let _ = name;
            format!("sendi #{b} · Geser / IK: arahkan tujuan · Putar: tarik horizontal · Shift: presisi")
        }
        None => format!(
            "t={:.2}s · Mode Pindah: geser avatar · Mode Pose: putar sendi · Rekam pose untuk menyimpan frame",
            st.t
        ),
    };
    painter.text(
        frame.left_top() + Vec2::new(6.0, -16.0),
        egui::Align2::LEFT_BOTTOM,
        hint,
        egui::FontId::proportional(10.5),
        Color32::from_rgb(126, 118, 142),
    );
}
#[cfg(test)]
mod usability_tests {
    use super::*;
    #[test]
    fn pose_selects_displaced_flipped_joint_at_small_zoom() {
        use anim_studio::skeleton::BoneRole;
        for flip in [false, true] {
            let mut project = Project::default();
            project.hero_placements[0].flip = flip;
            project.hero_placements[0].scale = 0.4;
            let hero = &mut project.heroes[0];
            let hand = hero.skeleton.find(BoneRole::HandR).unwrap();
            hero.skeleton.set_world(hand, 260.0, -220.0);
            let (x, y) = hero.skeleton.world(hand);
            let pl = &project.hero_placements[0];
            let xf = Xf {
                left: 120.0,
                top: 30.0,
                scale: 0.25,
            };
            let rx = pl.x + x * pl.scale * if flip { -1.0 } else { 1.0 };
            let ry = pl.y + y * pl.scale;
            let pointer = xf.to_screen(rx, ry) + Vec2::new(3.0, 0.0);
            let (rx, ry) = xf.from_screen(pointer);
            assert_eq!(
                pick(&project, &xf, rx, ry, pointer, true, true),
                Grab::Bone {
                    hero: 0,
                    bone: hand
                }
            );
        }
    }
    #[test]
    fn locked_and_hidden_joints_are_not_selected() {
        use anim_studio::skeleton::BoneRole;
        let mut sk = anim_studio::skeleton::Skeleton::default();
        let hand = sk.find(BoneRole::HandR).unwrap();
        sk.set_world(hand, 300.0, -200.0);
        let (x, y) = sk.world(hand);
        assert_eq!(pick_pose_bone(&sk, x, y, 8.0), Some(hand));
        sk.bones[hand].locked = true;
        assert_ne!(pick_pose_bone(&sk, x, y, 8.0), Some(hand));
        sk.bones[hand].locked = false;
        sk.bones[hand].visible = false;
        assert_ne!(pick_pose_bone(&sk, x, y, 8.0), Some(hand));
    }
    #[test]
    fn selected_prop_corner_handles_are_hit_before_prop_body() {
        let mut project = Project::default();
        let prop = anim_studio::props::builtin()
            .into_iter()
            .next()
            .expect("built-in prop");
        project.props.push(prop);
        project
            .prop_placements
            .push(anim_studio::project::PropPlacement {
                prop_index: 0,
                x: 540.0,
                y: 900.0,
                scale: 1.0,
                rotation: 0.0,
                visible: true,
                t_in: 0.0,
                t_out: project.duration,
            });
        let xf = Xf {
            left: 0.0,
            top: 0.0,
            scale: 1.0,
        };
        let prop = &project.props[0];
        let b = anim_studio::attachment::bounds(prop);
        let p = Pos2::new(
            540.0 + (b[2] - b[0]).max(40.0) * 0.5,
            900.0 + (b[3] - b[1]).max(30.0) * 0.5,
        );
        assert_eq!(
            pick_at(&project, &xf, p.x, p.y, p, true, false, 0, 0.0),
            Grab::PropScale(0)
        );
    }
    #[test]
    fn move_mode_does_not_select_body_bones() {
        let project = Project::default();
        let xf = Xf {
            left: 0.0,
            top: 0.0,
            scale: 1.0,
        };
        let placement = &project.hero_placements[0];
        let hero = &project.heroes[placement.hero_index];
        let head = hero
            .skeleton
            .find(anim_studio::skeleton::BoneRole::Head)
            .unwrap();
        let (x, y) = hero.skeleton.world(head);
        let pointer = Pos2::new(
            placement.x + x * placement.scale,
            placement.y + y * placement.scale,
        );
        assert_eq!(
            pick(&project, &xf, pointer.x, pointer.y, pointer, false, false),
            Grab::HeroObject(0)
        );
        assert!(matches!(
            pick(&project, &xf, pointer.x, pointer.y, pointer, false, true),
            Grab::Bone { hero: 0, .. }
        ));
    }
}
fn pick_pose_bone(
    sk: &anim_studio::skeleton::Skeleton,
    x: f32,
    y: f32,
    tolerance: f32,
) -> Option<usize> {
    use anim_studio::skeleton::BoneRole;
    sk.bones
        .iter()
        .enumerate()
        .filter(|(_, b)| b.visible && !b.locked && b.role != BoneRole::Root)
        .filter_map(|(i, _)| {
            let (bx, by) = sk.world(i);
            let distance = (x - bx).hypot(y - by);
            (distance <= tolerance).then_some((i, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
        .or_else(|| bodyparts::pick_bone(sk, x, y, tolerance))
}
#[cfg(test)]
fn pick(
    project: &Project,
    xf: &Xf,
    rx: f32,
    ry: f32,
    p: Pos2,
    handles: bool,
    pose_mode: bool,
) -> Grab {
    pick_at(project, xf, rx, ry, p, handles, pose_mode, usize::MAX, 0.0)
}
fn pick_at(
    project: &Project,
    xf: &Xf,
    rx: f32,
    ry: f32,
    p: Pos2,
    handles: bool,
    pose_mode: bool,
    selected_prop: usize,
    t: f32,
) -> Grab {
    if handles && !pose_mode && selected_prop < project.prop_placements.len() {
        let i = selected_prop;
        let pp = &project.prop_placements[i];
        if pp.visible {
            if let (Some(prop), Some((px, py, scale, rotation, flip))) = (
                project.props.get(pp.prop_index),
                project.prop_transform_at(i, None, t),
            ) {
                let b = anim_studio::attachment::bounds(prop);
                let hw = (b[2] - b[0]).max(40.0) * scale * 0.5;
                let hh = (b[3] - b[1]).max(30.0) * scale * 0.5;
                let facing = if flip { -1.0 } else { 1.0 };
                let corner = |lx: f32, ly: f32| {
                    let x = lx * facing;
                    let (sin, cos) = rotation.sin_cos();
                    xf.to_screen(px + x * cos - ly * sin, py + x * sin + ly * cos)
                };
                let scale_pt = corner(hw, hh);
                let top = corner(hw, -hh);
                let rotate_pt = Pos2::new(top.x, top.y - 18.0);
                if p.distance(scale_pt) <= 9.0 {
                    return Grab::PropScale(i);
                }
                if p.distance(rotate_pt) <= 9.0 {
                    return Grab::PropRotate(i);
                }
            }
        }
    }
    for (i, pp) in project.prop_placements.iter().enumerate().rev() {
        if !pp.visible {
            continue;
        }
        let Some(prop) = project.props.get(pp.prop_index) else {
            continue;
        };
        let Some((px, py, scale, rotation, flip)) = project.prop_transform_at(i, None, t) else {
            continue;
        };
        let bounds = anim_studio::attachment::bounds(prop);
        let dx = rx - px;
        let dy = ry - py;
        let (sin, cos) = rotation.sin_cos();
        let local_x = (dx * cos + dy * sin) / scale * if flip { -1.0 } else { 1.0 };
        let local_y = (-dx * sin + dy * cos) / scale;
        if local_x >= bounds[0]
            && local_x <= bounds[2]
            && local_y >= bounds[1]
            && local_y <= bounds[3]
        {
            return Grab::PropObject(i);
        }
    }
    if handles && !pose_mode && selected_prop < project.prop_placements.len() {
        let i = selected_prop;
        let pp = &project.prop_placements[i];
        if pp.visible {
            if let (Some(prop), Some((px, py, scale, rotation, flip))) = (
                project.props.get(pp.prop_index),
                project.prop_transform_at(i, None, t),
            ) {
                let b = anim_studio::attachment::bounds(prop);
                let hw = (b[2] - b[0]).max(40.0) * scale * 0.5;
                let hh = (b[3] - b[1]).max(30.0) * scale * 0.5;
                let face = if flip { -1.0 } else { 1.0 };
                let corner = |x: f32, y: f32| {
                    let x = x * face;
                    let (sin, cos) = rotation.sin_cos();
                    xf.to_screen(px + x * cos - y * sin, py + x * sin + y * cos)
                };
                let scale_pt = corner(hw, hh);
                let top = corner(hw, -hh);
                let rotate_pt = Pos2::new(top.x, top.y - 18.0);
                if p.distance(scale_pt) <= 9.0 {
                    return Grab::PropScale(i);
                }
                if p.distance(rotate_pt) <= 9.0 {
                    return Grab::PropRotate(i);
                }
            }
        }
    }
    for (i, pp) in project.prop_placements.iter().enumerate().rev() {
        if !pp.visible {
            continue;
        }
        let Some(prop) = project.props.get(pp.prop_index) else {
            continue;
        };
        let Some((px, py, scale, rotation, flip)) = project.prop_transform_at(i, None, t) else {
            continue;
        };
        let b = anim_studio::attachment::bounds(prop);
        let dx = rx - px;
        let dy = ry - py;
        let (sin, cos) = rotation.sin_cos();
        let lx = (dx * cos + dy * sin) / scale * if flip { -1.0 } else { 1.0 };
        let ly = (-dx * sin + dy * cos) / scale;
        if lx >= b[0] && lx <= b[2] && ly >= b[1] && ly <= b[3] {
            return Grab::PropObject(i);
        }
    }
    let tol_units = 8.0 / xf.scale;
    if pose_mode {
        for (pi, _) in project.hero_placements.iter().enumerate().rev() {
            let Some(pl) = anim_studio::anim::placement_at(project, pi, t) else {
                continue;
            };
            if !pl.visible {
                continue;
            }
            let Some(hero) = project.heroes.get(pl.hero_index) else {
                continue;
            };
            let lx = (rx - pl.x) / pl.scale * if pl.flip { -1.0 } else { 1.0 };
            let ly = (ry - pl.y) / pl.scale;
            let tolerance = tol_units / pl.scale;
            if let Some(bone) = pick_pose_bone(&hero.skeleton, lx, ly, tolerance) {
                return Grab::Bone { hero: pi, bone };
            }
        }
    }
    for (i, pp) in project.prop_placements.iter().enumerate().rev() {
        if !pp.visible {
            continue;
        }
        let Some(prop) = project.props.get(pp.prop_index) else {
            continue;
        };
        let Some((px, py, scale, rotation, flip)) = project.prop_transform_at(i, None, t) else {
            continue;
        };
        let bounds = anim_studio::attachment::bounds(prop);
        let (sin, cos) = rotation.sin_cos();
        let dx = rx - px;
        let dy = ry - py;
        let x = (dx * cos + dy * sin) / scale * if flip { -1.0 } else { 1.0 };
        let y = (-dx * sin + dy * cos) / scale;
        if x >= bounds[0] && x <= bounds[2] && y >= bounds[1] && y <= bounds[3] {
            return Grab::PropObject(i);
        }
    }
    for (pi, _) in project.hero_placements.iter().enumerate().rev() {
        let Some(pl) = anim_studio::anim::placement_at(project, pi, t) else {
            continue;
        };
        if !pl.visible {
            continue;
        }
        let w = 340.0 * pl.scale;
        let h = 660.0 * pl.scale;
        let r = Rect::from_min_max(
            xf.to_screen(pl.x - w * 0.5, pl.y - h),
            xf.to_screen(pl.x + w * 0.5, pl.y),
        );
        if r.contains(p) {
            return Grab::HeroObject(pi);
        }
    }
    Grab::Nothing
}
pub const NUDGE_STEP: f32 = 0.05;
pub const NUDGE_FINE: f32 = 0.01;
