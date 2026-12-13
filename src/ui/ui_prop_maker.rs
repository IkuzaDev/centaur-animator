use super::*;
use anim_studio::{
    prop_maker as model,
    rig::{PropKind, PropShape},
};
pub struct Maker {
    pub open: bool,
    avatar_target: Option<(
        usize,
        anim_studio::skeleton::BoneRole,
        Option<usize>,
        String,
    )>,
    draft: Prop,
    selected: Option<usize>,
    texture: Option<egui::TextureHandle>,
    signature: String,
    zoom: f32,
    undo: Vec<Prop>,
    redo: Vec<Prop>,
    dragging: bool,
}
impl Default for Maker {
    fn default() -> Self {
        Self {
            open: false,
            avatar_target: None,
            draft: model::blank(),
            selected: None,
            texture: None,
            signature: String::new(),
            zoom: 1.0,
            undo: vec![],
            redo: vec![],
            dragging: false,
        }
    }
}
impl Maker {
    pub fn edit_avatar(
        &mut self,
        hero_index: usize,
        bone: anim_studio::skeleton::BoneRole,
        index: Option<usize>,
        hero: &Hero,
    ) {
        let art = index
            .and_then(|i| hero.vector_layers.get(i))
            .map(|p| p.art.clone())
            .unwrap_or_else(|| {
                anim_studio::avatar_art::suggested_part(hero, bone)
                    .unwrap_or_else(|_| model::blank())
            });
        self.edit(art);
        let bounds = anim_studio::attachment::bounds(&self.draft);
        self.zoom =
            (350.0 / (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]).max(1.0)).clamp(0.1, 2.0);
        self.avatar_target = Some((
            hero_index,
            bone,
            index,
            serde_json::to_string(hero).unwrap_or_default(),
        ));
    }
    pub fn edit(&mut self, prop: Prop) {
        self.avatar_target = None;
        self.draft = prop;
        self.selected = (!self.draft.shapes.is_empty()).then_some(0);
        self.open = true;
        self.undo.clear();
        self.redo.clear();
    }
}
impl Studio {
    pub(super) fn property_maker(&mut self, ctx: &egui::Context) {
        if !self.prop_maker.open {
            return;
        }
        let mut open = true;
        let mut publish = false;
        let mut place = false;
        let mut save_part = false;
        let m = &mut self.prop_maker;
        let before = m.draft.clone();
        let mut history = false;
        egui::Window::new(if m.avatar_target.is_some(){"Avatar Maker · gambar bagian manual"}else{"Properti Maker"}).open(&mut open).default_size([820.0,590.0]).resizable(true).show(ctx,|ui|{
            ui.horizontal_wrapped(|ui|{
                ui.label("Nama");ui.text_edit_singleline(&mut m.draft.name);
                if ui.button("Buat dari nol").on_hover_text("Kanvas kosong; Undo untuk mengembalikan draft sebelumnya").clicked() {m.draft=model::blank();m.selected=None;}
                if ui.button("Undo").clicked() {if let Some(p)=m.undo.pop(){m.redo.push(m.draft.clone());m.draft=p;history=true;}}
                if ui.button("Redo").clicked() {if let Some(p)=m.redo.pop(){m.undo.push(m.draft.clone());m.draft=p;history=true;}}
            });
            ui.horizontal_wrapped(|ui|{
                for kind in PropKind::ALL {
                    let icon=match kind {PropKind::Ellipse=>ui_icons::Icon::Ellipse,PropKind::Text=>ui_icons::Icon::Text,_=>ui_icons::Icon::Shape};
                    if ui_icons::button(ui,icon,kind.label(),false).clicked() && m.draft.shapes.len()<512 {
                        m.draft.shapes.push(model::shape(kind));m.selected=Some(m.draft.shapes.len()-1);
                    }
                }
                if ui_icons::button(ui,ui_icons::Icon::Fit,"Pusatkan",false).clicked(){model::center(&mut m.draft);}
            });
            ui.horizontal_wrapped(|ui|{
                if let Some((_,bone,_,_))=&m.avatar_target{ui.strong(format!("ID rig: {} · pusat kanvas = pivot sendi",bone.rig_id()));if ui.button("Simpan bagian ke avatar").clicked(){save_part=true;}}
                if m.avatar_target.is_none() && ui.button("Import gambar sebagai layer properti").clicked(){match crate::ui_images::pick(){Ok(Some(image))=>{let prop=anim_studio::avatar_art::image_prop(image);m.draft.shapes.extend(prop.shapes);m.selected=Some(m.draft.shapes.len()-1);},Err(e)=>self.status=e,_=>{}}}
                if m.avatar_target.is_none() && ui_icons::button(ui,ui_icons::Icon::Save,"Tambah ke pustaka",false).clicked(){publish=true;}
                if m.avatar_target.is_none() && ui_icons::button(ui,ui_icons::Icon::Link,"Tambah ke scene",false).clicked(){publish=true;place=true;}
                if ui_icons::button(ui,ui_icons::Icon::Save,"Ekspor preset JSON",false).clicked(){
                    match model::validate(&m.draft) {
                        Err(e)=>self.status=e,
                        Ok(())=>{if let Some(path)=rfd::FileDialog::new().set_file_name("properti.json").add_filter("Properti JSON", &["json"]).save_file(){
                            self.status=match anim_studio::preset::save_to(&path,&m.draft){Ok(())=>format!("Preset: {}",path.display()),Err(e)=>e};
                        }}
                    }
                }
                if ui.button("Impor JSON").clicked(){
                    if let Some(path)=rfd::FileDialog::new().add_filter("Properti JSON", &["json"]).pick_file(){
                        match anim_studio::preset::load_prop(&path).and_then(|p|{model::validate(&p)?;Ok(p)}) {
                            Ok(p)=>{m.draft=p;m.selected=None;},Err(e)=>self.status=e,
                        }
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().id_salt("property_maker_scroll").max_height(650.0).show(ui,|ui|{
                ui.horizontal_top(|ui|{
                    ui.vertical(|ui|{
                        ui.set_width(205.0);
                        ui.strong("Layer · paling atas di depan");
                        let mut remove=None;
                        for (i,s) in m.draft.shapes.iter().enumerate().rev(){
                            if ui.selectable_label(m.selected==Some(i),format!("{} · {} {}",i+1,s.kind.label(),s.label.chars().take(18).collect::<String>())).clicked(){m.selected=Some(i);}
                        }
                        if let Some(i)=m.selected.filter(|i|*i<m.draft.shapes.len()){
                            ui.horizontal_wrapped(|ui|{
                                if ui.button("Duplikat").clicked(){m.selected=model::duplicate(&mut m.draft,i).or(Some(i));}
                                if ui.button("Hapus layer").clicked(){remove=Some(i);}
                                if ui.button("Ke depan").clicked(){m.selected=Some(model::reorder(&mut m.draft,i,true));}
                                if ui.button("Ke belakang").clicked(){m.selected=Some(model::reorder(&mut m.draft,i,false));}
                            });
                            let selected=m.selected.unwrap_or(i);
                            if let Some(s)=m.draft.shapes.get_mut(selected){shape_controls(ui,s);}
                        }
                        if let Some(i)=remove {m.draft.shapes.remove(i);m.selected=None;}
                    });
                    ui.vertical(|ui|{
                        ui.add(egui::Slider::new(&mut m.zoom,0.1..=2.0).text("Zoom"));
                        ui.label("Klik layer pada kanvas, lalu tarik. Titik silang adalah pusat pemasangan.");
                        let side=ui.available_width().clamp(180.0,560.0);
                        let (rect,response)=ui.allocate_exact_size(Vec2::splat(side),egui::Sense::click_and_drag());
                        let scale=side/560.0*m.zoom;
                        let signature=format!("{}:{scale}:{side}",serde_json::to_string(&m.draft).unwrap_or_default());
                        if signature!=m.signature {
                            let pixels=side.ceil() as u32;
                            let mut canvas=anim_studio::export::Canvas::new(pixels,pixels,[36,40,50]);
                            anim_studio::render::draw_prop_transformed(&mut canvas,&m.draft,side*0.5,side*0.5,scale,0.0,false);
                            let image=egui::ColorImage::from_rgba_unmultiplied([pixels as usize,pixels as usize],&canvas.px);
                            if let Some(t)=&mut m.texture{t.set(image,egui::TextureOptions::LINEAR);}else{m.texture=Some(ctx.load_texture("property_maker",image,egui::TextureOptions::LINEAR));}
                            m.signature=signature;
                        }
                        if let Some(t)=&m.texture{ui.painter().image(t.id(),rect,egui::Rect::from_min_max(egui::pos2(0.0,0.0),egui::pos2(1.0,1.0)),egui::Color32::WHITE);}
                        let center=rect.center();let stroke=egui::Stroke::new(1.0,egui::Color32::from_gray(110));
                        ui.painter().line_segment([center-Vec2::new(7.0,0.0),center+Vec2::new(7.0,0.0)],stroke);
                        ui.painter().line_segment([center-Vec2::new(0.0,7.0),center+Vec2::new(0.0,7.0)],stroke);
                        if response.clicked() || response.drag_started(){
                            if let Some(p)=if response.drag_started(){ctx.input(|i|i.pointer.press_origin())}else{response.interact_pointer_pos()}{
                                m.selected=model::pick(&m.draft,(p.x-center.x)/scale,(p.y-center.y)/scale);
                            }
                        }
                        if response.dragged(){if let Some(s)=m.selected.and_then(|i|m.draft.shapes.get_mut(i)){
                            let delta=ctx.input(|i|i.pointer.delta())/scale;
                            s.x=(s.x+delta.x).clamp(-8192.0,8192.0);s.y=(s.y+delta.y).clamp(-8192.0,8192.0);
                        }}
                        if let Some(s)=m.selected.and_then(|i|m.draft.shapes.get(i)){
                            let (sin,cos)=s.rotation.sin_cos();
                            let mut points=Vec::new();
                            for (x,y) in [(-0.5,-0.5),(0.5,-0.5),(0.5,0.5),(-0.5,0.5),(-0.5,-0.5)]{
                                points.push(center+Vec2::new(s.x+x*s.w*cos-y*s.h*sin,s.y+x*s.w*sin+y*s.h*cos)*scale);
                            }
                            ui.painter().add(egui::Shape::line(points,egui::Stroke::new(1.5,egui::Color32::from_rgb(90,220,255))));
                        }
                    });
                });
            });
        });
        m.open = open;
        let changed = serde_json::to_string(&before).ok() != serde_json::to_string(&m.draft).ok();
        let down = ctx.input(|i| i.pointer.any_down());
        if changed && !history && (!down || !m.dragging) {
            m.undo.push(before);
            m.redo.clear();
            if m.undo.len() > 64 {
                m.undo.remove(0);
            }
            m.dragging = down;
        }
        if !down {
            m.dragging = false;
        }
        if save_part {
            if let Some((hi, bone, index, snapshot)) = &m.avatar_target {
                let result=self.project.heroes.get_mut(*hi).ok_or("Avatar tidak ditemukan".to_string()).and_then(|hero|{
                    if serde_json::to_string(hero).unwrap_or_default()!=*snapshot{return Err("Avatar berubah saat draft dibuka; buka ulang bagian sebelum menyimpan".into());}
                    anim_studio::avatar_art::commit(hero,*bone,*index,m.draft.clone())
                });
                match result {
                    Ok(()) => {
                        m.open = false;
                        self.dirty_preview = true;
                        self.status = "Bagian manual tersimpan ke avatar dan rig".into();
                    }
                    Err(e) => self.status = e,
                }
            }
        }
        if publish {
            match model::validate(&m.draft) {
                Err(e) => self.status = e,
                Ok(()) => {
                    let asset = self.project.props.len();
                    self.project.props.push(m.draft.clone());
                    self.lib_tab = LibTab::Props;
                    self.dirty_preview = true;
                    self.status = format!("{} ditambahkan ke pustaka proyek", m.draft.name);
                    if place {
                        let (x, y, _) = placement::find_prop_slot(&self.project);
                        self.selected_prop = self.project.prop_placements.len();
                        self.project.prop_placements.push(PropPlacement {
                            prop_index: asset,
                            x,
                            y,
                            scale: 1.0,
                            rotation: 0.0,
                            visible: true,
                            t_in: 0.0,
                            t_out: self.project.duration,
                        });
                        self.insp_tab = InspTab::Objek;
                    }
                }
            }
        }
    }
}
pub(super) fn numeric_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    reset: f32,
) {
    ui.push_id(label, |ui| {
        ui.label(label);
        ui.add(
            egui::Slider::new(value, range.clone())
                .step_by(0.1)
                .max_decimals(2),
        );
        ui.horizontal(|ui| {
            let step = if ui.input(|i| i.modifiers.shift) {
                0.1
            } else {
                1.0
            };
            if ui
                .small_button("−")
                .on_hover_text("Kurangi; Shift = 0,1")
                .clicked()
            {
                *value = (*value - step).clamp(*range.start(), *range.end());
            }
            let label = if reset == 0.0 { "0" } else { "Reset" };
            if ui
                .small_button(label)
                .on_hover_text("Kembalikan nilai")
                .clicked()
            {
                *value = reset;
            }
            if ui
                .small_button("+")
                .on_hover_text("Tambah; Shift = 0,1")
                .clicked()
            {
                *value = (*value + step).clamp(*range.start(), *range.end());
            }
        });
    });
}
fn shape_controls(ui: &mut egui::Ui, s: &mut PropShape) {
    ui.separator();
    if let Some(image) = &s.image {
        ui.label(format!("Gambar: {}", image.name));
        numeric_slider(ui, "X", &mut s.x, -8192.0..=8192.0, 0.0);
        numeric_slider(ui, "Y", &mut s.y, -8192.0..=8192.0, 0.0);
        numeric_slider(ui, "Lebar", &mut s.w, 1.0..=4096.0, 160.0);
        numeric_slider(ui, "Tinggi", &mut s.h, 1.0..=4096.0, 100.0);
        let mut angle = s.rotation.to_degrees();
        numeric_slider(ui, "Rotasi (°)", &mut angle, -360.0..=360.0, 0.0);
        s.rotation = angle.to_radians();
        return;
    }
    egui::ComboBox::from_id_salt("maker_shape_kind")
        .selected_text(s.kind.label())
        .show_ui(ui, |ui| {
            for kind in PropKind::ALL {
                ui.selectable_value(&mut s.kind, kind, kind.label());
            }
        });
    if s.kind == PropKind::Text {
        ui.label("Isi teks");
        ui.text_edit_multiline(&mut s.label);
    }
    ui.label("Geser slider atau klik angka untuk mengetik. − / + untuk langkah kecil.");
    numeric_slider(ui, "X", &mut s.x, -8192.0..=8192.0, 0.0);
    numeric_slider(ui, "Y", &mut s.y, -8192.0..=8192.0, 0.0);
    numeric_slider(ui, "Lebar", &mut s.w, 1.0..=4096.0, 160.0);
    numeric_slider(ui, "Tinggi", &mut s.h, 1.0..=4096.0, 100.0);
    numeric_slider(ui, "Tebal garis", &mut s.line, 0.0..=64.0, 0.0);
    let mut degrees = s.rotation.to_degrees();
    let original = degrees;
    numeric_slider(ui, "Rotasi (°)", &mut degrees, -360.0..=360.0, 0.0);
    if degrees != original {
        s.rotation = degrees.to_radians();
    }
    for (label, hex) in [("Isi", &mut s.fill), ("Garis", &mut s.line_color)] {
        let mut rgb = [0u8; 3];
        if hex.len() == 7 && hex.is_ascii() {
            for (i, c) in rgb.iter_mut().enumerate() {
                *c = u8::from_str_radix(&hex[1 + i * 2..3 + i * 2], 16).unwrap_or(0);
            }
        }
        ui.horizontal(|ui| {
            ui.label(label);
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                *hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
            }
        });
    }
}
