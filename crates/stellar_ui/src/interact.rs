use fent_ecs::prelude::*;
use glam::Vec2;
use stellar_input::prelude::*;
use stellar_math::prelude::*;

use crate::{UiConfig, layout::UiLayout, paint::Rectangle};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonState {
    #[default]
    Idle,
    Hovered,
    Pressed,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Button {
    pub state: ButtonState,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct BlocksPointer;

#[derive(Component, Clone, Copy)]
pub struct ButtonColours {
    pub normal: Colour,
    pub hovered: Colour,
    pub pressed: Colour,
}

#[derive(Message, Clone, Copy)]
pub enum UiEvent {
    Clicked(Entity),
    HoverStart(Entity),
    HoverEnd(Entity),
}

#[derive(Resource, Default)]
pub struct UiState {
    pub pointer_over_ui: bool,
    pub hovered: Option<Entity>,
}

pub(crate) fn ui_interaction(
    config: Res<UiConfig>,
    layout: Res<UiLayout>,
    mut state: ResMut<UiState>,
    mut mouse: MessageReader<MouseEvent>,
    mut events: MessageWriter<UiEvent>,
    mut cursor: Local<Vec2>,
    mut pressed_on: Local<Option<Entity>>,
    mut widgets: Query<(Entity, Option<&mut Button>, Option<&BlocksPointer>)>,
) {
    let mut clicks: Vec<bool> = Vec::new();

    for event in mouse.read() {
        match event {
            MouseEvent::CursorMoved { position, .. } => *cursor = *position,
            MouseEvent::ButtonDown {
                button: MouseButton::Left,
                ..
            } => clicks.push(true),
            MouseEvent::ButtonUp {
                button: MouseButton::Left,
                ..
            } => clicks.push(false),
            _ => {}
        }
    }

    let point = *cursor / config.scale;

    let mut top: Option<Entity> = None;
    let mut top_is_button = false;

    for &entity in layout.order.iter().rev() {
        let Some(computed) = layout.computed.get(&entity) else {
            continue;
        };

        if !computed.hit(point) {
            continue;
        }

        let Some((_, button, blocker)) = widgets.get_mut(entity) else {
            continue;
        };

        if button.is_some() || blocker.is_some() {
            top = Some(entity);
            top_is_button = button.is_some();
            break;
        }
    }

    let hovered = if top_is_button { top } else { None };

    if state.hovered != hovered {
        if let Some(previous) = state.hovered {
            events.write(UiEvent::HoverEnd(previous));
        }

        if let Some(next) = hovered {
            events.write(UiEvent::HoverStart(next));
        }

        state.hovered = hovered;
    }

    state.pointer_over_ui = top.is_some();

    for down in clicks {
        if down {
            *pressed_on = hovered;
        } else {
            if let Some(pressed) = *pressed_on
                && Some(pressed) == hovered
            {
                events.write(UiEvent::Clicked(pressed));
            }

            *pressed_on = None;
        }
    }

    for (entity, button, _) in widgets.iter_mut() {
        let Some(button) = button else {
            continue;
        };

        button.state = if *pressed_on == Some(entity) && hovered == Some(entity) {
            ButtonState::Pressed
        } else if hovered == Some(entity) {
            ButtonState::Hovered
        } else {
            ButtonState::Idle
        };
    }
}

pub(crate) fn style_buttons(mut buttons: Query<(&Button, &ButtonColours, &mut Rectangle)>) {
    for (button, colours, rectangle) in buttons.iter_mut() {
        rectangle.colour = match button.state {
            ButtonState::Idle => colours.normal,
            ButtonState::Hovered => colours.hovered,
            ButtonState::Pressed => colours.pressed,
        };
    }
}
