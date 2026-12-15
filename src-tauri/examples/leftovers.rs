//! 읽기 전용 점검용. `cargo run --example leftovers`
use maccrumbs_lib::categories::{all_categories, build_ctx, home_dir};
fn main() {
    let home = home_dir();
    let lib = format!("{}/Library/", home.display());
    let ctx = build_ctx(home);
    for c in all_categories().iter().filter(|c| c.id() == "app_leftovers" || c.id() == "launch_agents") {
        let r = c.scan(&ctx);
        for i in &r.items { println!("{} {:>10} {}", r.id, i.bytes, i.path.replace(&lib, "~L/")); }
    }
}
