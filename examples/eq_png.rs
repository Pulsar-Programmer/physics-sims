//! Dev helper: rasterize an equation SVG onto the app's dark background to a PNG.
//! Usage: cargo run --example eq_png -- assets/eq/<hash>.svg [out.png]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let in_path = args.get(1).expect("pass an svg path");
    let out_path = args.get(2).map(String::as_str).unwrap_or("/tmp/eq_preview.png");

    let svg = std::fs::read(in_path).unwrap();
    let tree = resvg::usvg::Tree::from_data(&svg, &resvg::usvg::Options::default()).unwrap();
    let size = tree.size();
    let scale = 64.0 / size.height();
    let w = (size.width() * scale).ceil() as u32;
    let h = (size.height() * scale).ceil() as u32;

    // 16px dark padding around, like a card.
    let pad = 16;
    let mut pm = resvg::tiny_skia::Pixmap::new(w + pad * 2, h + pad * 2).unwrap();
    pm.fill(resvg::tiny_skia::Color::from_rgba8(18, 16, 32, 255));
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(pad as f32, pad as f32),
        &mut pm.as_mut(),
    );
    pm.save_png(out_path).unwrap();
    eprintln!("wrote {out_path} ({}x{})", w + pad * 2, h + pad * 2);
}
