use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::window::CursorGrabMode;

use crate::game::{FirstPersonCamera, PlayerPhysics, Inventory};

const MOVE_SPEED: f32 = 5.0;
const JUMP_FORCE: f32 = 8.0;
const GRAVITY: f32 = 20.0;
const TERMINAL_VELOCITY: f32 = 30.0;
const MOUSE_SENSITIVITY: f32 = 0.002;

pub fn player_input_system(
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
            
            if keyboard.pressed(KeyCode::KeyW) {
                movement += forward;
            }
            if keyboard.pressed(KeyCode::KeyS) {
                movement -= forward;
            }
            if keyboard.pressed(KeyCode::KeyA) {
                movement -= right;
            }
            if keyboard.pressed(KeyCode::KeyD) {
                movement += right;
            }
            
            if keyboard.just_pressed(KeyCode::Space) && physics.on_ground {
                physics.velocity.y = JUMP_FORCE;
                physics.on_ground = false;
            }
        }
        
        if movement.length() > 0.0 {
            movement = movement.normalize() * MOVE_SPEED;
        }
        
        physics.velocity.x = movement.x;
        physics.velocity.z = movement.z;
        
        if !physics.is_flying {
            physics.velocity.y -= GRAVITY * 0.016;
            physics.velocity.y = physics.velocity.y.max(-TERMINAL_VELOCITY);
        }
        
        for i in 1..=9 {
            if keyboard.just_pressed(KeyCode::Digit1 - 1 + i) {
                inventory.select_slot(i - 1);
            }
        }
    }
}

pub fn player_physics_system(
    mut query: Query<(&mut Transform, &mut PlayerPhysics), With<FirstPersonCamera>>,
    mut world_query: Query<&mut crate::game::world::VoxelWorld>,
) {
    if let Ok(((mut transform, mut physics), world)) = query.get_single_mut().zip(world_query.get_single_mut()) {
        let dx = physics.velocity.x * 0.016;
        let dy = physics.velocity.y * 0.016;
        let dz = physics.velocity.z * 0.016;
        
        let new_x = transform.translation.x + dx;
        let new_y = transform.translation.y + dy;
        let new_z = transform.translation.z + dz;
        
        let ground_y = world.find_ground_at(new_x as i32, new_z as i32) as f32;
        
        transform.translation.x = new_x;
        transform.translation.z = new_z;
        
        if new_y <= ground_y + 1.5 {
            transform.translation.y = ground_y + 1.5;
            physics.velocity.y = 0.0;
            physics.on_ground = true;
        } else {
            transform.translation.y = new_y;
        }
        
        transform.translation.x = transform.translation.x.clamp(-120.0, 120.0);
        transform.translation.z = transform.translation.z.clamp(-120.0, 120.0);
        transform.translation.y = transform.translation.y.clamp(2.0, 50.0);
    }
}
