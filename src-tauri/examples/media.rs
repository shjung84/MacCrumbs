//! 영상 편집 캐시 읽기 전용 점검. `cargo run --example media`
use maccrumbs_lib::categories::{all_categories, build_ctx, home_dir};
fn main() {
    let mut ctx = build_ctx(home_dir());
    if std::env::args().any(|a| a == "--ignore-running") { ctx.running.clear(); }
    let c = all_categories().into_iter().find(|c| c.id() == "media_cache").unwrap();
    let r = c.scan(&ctx);
    println!("{} {} items {:.1} GB skipped_running={:?}", r.name, r.items.len(), r.total_bytes as f64 / 1e9, r.skipped_running);
    for i in r.items.iter().take(5) { println!("  {:>8.2} GB {}", i.bytes as f64 / 1e9, i.path.replace(&*home_dir().to_string_lossy(), "~")); }
}
