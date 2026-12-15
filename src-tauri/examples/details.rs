//! 상세 수집기 점검용. `cargo run --example details`
use maccrumbs_lib::details::*;
fn main() {
    let b = battery_detail();
    println!("battery {:?}", b);
    let t = read_temps();
    println!("cpu {:?}  nand {:?}", pick_temp(&t, "PMU tdie"), pick_temp(&t, "NAND"));
    println!("smart {:?}", std::process::Command::new("diskutil").args(["info", "/"]).output().ok().and_then(|o| parse_smart(&String::from_utf8_lossy(&o.stdout))));
    let home = std::path::PathBuf::from(std::env::var("HOME").unwrap());
    let du = maccrumbs_lib::disk::disk_usage(&home);
    let t0 = std::time::Instant::now();
    let (d, mut seen) = compute_disk_breakdown(&home, du.total, du.free);
    let gb = |b: u64| b as f64 / 1e9;
    println!("disk video {:.1} apps {:.1} img {:.1} docs {:.1} audio {:.1} other {:.1} GB  ({:?})",
        gb(d.video), gb(d.apps), gb(d.images), gb(d.documents), gb(d.audio), gb(d.other), t0.elapsed());
    let t1 = std::time::Instant::now();
    for p in maccrumbs_lib::details::compute_other_parts(&home, d.other, &mut seen) {
        println!("  {} {:.1} GB", p.label, gb(p.bytes));
    }
    println!("  ({:?})", t1.elapsed());
}
