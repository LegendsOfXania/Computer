use std::collections::HashMap;

use dioxus_flow::{LayoutNode, compute_layout, prelude::*};

const GAP: f64 = 40.0;
const MARGIN: f64 = 60.0;

pub fn layout(
    sizes: Vec<(String, Size)>,
    edges: &[Edge],
    is_static: bool,
    width: f64,
) -> HashMap<String, Point> {
    if is_static {
        return wrap(&sizes, width);
    }

    let nodes: Vec<_> = sizes
        .into_iter()
        .map(|(id, size)| LayoutNode { id, size })
        .collect();

    let links: Vec<_> = edges
        .iter()
        .map(|edge| (edge.source.clone(), edge.target.clone()))
        .collect();

    let mut positions = compute_layout(
        &nodes,
        &links,
        &LayoutOptions::default().direction(LayoutDirection::LeftToRight),
    );

    let min_x = positions
        .values()
        .map(|p| p.x)
        .fold(f64::INFINITY, f64::min);
    let min_y = positions
        .values()
        .map(|p| p.y)
        .fold(f64::INFINITY, f64::min);

    for position in positions.values_mut() {
        position.x -= min_x;
        position.y -= min_y;
    }

    positions
}

fn wrap(sizes: &[(String, Size)], width: f64) -> HashMap<String, Point> {
    let limit = (width - 2.0 * MARGIN).max(1.0);
    let (mut x, mut y, mut row) = (0.0_f64, 0.0_f64, 0.0_f64);

    sizes
        .iter()
        .map(|(id, size)| {
            if x > 0.0 && x + size.width > limit {
                x = 0.0;
                y += row + GAP;
                row = 0.0;
            }

            let position = Point::new(x, y);

            x += size.width + GAP;
            row = row.max(size.height);

            (id.clone(), position)
        })
        .collect()
}
