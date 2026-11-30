//! Mirrors `mindustry.world.Edges`.
//!
//! The `getPixelPolygon` cache (built from `Geometry.pixelCircle`) is only used
//! by the renderer and is not ported yet; everything the simulation needs
//! (`getEdges`/`getInsideEdges` for proximity, `getFacingEdge`) is here.

use std::sync::LazyLock;

use arc::math::Mathf;
use arc::math::geom::Point2;

/// Mirrors `Vars.maxBlockSize`.
pub const MAX_BLOCK_SIZE: i32 = 16;

struct EdgeTable {
    edges: Vec<Vec<Point2>>,
    inside: Vec<Vec<Point2>>,
}

fn build_table() -> EdgeTable {
    let mut edges: Vec<Vec<Point2>> = Vec::with_capacity(MAX_BLOCK_SIZE as usize);
    let mut inside: Vec<Vec<Point2>> = Vec::with_capacity(MAX_BLOCK_SIZE as usize);

    for i in 0..MAX_BLOCK_SIZE {
        let bot = -(i / 2) - 1;
        let top = (i as f32 / 2.0 + 0.5) as i32 + 1;

        let mut ring = Vec::with_capacity(((i + 1) * 4) as usize);
        for j in 0..(i + 1) {
            // Bottom.
            ring.push(Point2::new(bot + 1 + j, bot));
            // Top.
            ring.push(Point2::new(bot + 1 + j, top));
            // Left.
            ring.push(Point2::new(bot, bot + j + 1));
            // Right.
            ring.push(Point2::new(top, bot + j + 1));
        }

        // `Arrays.sort(..., (e1, e2) -> Float.compare(Mathf.angle(e1.x, e1.y), Mathf.angle(e2.x, e2.y)))`
        ring.sort_by(|e1, e2| {
            Mathf::angle(e1.x as f32, e1.y as f32)
                .partial_cmp(&Mathf::angle(e2.x as f32, e2.y as f32))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let lo = -(i as f32 / 2.0) as i32;
        let hi = (i as f32 / 2.0 + 0.5) as i32;
        let clamped = ring
            .iter()
            .map(|p| Point2::new(Mathf::clamp(p.x, lo, hi), Mathf::clamp(p.y, lo, hi)))
            .collect();

        edges.push(ring);
        inside.push(clamped);
    }

    EdgeTable { edges, inside }
}

static TABLE: LazyLock<EdgeTable> = LazyLock::new(build_table);

/// `Edges.getEdges(int size)`.
///
/// Java takes `size` directly (indexing `edges[size - 1]`), so a size of `0`
/// panics exactly like upstream's bounds check.
pub fn edges(size: i32) -> &'static [Point2] {
    if !(1..=MAX_BLOCK_SIZE).contains(&size) {
        panic!("Block size must be between 0 and {MAX_BLOCK_SIZE}");
    }
    &TABLE.edges[(size - 1) as usize]
}

/// `Edges.getInsideEdges(int size)`.
pub fn inside_edges(size: i32) -> &'static [Point2] {
    if !(1..=MAX_BLOCK_SIZE).contains(&size) {
        panic!("Block size must be between 0 and {MAX_BLOCK_SIZE}");
    }
    &TABLE.inside[(size - 1) as usize]
}

/// `Edges.getFacingEdge(Block, int, int, Tile)` — the tile of `block` placed at
/// `(tilex, tiley)` that faces `other`. The caller supplies the resolved tiles
/// because there is no global `Vars.world`.
pub fn facing_edge_xy(block_size: i32, is_multiblock: bool, tilex: i32, tiley: i32, ox: i32, oy: i32) -> (i32, i32) {
    if !is_multiblock {
        return (tilex, tiley);
    }
    let size = block_size;
    let cx = Mathf::clamp(ox - tilex, -(size - 1) / 2, size / 2);
    let cy = Mathf::clamp(oy - tiley, -(size - 1) / 2, size / 2);
    (tilex + cx, tiley + cy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_one_has_four_edges() {
        let e = edges(1);
        assert_eq!(e.len(), 4);
        // Sorted by angle.
        let angles: Vec<f32> =
            e.iter().map(|p| Mathf::angle(p.x as f32, p.y as f32)).collect();
        let mut sorted = angles.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(angles, sorted);
    }

    #[test]
    fn size_two_edges_and_inside() {
        let e = edges(2);
        assert_eq!(e.len(), 8);
        let i = inside_edges(2);
        assert_eq!(i.len(), 8);
        // For size 2, lo = -1, hi = 1.
        for p in i {
            assert!(p.x >= -1 && p.x <= 1);
            assert!(p.y >= -1 && p.y <= 1);
        }
    }

    #[test]
    #[should_panic]
    fn out_of_range_panics() {
        edges(0);
    }

    #[test]
    fn facing_edge_clamps_to_multiblock_bounds() {
        // 3x3 block centered at (10, 10): facing (30, 30) clamps to (11, 11).
        assert_eq!(facing_edge_xy(3, true, 10, 10, 30, 30), (11, 11));
        // Single-tile blocks return themselves.
        assert_eq!(facing_edge_xy(1, false, 10, 10, 30, 30), (10, 10));
    }
}