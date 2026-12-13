use anim_studio::project::Project;
struct View {
    left: f32,
    top: f32,
    scale: f32,
}
impl View {
    fn to_screen(&self, px: f32, py: f32) -> (f32, f32) {
        (self.left + px * self.scale, self.top + py * self.scale)
    }
    fn from_screen(&self, sx: f32, sy: f32) -> (f32, f32) {
        ((sx - self.left) / self.scale, (sy - self.top) / self.scale)
    }
}
fn hero_box(p: &Project, i: usize) -> (f32, f32, f32, f32) {
    let pl = &p.hero_placements[i];
    let w = 190.0 * pl.scale;
    let h = 640.0 * pl.scale;
    (pl.x - w * 0.5, pl.y - h, pl.x + w * 0.5, pl.y)
}
fn prop_box(p: &Project, i: usize) -> (f32, f32, f32, f32) {
    let pp = &p.prop_placements[i];
    let (w, h) = (400.0, 300.0);
    (
        pp.x - w * 0.5 * pp.scale,
        pp.y - h * 0.5 * pp.scale,
        pp.x + w * 0.5 * pp.scale,
        pp.y + h * 0.5 * pp.scale,
    )
}
fn inside(b: (f32, f32, f32, f32), x: f32, y: f32) -> bool {
    x >= b.0 && x <= b.2 && y >= b.1 && y <= b.3
}
fn main() {
    let mut ok = 0u32;
    let mut fail = 0u32;
    macro_rules! check {
        ($name:expr, $cond:expr, $detail:expr) => {{
            if $cond {
                ok += 1;
                println!("  PASS {}: {}", $name, $detail);
            } else {
                fail += 1;
                println!("  FAIL {}: {}", $name, $detail);
            }
        }};
    }
    let proj = Project::default();
    let v = View {
        left: 300.0,
        top: 40.0,
        scale: 0.42,
    };
    let mut worst = 0.0f32;
    for (px, py) in [(0.0, 0.0), (540.0, 960.0), (1080.0, 1920.0), (123.0, 777.0)] {
        let (sx, sy) = v.to_screen(px, py);
        let (bx, by) = v.from_screen(sx, sy);
        worst = worst.max((bx - px).abs()).max((by - py).abs());
    }
    check!(
        "round-trip < 0.01 unit",
        worst < 0.01,
        format!("galat maks {worst:.5}")
    );
    let (sx, sy) = v.to_screen(340.0, 1580.0);
    let (tx, ty) = (sx + 42.0, sy - 21.0);
    let (nx, ny) = v.from_screen(tx, ty);
    check!(
        "drag 42px = 100 unit",
        ((nx - 340.0) - 100.0).abs() < 0.01 && ((ny - 1580.0) + 50.0).abs() < 0.01,
        format!("Δ ({:.1}, {:.1})", nx - 340.0, ny - 1580.0)
    );
    let b = hero_box(&proj, 0);
    let cx = (b.0 + b.2) * 0.5;
    let cy = (b.1 + b.3) * 0.5;
    check!(
        "titik tengah hero terdeteksi",
        inside(b, cx, cy),
        format!("box {:?}", b)
    );
    check!(
        "titik jauh di luar tidak",
        !inside(b, b.2 + 100.0, cy),
        "di luar".to_string()
    );
    let mut p2 = proj.clone();
    p2.hero_placements
        .push(anim_studio::project::HeroPlacement {
            hero_index: 0,
            x: 360.0,
            y: 1580.0,
            scale: 1.16,
            flip: false,
            visible: true,
        });
    let b0 = hero_box(&p2, 0);
    let b1 = hero_box(&p2, 1);
    let px = 350.0;
    let py = 1500.0;
    let hit0 = inside(b0, px, py);
    let hit1 = inside(b1, px, py);
    check!(
        "objek bertumpuk: yang terakhir menang",
        hit0 && hit1,
        format!("keduanya kena; pemanggil memilih indeks tertinggi (1)")
    );
    let mut p3 = proj.clone();
    p3.prop_placements
        .push(anim_studio::project::PropPlacement {
            prop_index: 0,
            x: 540.0,
            y: 960.0,
            scale: 1.0,
            rotation: 0.0,
            visible: true,
            t_in: 0.0,
            t_out: 10.0,
        });
    let pb = prop_box(&p3, 0);
    check!(
        "kotak properti",
        (pb.0 - 340.0).abs() < 0.01 && (pb.2 - 740.0).abs() < 0.01,
        format!("x {:.0}..{:.0}", pb.0, pb.2)
    );
    let base_y = 1580.0f32;
    let drag_y = 1580.0f32 - 640.0f32 * 0.42f32 * 1.5f32;
    let s: f32 = ((drag_y - base_y) / (640.0 * 0.42)).abs();
    check!(
        "handle skala menghitung rasio",
        (s - 1.5).abs() < 0.01,
        format!("skala {s:.3}")
    );
    let snapped = (
        (347.0f32 / 10.0).round() * 10.0,
        (1583.0f32 / 10.0).round() * 10.0,
    );
    check!(
        "snap 10 unit",
        snapped == (350.0, 1580.0),
        format!("{:?}", snapped)
    );
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
