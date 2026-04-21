use bevy::prelude::*;
use bevy::window::CursorGrabMode;
use log::info;
use voxelcraft::{
    game::player::{FirstPersonCamera, PlayerPhysics, Inventory, BlockBreak},
    ui::{GameState, UiTheme, MenuButton, MenuAction},
};

fn main() {
    env_logger::init();
    info!("Starting VoxelCraft...");
    
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "VoxelCraft".into(),
                resolution: (1280, 720).into(),
                cursor: Cursor {
                    visible: true,
                    grab_mode: CursorGrabMode::None,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .add_state::<GameState>()
        .init_resource::<UiTheme>()
        .add_systems(OnEnter(GameState::MainMenu), setup_main_menu)
        .add_systems(OnEnter(GameState::Playing), setup_game)
        .add_systems(OnEnter(GameState::Pause), setup_pause_menu)
        .add_systems(OnExit(GameState::Playing), cleanup_game)
        .add_systems(Update, menu_button_system.run_if(in_state(GameState::MainMenu)))
        .add_systems(Update, pause_menu_system.run_if(in_state(GameState::Pause)))
        .add_systems(Update, player_input_system.run_if(in_state(GameState::Playing)))
        .add_systems(Update, player_physics_system.run_if(in_state(GameState::Playing)))
        .run();
}

fn setup_main_menu(mut commands: Commands, theme: Res<UiTheme>) {
    commands.spawn(Camera2dBundle::default());
    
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
            parent.spawn(TextBundle::from_section(
                "VoxelCraft",
                TextStyle { font_size: 72.0, color: theme.0.accent, ..default() },
            ));
            
            parent.spawn(TextBundle::from_section(
                "A Rust Minecraft Clone",
                TextStyle { font_size: 24.0, color: theme.0.text.with_alpha(0.7), ..default() },
            ));
            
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
                    background_color: BackgroundColor(theme.0.button_normal),
                    border_radius: BorderRadius::px(8.0),
                    ..default()
                })
                .insert(MenuButton { action: MenuAction::Play })
                .with_children(|p| p.spawn(TextBundle::from_section(
                    "Play", TextStyle { font_size: 22.0, color: theme.0.text, ..default() },
                )));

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
                    background_color: BackgroundColor(theme.0.button_normal),
                    border_radius: BorderRadius::px(8.0),
                    ..default()
                })
                .insert(MenuButton { action: MenuAction::Quit })
                .with_children(|p| p.spawn(TextBundle::from_section(
                    "Quit", TextStyle { font_size: 22.0, color: theme.0.text, ..default() },
                )));
        });
}

fn setup_game(mut commands: Commands) {
    commands.spawn((
        Camera3dBundle::default(),
        FirstPersonCamera::default(),
        PlayerPhysics::default(),
        Inventory::default(),
        BlockBreak::default(),
    ));
    
    commands.spawn((
        PbrBundle {
            mesh: commands.add(Mesh::from(shape::Cube { size: 1.0 })),
            material: commands.add(StandardMaterial {
                base_color: Color::rgb(0.30, 0.60, 0.16),
                ..default()
            }),
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
    ));
}

fn setup_pause_menu(mut commands: Commands, theme: Res<UiTheme>) {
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
            parent.spawn(TextBundle::from_section(
                "Paused", TextStyle { font_size: 48.0, color: theme.0.accent, ..default() },
            ));
            
            parent
                .spawn(ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(45.0),
                        ..default()
                    },
                    background_color: BackgroundColor(theme.0.button_normal),
                    border_radius: BorderRadius::px(6.0),
                    ..default()
                })
                .insert(MenuButton { action: MenuAction::Resume })
                .with_children(|p| p.spawn(TextBundle::from_section(
                    "Resume", TextStyle { font_size: 20.0, color: theme.0.text, ..default() },
                )));

            parent
                .spawn(ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(45.0),
                        ..default()
                    },
                    background_color: BackgroundColor(theme.0.button_normal),
                    border_radius: BorderRadius::px(6.0),
                    ..default()
                })
                .insert(MenuButton { action: MenuAction::QuitToMenu })
                .with_children(|p| p.spawn(TextBundle::from_section(
                    "Quit to Menu", TextStyle { font_size: 20.0, color: theme.0.text, ..default() },
                )));
        });
}

