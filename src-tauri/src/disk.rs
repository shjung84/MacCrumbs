use std::path::Path;

use sysinfo::Disks;

use crate::types::DiskUsage;

/// path 를 포함하는 마운트 중 가장 긴 것
pub fn disk_usage(path: &Path) -> DiskUsage {
    let disks = Disks::new_with_refreshed_list();
    disks
        .list()
        .iter()
        .filter(|d| path.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| DiskUsage { total: d.total_space(), free: d.available_space() })
        .unwrap_or(DiskUsage { total: 0, free: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_usage_of_root_is_nonzero() {
        let u = disk_usage(Path::new("/"));
        assert!(u.total > 0);
        assert!(u.free <= u.total);
    }
}
