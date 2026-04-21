use bevy::prelude::*;
use bevy::ui::{self, UiRect, Val};
use bevy::text::TextOverflow;

use super::{GameState, MenuAction, MenuButton, UiTheme, SelectedWorld, WorldList};
use crate::game::world::WorldManager;

/// Build the world selection menu
pub fn build_worlds_menu(commands: &mut Commands, theme: &Theme) -> Entity {
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            background_color: BackgroundColor(Color::rgba(0.0, 0.0, 0.0, 0.9)),
            ..default()
        })
        .with_children(|parent| {
            // Title
            parent
                .spawn(TextBundle::from_section(
                    "Worlds",
                    TextStyle {
                        font_size: 48.0,
                        color: theme.accent,
                        ..default()
                    },
                ))
                .with_style(Style {
                    margin: ui::Margin::new(Val::Px(0.0), Val::Px(30.0), Val::Px(0.0), Val::Px(0.0)),
                    ..default()
                });
            
            // World list container
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Px(500.0),
                        height: Val::Px(300.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        border: UiBorder::all(UiBorder::stroke(
                            2.0,
                            theme.accent.with_alpha(0.3),
                        )),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::rgb(0.05, 0.05, 0.1)),
                    ..default()
                })
                .insert(WorldList)
                .with_children(|list| {
                    // Placeholder for world list items - will be filled dynamically
                    list.spawn(TextBundle::from_section(
                        "No worlds yet. Create one!",
                        TextStyle {
                            font_size: 18.0,
                            color: theme.text.with_alpha(0.6),
                            ..default()
                        },
                    ));
                });
            
            // Create world input section
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Px(400.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: ui::Margin::top(Val::Px(20.0)),
                        ..default()
                    },
                    ..default()
                })
                .with_children(|inputs| {
                    // World name input
                    inputs.spawn(TextBundle::from_section(
                        "World Name:",
                        TextStyle {
                            font_size: 16.0,
                            color: theme.text,
                            ..default()
                        },
                    ));
                    
                    // Create button
                    inputs
                        .spawn(ButtonBundle {
                            style: Style {
                                width: Val::Px(200.0),
                                height: Val::Px(40.0),
                                margin: ui::Margin::top(Val::Px(10.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            background_color: BackgroundColor(theme.accent),
                            border_radius: BorderRadius::px(6.0),
                            ..default()
                        })
                        .insert(MenuButton { action: MenuAction::CreateWorld })
                        .with_children(|btn| {
                            btn.spawn(TextBundle::from_section(
                                "Create World",
                                TextStyle {
                                    font_size: 18.0,
                                    color: Color:: BLACK,
                                    ..default()
                                },
                            ));
                        });
                });
            
            // Back button
            parent
                .spawn(ButtonBundle {
                    style: Style {
                        width: Val::Px(150.0),
                        height: Val::Px(40.0),
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(30.0),
                        left: Val::Px(30.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: BackgroundColor(theme.button_normal),
                    border_radius: BorderRadius::px(6.0),
                    ..default()
                })
                .insert(MenuButton { action: MenuAction::Play }) // Go back to main menu
                .with_children(|btn| {
                    btn.spawn(TextBundle::from_section(
                        "Back",
                        TextStyle {
                            font_size: 18.0,
                            color: theme.text,
                            ..default()
                        },
                    ));
                });
        })
        .id()
}