use bevy::prelude::*;
use bevy::ui::{self, UiRect, Val};

use super::{GameState, MenuAction, MenuButton, Theme, TitleText, UiTheme};

/// Build the main menu UI
pub fn build_main_menu(commands: &mut Commands, theme: &Theme) -> Entity {
    let font = commands.get_resource::<bevy::text::Font>().cloned();
    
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
            background_color: BackgroundColor(Color::rgba(0.0, 0.0, 0.0, 0.85)),
            ..default()
        })
        .with_children(|parent| {
            // Title
            parent
                .spawn(TextBundle::from_section(
                    "VoxelCraft",
                    TextStyle {
                        font_size: 72.0,
                        color: theme.accent,
                        ..default()
                    },
                )
                .with_style(Style {
                    margin: ui::Margin::bottom(Val::Px(60.0)),
                    ..default()
                }))
                .insert(TitleText);
            
            // Subtitle
            parent
                .spawn(TextBundle::from_section(
                    "A Rust Minecraft Clone",
                    TextStyle {
                        font_size: 24.0,
                        color: theme.text.with_alpha(0.7),
                        ..default()
                    },
                ))
                .with_style(Style {
                    margin: ui::Margin::bottom(Val::Px(60.0)),
                    ..default()
                });
            
            // Play button
            build_menu_button(parent, "Play", MenuAction::Play, theme);
            
            // Worlds button
            build_menu_button(parent, "Worlds", MenuAction::Worlds, theme);
            
            // Quit button  
            build_menu_button(parent, "Quit", MenuAction::Quit, theme);
            
            // Version
            parent
                .spawn(TextBundle::from_section(
                    "v0.1.0",
                    TextStyle {
                        font_size: 14.0,
                        color: theme.text.with_alpha(0.5),
                        ..default()
                    },
                ))
                .with_style(Style {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(20.0),
                    right: Val::Px(20.0),
                    ..default()
                });
        })
        .id()
}

/// Build a single menu button
fn build_menu_button<'a>(
    parent: &'a mut ChildBuilder,
    text: &str,
    action: MenuAction,
    theme: &Theme,
) -> Entity {
    parent
        .spawn(ButtonBundle {
            style: Style {
                width: Val::Px(250.0),
                height: Val::Px(50.0),
                margin: ui::Margin::vertical(Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            background_color: BackgroundColor(theme.button_normal),
            border_radius: BorderRadius::px(8.0),
            border: UiBorder::all(UiBorder::stroke(
                2.0,
                theme.accent.with_alpha(0.5),
            )),
            ..default()
        })
        .insert(MenuButton { action })
        .with_children(|parent| {
            parent.spawn(TextBundle::from_section(
                text,
                TextStyle {
                    font_size: 22.0,
                    color: theme.text,
                    ..default()
                },
            ));
        })
        .id()
}

/// System to handle button interactions
pub fn button_interaction_system(
    mut commands: Commands,
    theme: Res<UiTheme>,
    mut query: Query<(&MenuButton, &mut BackgroundColor), Changed<BackgroundColor>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (button, mut color) in query.iter_mut() {
        // Button styles handled by interaction - color changes on hover automatically
        let action = button.action;
        match action {
            MenuAction::Quit => {
                // Exit handled elsewhere
            }
            _ => {}
        }
    }
}