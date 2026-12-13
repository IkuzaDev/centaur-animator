use anim_studio::{
    export::Canvas,
    heroes,
    parts::{PartLibrary, Slot},
    props, render,
    rig::Pose,
    text::{self, Face},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args().nth(1).ok_or("Pass output PNG path")?;
    let mut sheet = Canvas::new(1440, 1000, [239, 228, 203]);
    let library = PartLibrary::default();
    for (index, accessory) in ["acc.glasses", "acc.hat", "acc.headset"]
        .into_iter()
        .enumerate()
    {
        let mut hero = heroes::mas_kacamata();
        hero.glasses = accessory == "acc.glasses";
        hero.outfit.set(Slot::Accessory, accessory);
        let x = 230.0 + index as f32 * 480.0;
        render::draw_hero_rigged(
            &mut sheet,
            &hero,
            &Pose::default(),
            x,
            540.0,
            0.75,
            false,
            &library,
        );
        text::draw(
            &mut sheet,
            accessory,
            x,
            590.0,
            Face::Jost,
            24.0,
            [43, 27, 51, 255],
            0.5,
        );
    }
    for (i, prop) in props::builtin().iter().enumerate() {
        let x = 150.0 + i as f32 * 285.0;
        render::draw_prop(&mut sheet, prop, x, 810.0, 0.56);
        let name = prop.name.split('·').next().unwrap_or(&prop.name).trim();
        text::draw(
            &mut sheet,
            name,
            x,
            970.0,
            Face::Jost,
            19.0,
            [43, 27, 51, 255],
            0.5,
        );
    }
    std::fs::write(&output, sheet.to_png()?)?;
    println!("asset_sheet={output} dimensions=1440x1000");
    Ok(())
}
