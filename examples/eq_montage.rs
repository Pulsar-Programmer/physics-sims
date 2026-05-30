//! Dev helper: stack several equation SVGs into one PNG on the app's dark bg.
//! Usage: cargo run --example eq_montage -- assets/eq/*.svg
use resvg::tiny_skia::{Color, Pixmap, Transform};
use resvg::usvg::{Options, Tree};

fn main() {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    // Same uniform scale the app uses (UNIT_PX), at 2x for a crisp preview.
    let scale = 0.026_f32 * 2.0;
    let pad = 16.0_f32;
    let width = 820u32;

    let mut rows: Vec<(Tree, f32)> = vec![];
    let mut total_h = pad;
    for p in &paths {
        let data = std::fs::read(p).unwrap();
        let tree = Tree::from_data(&data, &Options::default()).unwrap();
        let h = tree.size().height() * scale;
        total_h += h + pad;
        rows.push((tree, h));
    }
    let mut pm = Pixmap::new(width, total_h.ceil() as u32).unwrap();
    pm.fill(Color::from_rgba8(18, 16, 32, 255));

    let mut y = pad;
    for (tree, h) in &rows {
        resvg::render(
            tree,
            Transform::from_scale(scale, scale).post_translate(pad, y),
            &mut pm.as_mut(),
        );
        y += h + pad;
    }
    pm.save_png("/tmp/eq_montage.png").unwrap();
    eprintln!("wrote /tmp/eq_montage.png ({} rows, {width}x{total_h})", rows.len());
}
