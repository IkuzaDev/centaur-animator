use anim_studio::{export::Canvas, render};
fn main() {
    let mut c = Canvas::new(200, 200, [239, 228, 203]);
    let _ = &mut c;
    let img = std::fs::read("/tmp/probe_rig.png").ok();
    println!("probe png ada: {}", img.is_some());
    if let Some(bytes) = img {
        let dec = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut r = dec.read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).unwrap();
        let w = info.width as usize;
        for y in [845usize, 855, 865, 875, 885, 895, 905] {
            let mut runs: Vec<(usize, usize)> = Vec::new();
            let mut start: Option<usize> = None;
            for x in 150..340 {
                let i = (y * w + x) * 4;
                let p = &buf[i..i + 3];
                let bg = (p[0] as i32 - 239).abs()
                    + (p[1] as i32 - 228).abs()
                    + (p[2] as i32 - 203).abs()
                    < 14;
                if !bg {
                    if start.is_none() {
                        start = Some(x);
                    }
                } else if let Some(s) = start {
                    runs.push((s, x - 1));
                    start = None;
                }
            }
            if let Some(s) = start {
                runs.push((s, 339));
            }
            let widths: Vec<usize> = runs.iter().map(|(a, b)| b - a + 1).collect();
            println!("y={y}: runs={runs:?} widths={widths:?}");
        }
    }
    let _ = render::rgba("#000000", 255);
}
