//! 읽기 전용 점검용. `cargo run --example leftovers`
use cleanmac_lib::categories::{all_categories, build_ctx, home_dir};
fn main() {
    let ctx = build_ctx(home_dir());
    for c in all_categories().iter().filter(|c| c.id() == "app_leftovers" || c.id() == "launch_agents") {
        let r = c.scan(&ctx);
        for i in &r.items { println!("{} {:>10} {}", r.id, i.bytes, i.path.replace("/Users/JSH/Library/", "~L/")); }
    }
}
