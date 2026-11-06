//! 온도 센서 점검용. `cargo run --example temps`
fn main() {
    let comps = sysinfo::Components::new_with_refreshed_list();
    for c in comps.list() {
        println!("{:<40} {:?}", c.label(), c.temperature());
    }
    println!("count {}", comps.list().len());
}
