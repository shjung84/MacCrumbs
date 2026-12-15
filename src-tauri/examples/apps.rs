//! 앱 목록 읽기 전용 점검. `cargo run --release --example apps`
fn main() {
    let home = std::path::PathBuf::from(std::env::var("HOME").unwrap());
    let t0 = std::time::Instant::now();
    let apps = maccrumbs_lib::apps::collect_apps(&home, &mut |_, _| {});
    let now = chrono::Utc::now().timestamp();
    println!("apps {} in {:?}", apps.len(), t0.elapsed());
    let n = |f: &dyn Fn(&maccrumbs_lib::apps::AppInfo) -> bool| apps.iter().filter(|a| f(a)).count();
    println!("unused90 {} store {} admin {} unsigned/adhoc {} icons {} running {}",
        n(&|a| maccrumbs_lib::apps::is_unused(a.last_used, now, 90)), n(&|a| a.app_store), n(&|a| a.needs_admin),
        n(&|a| a.sign != maccrumbs_lib::apps::SignState::Signed), n(&|a| a.icon.is_some()), n(&|a| a.running));
    let mut v: std::collections::BTreeMap<String, usize> = Default::default();
    for a in &apps { *v.entry(a.vendor.clone().unwrap_or("기타".into())).or_default() += 1; }
    println!("vendors {:?}", v);
    if let Some(a) = apps.iter().find(|a| a.name == "Visual Studio Code") {
        let r = maccrumbs_lib::apps::related_files(&home, &a.bundle_id, &a.alt_names.iter().map(String::as_str).collect::<Vec<_>>(), a.team_id.as_deref(), maccrumbs_lib::apps::team_shared(&apps, a));
        println!("VS Code {:.2} GB, related:", a.bytes as f64 / 1e9);
        for f in r { println!("  {:>10} sys={} {}", f.bytes, f.system, f.path.replace(&*home.to_string_lossy(), "~")); }
    }
}
