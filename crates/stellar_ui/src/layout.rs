use std::collections::BTreeMap;

use fent_ecs::prelude::*;
use glam::Vec2;
use stellar_assets::prelude::*;
use stellar_gpu::prelude::*;
use stellar_window::prelude::*;

use crate::{
    UiConfig, UiTheme,
    node::{ComputedNode, Node, Order, Parent},
    paint::Text,
    style::{Align, Direction, Justify, Length, Placement, Style},
    text::Font,
};

#[derive(Resource, Default)]
pub struct UiLayout {
    pub(crate) computed: BTreeMap<Entity, ComputedNode>,
    pub(crate) order: Vec<Entity>,
}

impl UiLayout {
    pub fn get(&self, entity: Entity) -> Option<&ComputedNode> {
        self.computed.get(&entity)
    }
}

pub(crate) struct LayoutNode {
    pub style: Style,
    pub text: Option<Vec2>,
    pub children: Vec<usize>,
    pub intrinsic: Vec2,
    pub position: Vec2,
    pub size: Vec2,
    pub content_position: Vec2,
    pub clip: [f32; 4],
}

impl LayoutNode {
    pub fn new(style: Style, text: Option<Vec2>) -> Self {
        Self {
            style,
            text,
            children: Vec::new(),
            intrinsic: Vec2::ZERO,
            position: Vec2::ZERO,
            size: Vec2::ZERO,
            content_position: Vec2::ZERO,
            clip: [0.0; 4],
        }
    }
}

fn main_cross(direction: Direction, v: Vec2) -> (f32, f32) {
    match direction {
        Direction::Row => (v.x, v.y),
        Direction::Column => (v.y, v.x),
    }
}

fn compose(direction: Direction, main: f32, cross: f32) -> Vec2 {
    match direction {
        Direction::Row => Vec2::new(main, cross),
        Direction::Column => Vec2::new(cross, main),
    }
}

fn is_flow(nodes: &[LayoutNode], index: usize) -> bool {
    matches!(nodes[index].style.placement, Placement::Flow)
}

fn resolve(length: Length, parent: f32, auto: f32) -> f32 {
    match length {
        Length::Auto => auto,
        Length::Px(value) => value,
        Length::Percent(percent) => parent * percent / 100.0,
    }
}

fn anchor(start: Option<f32>, end: Option<f32>, parent: f32, size: f32) -> f32 {
    match (start, end) {
        (Some(start), _) => start,
        (None, Some(end)) => parent - end - size,
        (None, None) => 0.0,
    }
}

