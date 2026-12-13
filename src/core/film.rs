use crate::export::Canvas;
use crate::project::{CaptionStyle, Project};
use crate::render::{self, rgba};
use crate::rig::Pose;
use crate::scene::Script;
use crate::text::{self, Face};
pub fn draw_frame(
    project: &Project,
    script: &Script,
    t: f32,
    w: u32,
    h: u32,
    pose_of: impl Fn(usize, f32) -> Pose,
) -> Canvas {
    draw_frame_sk(project, script, t, w, h, pose_of, |pi| {
        let keys = project.anim.get(&pi)?;
        let placement = project.hero_placements.get(pi)?;
        let hero = project.heroes.get(placement.hero_index)?;
        crate::keyframe::sample_skeleton(keys, &hero.skeleton, t)
    })
}
pub fn draw_frame_sk(
    project: &Project,
    script: &Script,
    t: f32,
    w: u32,
    h: u32,
    pose_of: impl Fn(usize, f32) -> Pose,
    skel_of: impl Fn(usize) -> Option<crate::skeleton::Skeleton>,
) -> Canvas {
    let lib = crate::parts::PartLibrary::default();
    let mut c = Canvas::new(w, h, [0, 0, 0]);
    draw_frame_into(&mut c, &lib, project, script, t, pose_of, skel_of);
    c
}
pub fn draw_frame_into(
    c: &mut Canvas,
    lib: &crate::parts::PartLibrary,
    project: &Project,
    script: &Script,
    t: f32,
    pose_of: impl Fn(usize, f32) -> Pose,
    skel_of: impl Fn(usize) -> Option<crate::skeleton::Skeleton>,
) {
    let (w, h) = (c.w, c.h);
    let bg = render::rgba(
        script
            .scene_at(t)
            .map_or(project.background.as_str(), |sc| sc.bg.as_str()),
        255,
    );
    c.clear([bg[0], bg[1], bg[2]]);
    let sx = w as f32 / project.width as f32;
    if let Some(layer) = &project.background_image {
        crate::image_asset::draw(
            c,
            layer,
            layer.x * sx,
            layer.y * h as f32 / project.height as f32,
            sx,
            h as f32 / project.height as f32,
            layer.rotation,
            false,
        );
    }
    for layer in &project.images {
        crate::image_asset::draw(
            c,
            layer,
            layer.x * sx,
            layer.y * h as f32 / project.height as f32,
            sx,
            h as f32 / project.height as f32,
            layer.rotation,
            false,
        );
    }
    for (index, pp) in project.prop_placements.iter().enumerate() {
        if project.attachments.contains_key(&index) {
            continue;
        }
        if !pp.visible || t < pp.t_in || t > pp.t_out {
            continue;
        }
        let Some(prop) = project.props.get(pp.prop_index) else {
            continue;
        };
        render::draw_prop_transformed(
            c,
            prop,
            pp.x * sx,
            pp.y * sx,
            pp.scale * sx,
            pp.rotation,
            false,
        );
    }
    for (pi, _) in project.hero_placements.iter().enumerate() {
        let Some(pl) = crate::anim::placement_at(project, pi, t) else {
            continue;
        };
        if !pl.visible {
            continue;
        }
        let Some(hero) = project.heroes.get(pl.hero_index) else {
            continue;
        };
        let pose = pose_of(pi, t);
        let sy = h as f32 / project.height as f32;
        let hero_owned;
        let hero = match skel_of(pi) {
            Some(sk) => {
                hero_owned = crate::rig::Hero {
                    skeleton: sk,
                    ..hero.clone()
                };
                &hero_owned
            }
            None => hero,
        };
        render::draw_hero_rigged(
            c,
            hero,
            &pose,
            pl.x * (w as f32 / project.width as f32),
            pl.y * sy,
            pl.scale * sy,
            pl.flip,
            &lib,
        );
    }
    for (index, a) in &project.attachments {
        let Some(pp) = project.prop_placements.get(*index) else {
            continue;
        };
        let Some(pl) = project.hero_placements.get(a.hero) else {
            continue;
        };
        if !pp.visible || !pl.visible || t < pp.t_in || t > pp.t_out {
            continue;
        }
        let Some(prop) = project.props.get(pp.prop_index) else {
            continue;
        };
        let sampled = skel_of(a.hero);
        if let Some((x, y, scale, rotation, flip)) =
            project.prop_transform_at(*index, sampled.as_ref(), t)
        {
            render::draw_prop_transformed(c, prop, x * sx, y * sx, scale * sx, rotation, flip);
        }
    }
    if let Some(sc) = script.scene_at(t) {
        if !sc.title.is_empty() {
            let len = (sc.t1 - sc.t0).max(0.1);
            let local = (t - sc.t0) / len;
            draw_title(c, &sc.title, &sc.tag, w, h as f32, local, &project.caption);
        }
    }
    if project.caption.enabled {
        draw_caption(c, script, t, w, h, &project.caption);
    }
}
fn draw_title(
    c: &mut Canvas,
    title: &str,
    tag: &str,
    w: u32,
    border: f32,
    _local: f32,
    cap: &CaptionStyle,
) {
    let wf = w as f32;
    let pxf = wf * 0.050;
    let px = if pxf < 16.0 {
        16.0
    } else if pxf > 92.0 {
        92.0
    } else {
        pxf
    };
    let lines = text::wrap(title, Face::Slab, px, wf * 0.86, 2);
    let block_h = lines.len() as f32 * px * 1.06;
    let y = (border * 0.10).max(px * 1.5);
    let pad_x = px * 0.52;
    let pad_y = px * 0.34;
    let text_w = lines
        .iter()
        .map(|l| text::measure(l, Face::Slab, px))
        .fold(0.0, f32::max);
    let want_w = text_w + pad_x * 2.0;
    let plate_w = if want_w < 40.0 {
        40.0
    } else if want_w > wf * 0.92 {
        wf * 0.92
    } else {
        want_w
    };
    let plate_x = (wf - plate_w) * 0.5;
    let line_w = (px * 0.075).max(1.6);
    c.rect(
        plate_x,
        y - pad_y,
        plate_w,
        block_h + pad_y * 2.0,
        px * 0.26,
        rgba("#C0392B", 255),
        Some((rgba("#2B1B33", 255), line_w)),
    );
    for (i, l) in lines.iter().enumerate() {
        text::draw(
            c,
            l,
            wf * 0.5,
            y + i as f32 * px * 1.06,
            Face::Slab,
            px,
            rgba("#F7EBD0", 255),
            0.5,
        );
    }
    if !tag.is_empty() {
        let tf = px * 0.30;
        let tpx = if tf < 8.0 {
            8.0
        } else if tf > 24.0 {
            24.0
        } else {
            tf
        };
        let tw = text::measure(tag, Face::Jost, tpx);
        let pill_w = tw + tpx * 2.2;
        let py = y + block_h + pad_y + tpx * 0.9;
        let px_m = wf * 0.055;
        c.rect(
            px_m,
            py,
            pill_w,
            tpx * 2.0,
            tpx * 1.0,
            rgba("#2B1B33", 255),
            None,
        );
        text::draw(
            c,
            tag,
            px_m + pill_w * 0.5,
            py + tpx * 0.62,
            Face::Jost,
            tpx,
            rgba("#F7EBD0", 255),
            0.5,
        );
        let _ = cap;
    }
}
fn draw_caption(c: &mut Canvas, script: &Script, t: f32, w: u32, h: u32, st: &CaptionStyle) {
    let Some((cue, _line)) = script.cue_at(t) else {
        return;
    };
    let body = script.cue_text(cue);
    if body.trim().is_empty() {
        return;
    }
    let fin = ((t - cue.t0) / 0.14).clamp(0.0, 1.0);
    let fout = ((cue.t1 - t) / 0.14).clamp(0.0, 1.0);
    let a = fin.min(fout);
    if a <= 0.01 {
        return;
    }
    let alpha = (a * 255.0) as u8;
    let wf = w as f32;
    let sf = w as f32 / 1080.0;
    let s = if sf < 0.35 {
        0.35
    } else if sf > 2.0 {
        2.0
    } else {
        sf
    };
    let cpx = st.px * s;
    let cmax = st.max_w * s;
    let lines = text::wrap(&body, Face::Jost, cpx, cmax, 4);
    let line_h = cpx * 1.22;
    let text_w = lines
        .iter()
        .map(|l| text::measure(l, Face::Jost, cpx))
        .fold(0.0, f32::max);
    let pad = st.pad * s;
    let box_w = (text_w + pad * 2.0).min(wf - 80.0 * s);
    let box_h = lines.len() as f32 * line_h + 26.0 * s;
    let lo = 40.0 * s;
    let hi = (wf - 40.0 * s - box_w).max(lo);
    let cx0 = (wf - box_w) * 0.5;
    let x = if cx0 < lo {
        lo
    } else if cx0 > hi {
        hi
    } else {
        cx0
    };
    let y = st.bottom_y * (h as f32 / 1920.0) - box_h;
    let mut fill = rgba(&st.fill, alpha);
    let mut line = rgba(&st.outline, alpha);
    fill[3] = alpha;
    line[3] = alpha;
    c.rect(x, y, box_w, box_h, st.radius, fill, Some((line, 3.4)));
    let dy = (1.0 - a) * 12.0;
    let mut ink = rgba(&st.text, alpha);
    ink[3] = alpha;
    for (i, l) in lines.iter().enumerate() {
        text::draw(
            c,
            l,
            x + box_w * 0.5,
            y + 22.0 * s + cpx * 0.86 + i as f32 * line_h + dy,
            Face::Jost,
            cpx,
            ink,
            0.5,
        );
    }
}
