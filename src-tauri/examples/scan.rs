//! 읽기 전용 스캔 점검용. `cargo run --example scan`
use maccrumbs_lib::categories::{all_categories, build_ctx, home_dir};

fn main() {
    let ctx = build_ctx(home_dir());
    let t0 = std::time::Instant::now();
    for c in all_categories() {
        if c.id() == "large_files" {
            continue;
        }
        let r = c.scan(&ctx);
        println!(
            "{:<18} {:>4} items {:>12} bytes  denied={} skipped_running={}",
            r.id, r.items.len(), r.total_bytes, r.permission_denied, r.skipped_running.len()
        );
        for i in r.items.iter().filter(|i| i.path.contains("MacCrumbs")) {
            println!("    fixture: {} ({} bytes)", i.path, i.bytes);
        }
    }
    println!("elapsed {:?}", t0.elapsed());
}
