use crate::emulator::card::geometry::Geometry;

#[test]
fn matches_the_web_page_blank_card() {
    // mksd.py blank-sd.img 64 --cluster-size 512
    let geometry = Geometry::for_size(64).expect("64 MiB is a FAT32 size");
    assert_eq!(geometry.cluster_bytes, 512);
    assert_eq!(geometry.total_sectors, 64 * 2048);
    assert_eq!(geometry.partition_sectors(), 63 * 2048);
}

#[test]
fn matches_the_stock_x3_card() {
    // mksd.py sd.img (2050 MiB, 32 KiB clusters)
    let geometry = Geometry::for_size(2050).expect("2050 MiB is a FAT32 size");
    assert_eq!(geometry.cluster_bytes, 32 * 1024);
}

#[test]
fn picks_the_largest_cluster_that_fits() {
    assert_eq!(
        Geometry::for_size(66).map(|geometry| geometry.cluster_bytes),
        Some(1024)
    );
    assert_eq!(
        Geometry::for_size(65).map(|geometry| geometry.cluster_bytes),
        Some(512)
    );
}

#[test]
fn refuses_sizes_fat32_cannot_fill() {
    assert_eq!(Geometry::for_size(33), None);
    assert!(Geometry::for_size(34).is_some());
    assert_eq!(Geometry::for_size(u32::MAX), None);
}
