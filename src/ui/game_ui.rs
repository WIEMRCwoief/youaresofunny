use bevy::prelude::*;
use bevy::ui::{self, UiRect, Val};

use super::{Crosshair, BlockNameDisplay, HotbarSlot};
use crate::game::player::Inventory;
use crate::game::blocks::BlockType;

/// Build the in-game HUD (crosshair and hotbar)
pub fn build_game_hud(commands: &mut Commands, theme: &Theme) -> Entity {
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            background_color: BackgroundColor(Color::NONE),
            ..default()
        })
        .with_children(|parent| {
            // Top row - debug info (coordinates) - optional, hidden by default
            // We'll keep it clean and not show coordinates
            
            // Crosshair (center)
            parent
                .spawn(NodeBundle {
                    style: Style {
                        position_type: PositionType::Absolute,
                        width: Val::Px(20.0),
                        height: Val::Px(20.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::NONE),
                    ..default()
                })
                .insert(Crosshair)
                .with_children(|ch| {
                    // Horizontal line
                    ch.spawn(NodeBundle::style(Style {
                        width: Val::Px(20.0),
                        height: Val::Px(2.0),
                        position_type: PositionType::Absolute,
                        top: Val::Px(9.0),
                        ..default()
                    }).with_background_color(Color::WHITE));
                    
                    // Vertical line
                    ch.spawn(NodeBundle::style(Style {
                        width: Val::Px(2.0),
                        height: Val::Px(20.0),
                        position_type: PositionType::Absolute,
                        left: Val::Px(9.0),
                        ..default()
                    }).with_background_color(Color::WHITE));
                });
            
            // Bottom row - hotbar
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Px(468.0), // 9 * 52 (48 + 4 padding)
                        height: Val::Px(60.0),
                        margin: ui::Margin::bottom(Val::Px(20.0)),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::rgba(0.0, 0.0, 0.0, 0.5)),
                    ..default()
                })
                .with_children(|hotbar| {
                    for i in 0..9 {
                        let is_selected = i == 0; // First slot selected by default
                        
                        hotbar.spawn(NodeBundle {
                            style: Style {
                                width: Val::Px(48.0),
                                height: Val::Px(48.0),
                                margin: ui::Margin::all(Val::Px(2.0)),
                                border: if is_selected {
                                    UiBorder::all(UiBorder::stroke(2.0, Color::WHITE))
                                } else {
                                    UiBorder::all(UiBorder::stroke(1.0, Color::GRAY.with_alpha(0.3)))
                                },
                                ..default()
                            },
                            background_color: BackgroundColor(
                                if is_selected {
                                    Color::rgb(0.3, 0.3, 0.4)
                                } else {
                                    Color::rgb(0.15, 0.15, 0.2)
                                }
                            ),
                            border_radius: BorderRadius::px(4.0),
                            ..default()
                        })
                        .insert(HotbarSlot { index: i })
                        .with_children(|slot| {
                            // Block color preview (simple colored square)
                            let block_type = get_hotbar_block(i);
                            slot.spawn(NodeBundle {
                                style: Style {
                                    width: Val::Px(36.0),
                                    height: Val::Px(36.0),
                                    ..default()
                                },
                                background_color: BackgroundColor(block_type.get_color()),
                                ..default()
                            });
                        });
                    }
                });
        })
        .id()
}

/// Get block type for hotbar slot
fn get_hotbar_block(slot: usize) -> BlockType {
    match slot {
        0 => BlockType::Grass,
        1 => BlockType::Dirt,
        2 => BlockType::Stone,
        3 => BlockType::Sand,
        4 => BlockType::OakWood,
        5 => BlockType::OakLeaves,
        6 => BlockType::Cobblestone,
        7 => BlockType::CoalOre,
        8 => BlockType::Stone,
        _ => BlockType::Air,
    }
}

/// Build pause menu
pub fn build_pause_menu(commands: &mut Commands, theme: &Theme) -> Entity {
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
            background_color: BackgroundColor(Color::rgba(0.0, 0.0, 0.0, 0.7)),
            ..default()
        })
        .with_children(|parent| {
            // Paused text
            parent
                .spawn(TextBundle::from_section(
                    "Paused",
                    TextStyle {
                        font_size: 48.0,
                        color: theme.accent,
                        ..default()
                    },
                ))
                .with_style(Style {
                    margin: ui::Margin::bottom(Val::Px(40.0)),
                    ..default()
                });
            
            // Resume button
            parent
                .spawn(ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(45.0),
                        margin: ui::Margin::vertical(Val::Px(6.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: BackgroundColor(theme.button_normal),
                    border_radius: BorderRadius::px(6.0),
                    ..default()
                })
                .insert(MenuButton { action: MenuAction::Resume })
                .with_children(|btn| {
                    btn.spawn(TextBundle::from_section(
                        "Resume",
                        TextStyle {
                            font_size: 20.0,
                            color: theme.text,
                            ..default()
                        },
                    ));
                });
            
            // Quit to menu button
            parent
                .spawn(ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(45.0),
                        margin: ui::Margin::vertical(Val::Px(6.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: BackgroundColor(theme.button_normal),
                    border_radius: BorderRadius::px(6.0),
                    ..default()
                })
                .insert(MenuButton { action: MenuAction::QuitToMenu })
                .with_children(|btn| {
                    btn.spawn(TextBundle::from_section(
                        "Quit to Menu",
                        TextStyle {
                            font_size: 20.0,
                            color: theme.text,
                            ..default()
                        },
                    ));
                });
        })
        .id()
}