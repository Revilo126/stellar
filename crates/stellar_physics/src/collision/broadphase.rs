use super::CollisionLayers;
use crate::geometry::Aabb;

pub(crate) struct BroadphaseEntry {
    pub bounds: Aabb,
    pub layers: CollisionLayers,
    pub movable: bool,
}

pub(crate) fn find_pairs(entries: &[BroadphaseEntry]) -> Vec<(usize, usize)> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_unstable_by(|&a, &b| entries[a].bounds.min.x.total_cmp(&entries[b].bounds.min.x));

    let mut pairs = Vec::new();

    for (position, &i) in order.iter().enumerate() {
        let a = &entries[i];

        for &j in &order[position + 1..] {
            let b = &entries[j];

            if b.bounds.min.x > a.bounds.max.x {
                break;
            }

            if !a.movable && !b.movable {
                continue;
            }

            if !a.bounds.intersects(&b.bounds) {
                continue;
            }

            if !a.layers.interacts_with(&b.layers) {
                continue;
            }

            pairs.push((i.min(j), i.max(j)));
        }
    }

    pairs
}

#[cfg(test)]
mod test {
    use glam::Vec3;

    use super::*;

    fn entry(min: Vec3, max: Vec3, movable: bool) -> BroadphaseEntry {
        BroadphaseEntry {
            bounds: Aabb::new(min, max),
            layers: CollisionLayers::default(),
            movable,
        }
    }

    #[test]
    fn finds_overlapping_pairs_only() {
        let entries = [
            entry(Vec3::ZERO, Vec3::ONE, true),
            entry(Vec3::splat(0.5), Vec3::splat(1.5), true),
            entry(Vec3::splat(10.0), Vec3::splat(11.0), true),
        ];

        assert_eq!(find_pairs(&entries), vec![(0, 1)]);
    }

    #[test]
    fn skips_pairs_of_static_bodies() {
        let entries = [
            entry(Vec3::ZERO, Vec3::ONE, false),
            entry(Vec3::splat(0.5), Vec3::splat(1.5), false),
        ];

        assert!(find_pairs(&entries).is_empty());
    }
}