fn intersect(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

pub(crate) fn layout(nodes: &mut [LayoutNode], roots: &[usize], screen: Vec2) {
    for &root in roots {
        measure(nodes, root);
        place(
            nodes,
            root,
            Vec2::ZERO,
            screen,
            [0.0, 0.0, screen.x, screen.y],
            true,
        );
    }
}

fn measure(nodes: &mut [LayoutNode], index: usize) {
    let children = nodes[index].children.clone();

    for &child in &children {
        measure(nodes, child);
    }

    let style = nodes[index].style;
    let flow: Vec<usize> = children
        .iter()
        .copied()
        .filter(|&child| is_flow(nodes, child))
        .collect();

    let content = match nodes[index].text {
        Some(text) => text,
        None => {
            let mut main = 0.0;
            let mut cross = 0.0f32;

            for &child in &flow {
                let (child_main, child_cross) = main_cross(style.direction, nodes[child].intrinsic);
                main += child_main;
                cross = cross.max(child_cross);
            }

            main += style.gap * flow.len().saturating_sub(1) as f32;
            compose(style.direction, main, cross)
        }
    };

    let auto = content + Vec2::new(style.padding.horizontal(), style.padding.vertical());

    nodes[index].intrinsic = Vec2::new(
        match style.width {
            Length::Px(value) => value,
            _ => auto.x,
        },
        match style.height {
            Length::Px(value) => value,
            _ => auto.y,
        },
    );
}

fn place(
    nodes: &mut [LayoutNode],
    index: usize,
    origin: Vec2,
    parent_size: Vec2,
    clip: [f32; 4],
    fill: bool,
) {
    let style = nodes[index].style;
    let intrinsic = nodes[index].intrinsic;

    let size = Vec2::new(
        resolve(
            style.width,
            parent_size.x,
            if fill { parent_size.x } else { intrinsic.x },
        ),
        resolve(
            style.height,
            parent_size.y,
            if fill { parent_size.y } else { intrinsic.y },
        ),
    );

    let position = match style.placement {
        Placement::Flow => origin,
        Placement::Absolute {
            left,
            top,
            right,
            bottom,
        } => {
            origin
                + Vec2::new(
                    anchor(left, right, parent_size.x, size.x),
                    anchor(top, bottom, parent_size.y, size.y),
                )
        }
    };

    arrange(nodes, index, position, size, clip);
}

fn arrange(
    nodes: &mut [LayoutNode],
    index: usize,
    position: Vec2,
    size: Vec2,
    parent_clip: [f32; 4],
) {
    let style = nodes[index].style;

    let rect = [
        position.x,
        position.y,
        position.x + size.x,
        position.y + size.y,
    ];
    let clip = if style.clip {
        intersect(parent_clip, rect)
    } else {
        parent_clip
    };

    let inner_origin = position + Vec2::new(style.padding.left, style.padding.top);
    let inner_size =
        (size - Vec2::new(style.padding.horizontal(), style.padding.vertical())).max(Vec2::ZERO);

    nodes[index].position = position;
    nodes[index].size = size;
    nodes[index].content_position = inner_origin;
    nodes[index].clip = clip;

    let children = nodes[index].children.clone();
    let flow: Vec<usize> = children
        .iter()
        .copied()
        .filter(|&child| is_flow(nodes, child))
        .collect();

    let (inner_main, inner_cross) = main_cross(style.direction, inner_size);

    let mut bases: Vec<(f32, f32)> = flow
        .iter()
        .map(|&child| {
            let node = &nodes[child];

            let (spec_main, spec_cross) = match style.direction {
                Direction::Row => (node.style.width, node.style.height),
                Direction::Column => (node.style.height, node.style.width),
            };

            let (auto_main, auto_cross) = main_cross(style.direction, node.intrinsic);
            let cross_auto = if style.align == Align::Stretch {
                inner_cross
            } else {
                auto_cross
            };

            (
                resolve(spec_main, inner_main, auto_main),
                resolve(spec_cross, inner_cross, cross_auto),
            )
        })
        .collect();

    let gaps = style.gap * flow.len().saturating_sub(1) as f32;
    let used = bases.iter().map(|base| base.0).sum::<f32>() + gaps;
    let mut free = inner_main - used;

    let grow_total: f32 = flow.iter().map(|&child| nodes[child].style.grow).sum();

    if free > 0.0 && grow_total > 0.0 {
        for (slot, &child) in flow.iter().enumerate() {
            bases[slot].0 += free * nodes[child].style.grow / grow_total;
        }
        free = 0.0;
    }

    let free = free.max(0.0);

    let (mut cursor, spacing) = match style.justify {
        Justify::Start => (0.0, 0.0),
        Justify::Center => (free * 0.5, 0.0),
        Justify::End => (free, 0.0),
        Justify::SpaceBetween if flow.len() > 1 => (0.0, free / (flow.len() - 1) as f32),
        Justify::SpaceBetween => (0.0, 0.0),
    };

    for (slot, &child) in flow.iter().enumerate() {
        let (main, cross) = bases[slot];

        let offset = match style.align {
            Align::Start | Align::Stretch => 0.0,
            Align::Center => (inner_cross - cross) * 0.5,
            Align::End => inner_cross - cross,
        };

        let child_position = inner_origin + compose(style.direction, cursor, offset);
        let child_size = compose(style.direction, main, cross);

        arrange(nodes, child, child_position, child_size, clip);

        cursor += main + style.gap + spacing;
    }

    for &child in &children {
        if !is_flow(nodes, child) {
            place(nodes, child, position, size, clip, false);
        }
    }
}

pub(crate) fn compute_layout(
    config: Res<UiConfig>,
    theme: Res<UiTheme>,
    fonts: Res<Assets<Font>>,
    mut output: ResMut<UiLayout>,
    windows: Query<&WindowSurface, With<PrimaryWindow>>,
    nodes: Query<(
        Entity,
        &Node,
        Option<&Parent>,
        Option<&Order>,
        Option<&Text>,
    )>,
) {
    output.computed.clear();
    output.order.clear();

    let Some(surface) = windows.iter().next() else {
        return;
    };

    let [width, height] = surface.size();
    let screen = Vec2::new(width as f32, height as f32) / config.scale;

    let mut entities: Vec<Entity> = Vec::new();
    let mut arena: Vec<LayoutNode> = Vec::new();
    let mut parents: Vec<Option<Entity>> = Vec::new();
    let mut orders: Vec<i32> = Vec::new();
    let mut index: BTreeMap<Entity, usize> = BTreeMap::new();

    for (entity, node, parent, order, text) in nodes.iter() {
        if node.style.hidden {
            continue;
        }

        let measured = text.map(|text| {
            text.font
                .as_ref()
                .or(theme.font.as_ref())
                .and_then(|handle| fonts.get(handle))
                .map_or(Vec2::ZERO, |font| font.measure(&text.value, text.size))
        });

        index.insert(entity, arena.len());
        entities.push(entity);
        arena.push(LayoutNode::new(node.style, measured));
        parents.push(parent.map(|parent| parent.0));
        orders.push(order.map_or(0, |order| order.0));
    }

    let mut roots: Vec<(i32, usize)> = Vec::new();
    let mut children: Vec<Vec<(i32, usize)>> = vec![Vec::new(); arena.len()];

    for i in 0..arena.len() {
        match parents[i] {
            None => roots.push((orders[i], i)),
            Some(parent) => {
                if let Some(&parent_index) = index.get(&parent) {
                    children[parent_index].push((orders[i], i));
                }
            }
        }
    }

    roots.sort_by_key(|(order, _)| *order);

    for (i, list) in children.iter_mut().enumerate() {
        list.sort_by_key(|(order, _)| *order);
        arena[i].children = list.iter().map(|(_, child)| *child).collect();
    }

    let roots: Vec<usize> = roots.into_iter().map(|(_, root)| root).collect();

    layout(&mut arena, &roots, screen);

    let mut stack: Vec<usize> = roots.iter().rev().copied().collect();

    while let Some(i) = stack.pop() {
        output.order.push(entities[i]);
        output.computed.insert(
            entities[i],
            ComputedNode {
                position: arena[i].position,
                size: arena[i].size,
                content_position: arena[i].content_position,
                clip: arena[i].clip,
            },
        );

        for &child in arena[i].children.iter().rev() {
            stack.push(child);
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::style::Edges;

    fn node(style: Style) -> LayoutNode {
        LayoutNode::new(style, None)
    }

    fn fixed(width: f32, height: f32) -> Style {
        Style::default().size(Length::Px(width), Length::Px(height))
    }

    const SCREEN: Vec2 = Vec2::new(800.0, 600.0);

    #[test]
    fn grow_fills_the_remaining_row() {
        let mut nodes = vec![
            node(Style::row().size(Length::Px(300.0), Length::Px(50.0))),
            node(fixed(100.0, 20.0)),
            node(Style::default().grow(1.0)),
            node(fixed(100.0, 20.0)),
        ];
        nodes[0].children = vec![1, 2, 3];

        layout(&mut nodes, &[0], SCREEN);

        assert_eq!(nodes[2].size.x, 100.0);
        assert_eq!(nodes[3].position.x, 200.0);
    }

    #[test]
    fn padding_and_gap_offset_children() {
        let mut nodes = vec![
            node(Style::column().padding(Edges::all(10.0)).gap(5.0)),
            node(fixed(50.0, 20.0)),
            node(fixed(50.0, 30.0)),
        ];
        nodes[0].children = vec![1, 2];

        layout(&mut nodes, &[0], SCREEN);

        assert_eq!(nodes[1].position, Vec2::new(10.0, 10.0));
        assert_eq!(nodes[2].position, Vec2::new(10.0, 35.0));
    }

    #[test]
    fn centred_child_is_centred_on_both_axes() {
        let mut nodes = vec![
            node(
                Style::row()
                    .size(Length::Px(200.0), Length::Px(100.0))
                    .justify(Justify::Center)
                    .align(Align::Center),
            ),
            node(fixed(50.0, 20.0)),
        ];
        nodes[0].children = vec![1];

        layout(&mut nodes, &[0], SCREEN);

        assert_eq!(nodes[1].position, Vec2::new(75.0, 40.0));
    }

    #[test]
    fn space_between_spreads_the_free_space() {
        let mut nodes = vec![
            node(
                Style::row()
                    .size(Length::Px(300.0), Length::Px(50.0))
                    .justify(Justify::SpaceBetween),
            ),
            node(fixed(50.0, 20.0)),
            node(fixed(50.0, 20.0)),
            node(fixed(50.0, 20.0)),
        ];
        nodes[0].children = vec![1, 2, 3];

        layout(&mut nodes, &[0], SCREEN);

        assert_eq!(nodes[1].position.x, 0.0);
        assert_eq!(nodes[2].position.x, 125.0);
        assert_eq!(nodes[3].position.x, 250.0);
    }

    #[test]
    fn absolute_child_anchors_to_the_bottom_right() {
        let mut nodes = vec![
            node(fixed(400.0, 300.0)),
            node(fixed(50.0, 20.0).absolute(None, None, Some(10.0), Some(10.0))),
        ];
        nodes[0].children = vec![1];

        layout(&mut nodes, &[0], SCREEN);

        assert_eq!(nodes[1].position, Vec2::new(340.0, 270.0));
    }

    #[test]
    fn text_sizes_its_node() {
        let mut nodes = vec![
            node(Style::column()),
            LayoutNode::new(
                Style::default().padding(Edges::all(4.0)),
                Some(Vec2::new(80.0, 16.0)),
            ),
        ];
        nodes[0].children = vec![1];

        layout(&mut nodes, &[0], SCREEN);

        assert_eq!(nodes[1].size, Vec2::new(88.0, 24.0));
        assert_eq!(nodes[1].content_position, Vec2::new(4.0, 4.0));
    }

    #[test]
    fn clipping_is_inherited_by_children() {
        let mut nodes = vec![
            node(fixed(100.0, 100.0).clip()),
            node(fixed(300.0, 300.0).absolute(Some(0.0), Some(0.0), None, None)),
        ];
        nodes[0].children = vec![1];

        layout(&mut nodes, &[0], SCREEN);

        assert_eq!(nodes[1].clip, [0.0, 0.0, 100.0, 100.0]);
    }
}