fn cleanup_game(mut commands: Commands, query: Query<Entity>, mut windows: Query<&mut Window>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor.grab_mode = CursorGrabMode::None;
        window.cursor.visible = true;
    }
}

fn menu_button_system(mut next_state: ResMut<NextState<GameState>>, mut query: Query<(&MenuButton, &mut Interaction)>) {
    for (button, interaction) in query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match button.action {
                MenuAction::Play => next_state.set(GameState::Playing),
                MenuAction::Quit => std::process::exit(0),
                _ => {}
            }
            *interaction = Interaction::None;
        }
    }
}

fn pause_menu_system(mut next_state: ResMut<NextState<GameState>>, mut query: Query<(&MenuButton, &mut Interaction)>, mut windows: Query<&mut Window>) {
    for (button, interaction) in query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match button.action {
                MenuAction::Resume => {
                    next_state.set(GameState::Playing);
                    if let Ok(mut window) = windows.get_single_mut() {
                        window.cursor.grab_mode = CursorGrabMode::Locked;
                        window.cursor.visible = false;
                    }
                }
                MenuAction::QuitToMenu => next_state.set(GameState::MainMenu),
                _ => {}
            }
            *interaction = Interaction::None;
        }
    }
}

use bevy::input::mouse::MouseMotion;
use bevy::prelude::ui;

const MOVE_SPEED: f32 = 5.0;
const JUMP_FORCE: f32 = 8.0;
const GRAVITY: f32 = 20.0;
const MOUSE_SENSITIVITY: f32 = 0.002;

fn player_input_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: EventReader<MouseMotion>,
    mut camera_query: Query<(&mut Transform, &mut FirstPersonCamera, &mut PlayerPhysics, &mut Inventory)>,
    mut windows: Query<&mut Window>,
) {
    if let Ok((mut transform, mut camera, mut physics, mut inventory)) = camera_query.get_single_mut() {
        let mut window = windows.single_mut();
        for motion in mouse_motion.read() {
            if window.cursor.grab_mode == CursorGrabMode::Locked {
                camera.yaw -= motion.delta.x * MOUSE_SENSITIVITY;
                camera.pitch -= motion.delta.y * MOUSE_SENSITIVITY;
                camera.pitch = camera.pitch.clamp(-1.5, 1.5);
                transform.rotation = Quat::from_rotation_y(camera.yaw) * Quat::from_rotation_x(camera.pitch);
            }
        }
        
        let mut movement = Vec3::ZERO;
        if window.cursor.grab_mode == CursorGrabMode::Locked {
            let forward = camera.forward().with_y(0.0).normalize();
            let right = camera.right();
            
            if keyboard.pressed(KeyCode::KeyW) { movement += forward; }
            if keyboard.pressed(KeyCode::KeyS) { movement -= forward; }
            if keyboard.pressed(KeyCode::KeyA) { movement -= right; }
            if keyboard.pressed(KeyCode::KeyD) { movement += right; }
            
            if keyboard.just_pressed(KeyCode::Space) && physics.on_ground {
                physics.velocity.y = JUMP_FORCE;
                physics.on_ground = false;
            }
        }
        
        if movement.length() > 0.0 { movement = movement.normalize() * MOVE_SPEED; }
        physics.velocity.x = movement.x;
        physics.velocity.z = movement.z;
        
        if !physics.is_flying { physics.velocity.y -= GRAVITY * 0.016; }
    }
}

fn player_physics_system(mut query: Query<(&mut Transform, &mut PlayerPhysics), With<FirstPersonCamera>>) {
    if let Ok((mut transform, mut physics)) = query.get_single_mut() {
        let dx = physics.velocity.x * 0.016;
        let dy = physics.velocity.y * 0.016;
        let dz = physics.velocity.z * 0.016;
        
        transform.translation.x += dx;
        transform.translation.z += dz;
        
        if transform.translation.y <= 2.0 {
            transform.translation.y = 2.0;
            physics.velocity.y = 0.0;
            physics.on_ground = true;
        } else {
            transform.translation.y += dy;
        }
        
        transform.translation.x = transform.translation.x.clamp(-120.0, 120.0);
        transform.translation.z = transform.translation.z.clamp(-120.0, 120.0);
        transform.translation.y = transform.translation.y.clamp(2.0, 50.0);
    }
}