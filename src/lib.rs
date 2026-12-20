use bevy::{
    input::mouse::MouseMotion,
    prelude::*,
    window::{CursorGrabMode, PrimaryWindow},
};
use rand::Rng;

#[derive(Resource)]
struct GameState {
    hp: f32,
    score: u32,
    first_person: bool,
    flashlight_on: bool,
    in_car: bool,
    day_time: f32,
    attack_cooldown: f32,
    spawn_timer: f32,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            hp: 100.0,
            score: 0,
            first_person: false,
            flashlight_on: true,
            in_car: false,
            day_time: 0.78,
            attack_cooldown: 0.0,
            spawn_timer: 1.5,
        }
    }
}

#[derive(Resource, Default)]
struct MobileInput {
    move_axis: Vec2,
    move_touch_id: Option<u64>,
    look_touch_id: Option<u64>,
    fire_held: bool,
    melee_pressed: bool,
    cam_pressed: bool,
    flash_pressed: bool,
    car_pressed: bool,
    restart_pressed: bool,
}

#[derive(Component)]
struct Player {
    yaw: f32,
    pitch: f32,
}

#[derive(Component)]
struct PlayerCamera;

#[derive(Component)]
struct Flashlight;

#[derive(Component)]
struct SunLight;

#[derive(Component)]
struct Car {
    speed: f32,
}

#[derive(Component)]
struct Zombie {
    hp: f32,
    speed: f32,
}

#[derive(Component)]
struct Bullet {
    velocity: Vec3,
    lifetime: f32,
}

#[derive(Component)]
struct HudText;

#[derive(Component)]
struct JoystickKnob;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum TouchAction {
    Fire,
    Melee,
    ToggleCam,
    ToggleFlash,
    ToggleCar,
    Restart,
}

#[bevy_main]
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Пепельный квартал 3D".into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<GameState>()
        .init_resource::<MobileInput>()
        .insert_resource(ClearColor(Color::srgb(0.05, 0.06, 0.08)))
        .add_systems(Startup, (setup_world, setup_mobile_ui))
        .add_systems(
            Update,
            (
                cursor_grab_system,
                mobile_ui_buttons_system,
                touch_joystick_and_look_system,
                camera_look_system,
                player_and_car_movement,
                combat_system,
                bullet_and_zombie_system,
                day_night_and_flashlight,
                restart_system,
                hud_update_system,
            ),
        )
        .run();
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = rand::thread_rng();

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(180.0, 180.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.13, 0.14, 0.16),
            perceptual_roughness: 0.9,
            ..default()
        })),
    ));

    let building_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.24, 0.28),
        ..default()
    });

    for gx in -3..=3 {
        for gz in -3..=3 {
            if gx == 0 && gz == 0 {
                continue;
            }
            let h = rng.gen_range(8.0..24.0);
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(10.5, h, 10.5))),
                MeshMaterial3d(building_mat.clone()),
                Transform::from_xyz(gx as f32 * 21.0, h / 2.0, gz as f32 * 21.0),
            ));
        }
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 4000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(30.0, 50.0, 30.0).looking_at(Vec3::ZERO, Vec3::Y),
        SunLight,
    ));

    commands
        .spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.4, 1.0))),
            MeshMaterial3d(materials.add(Color::srgb(0.2, 0.55, 0.85))),
            Transform::from_xyz(0.0, 0.9, 0.0),
            Player {
                yaw: 0.0,
                pitch: -0.15,
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                SpotLight {
                    intensity: 1_800_000.0,
                    range: 48.0,
                    outer_angle: 0.65,
                    inner_angle: 0.35,
                    shadows_enabled: true,
                    color: Color::srgb(1.0, 0.95, 0.82),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.5, -0.3),
                Flashlight,
            ));
        });

    commands.spawn((
        Camera3d::default(),
        DistanceFog {
            color: Color::srgba(0.08, 0.09, 0.11, 1.0),
            falloff: FogFalloff::Linear {
                start: 16.0,
                end: 78.0,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 4.0, 8.0),
        PlayerCamera,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.2, 1.1, 4.2))),
        MeshMaterial3d(materials.add(Color::srgb(0.85, 0.22, 0.22))),
        Transform::from_xyz(6.0, 0.55, 4.0),
        Car { speed: 0.0 },
    ));
}

fn setup_mobile_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("HP: 100 | Зомби: 0"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(14.0),
            left: Val::Px(14.0),
            ..default()
        },
        HudText,
    ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(36.0),
                bottom: Val::Px(36.0),
                width: Val::Px(120.0),
                height: Val::Px(120.0),
                border: UiRect::all(Val::Px(2.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.35)),
            BorderRadius::MAX,
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.25)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    width: Val::Px(46.0),
                    height: Val::Px(46.0),
                    ..default()
                },
                BorderRadius::MAX,
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.55)),
                JoystickKnob,
            ));
        });

    let mut spawn_btn =
        |label: &str, action: TouchAction, right: f32, bottom: f32, size: f32, bg: Color| {
            commands
                .spawn((
                    Button,
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(right),
                        bottom: Val::Px(bottom),
                        width: Val::Px(size),
                        height: Val::Px(size),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.45)),
                    BorderRadius::MAX,
                    BackgroundColor(bg),
                    action,
                ))
                .with_children(|p| {
                    p.spawn((
                        Text::new(label),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        };

    spawn_btn("ОГОНЬ", TouchAction::Fire, 28.0, 36.0, 78.0, Color::srgba(0.85, 0.2, 0.2, 0.65));
    spawn_btn("УДАР", TouchAction::Melee, 120.0, 36.0, 64.0, Color::srgba(0.85, 0.5, 0.15, 0.65));
    spawn_btn("АВТО", TouchAction::ToggleCar, 110.0, 115.0, 58.0, Color::srgba(0.2, 0.65, 0.35, 0.65));

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(14.0),
            right: Val::Px(14.0),
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            let top_buttons = [
                ("ВИД 1/3", TouchAction::ToggleCam),
                ("СВЕТ", TouchAction::ToggleFlash),
                ("ЗАНОВО", TouchAction::Restart),
            ];
            for (title, act) in top_buttons {
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.4)),
                    BorderRadius::all(Val::Px(8.0)),
                    BackgroundColor(Color::srgba(0.1, 0.12, 0.16, 0.75)),
                    act,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(title),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            }
        });
}

fn mobile_ui_buttons_system(
    mut mob: ResMut<MobileInput>,
    mut q_btns: Query<(&Interaction, &TouchAction, &mut BackgroundColor), Changed<Interaction>>,
) {
    mob.melee_pressed = false;
    mob.cam_pressed = false;
    mob.flash_pressed = false;
    mob.car_pressed = false;
    mob.restart_pressed = false;

    for (interaction, action, mut bg) in &mut q_btns {
        match *interaction {
            Interaction::Pressed => {
                bg.0.set_alpha(0.95);
                match action {
                    TouchAction::Fire => mob.fire_held = true,
                    TouchAction::Melee => mob.melee_pressed = true,
                    TouchAction::ToggleCam => mob.cam_pressed = true,
                    TouchAction::ToggleFlash => mob.flash_pressed = true,
                    TouchAction::ToggleCar => mob.car_pressed = true,
                    TouchAction::Restart => mob.restart_pressed = true,
                }
            }
            Interaction::Hovered | Interaction::None => {
                bg.0.set_alpha(0.65);
                if *action == TouchAction::Fire {
                    mob.fire_held = false;
                }
            }
        }
    }
}

fn touch_joystick_and_look_system(
    touches: Res<Touches>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    mut mob: ResMut<MobileInput>,
    mut q_player: Query<&mut Player>,
    mut q_knob: Query<&mut Node, With<JoystickKnob>>,
) {
    let Ok(window) = q_windows.get_single() else {
        return;
    };
    let half_w = window.width() * 0.5;
    let mut player = q_player.single_mut();

    if let Some(id) = mob.move_touch_id {
        if touches.get_pressed(id).is_none() {
            mob.move_touch_id = None;
            mob.move_axis = Vec2::ZERO;
        }
    }
    if let Some(id) = mob.look_touch_id {
        if touches.get_pressed(id).is_none() {
            mob.look_touch_id = None;
        }
    }

    for touch in touches.iter_just_pressed() {
        let pos = touch.position();
        if pos.y < 65.0 {
            continue;
        }
        if pos.x < half_w && mob.move_touch_id.is_none() {
            mob.move_touch_id = Some(touch.id());
        } else if pos.x >= half_w && mob.look_touch_id.is_none() {
            if !(pos.x > window.width() - 200.0 && pos.y > window.height() - 190.0) {
                mob.look_touch_id = Some(touch.id());
            }
        }
    }

    if let Some(id) = mob.move_touch_id {
        if let Some(touch) = touches.get_pressed(id) {
            let delta = touch.position() - touch.start_position();
            let max_r = 45.0;
            let clamped = delta.clamp_length_max(max_r);
            mob.move_axis = Vec2::new(clamped.x / max_r, -clamped.y / max_r);

            if let Ok(mut knob) = q_knob.get_single_mut() {
                knob.left = Val::Px(clamped.x);
                knob.top = Val::Px(clamped.y);
            }
        }
    } else if let Ok(mut knob) = q_knob.get_single_mut() {
        knob.left = Val::Px(0.0);
        knob.top = Val::Px(0.0);
    }

    if let Some(id) = mob.look_touch_id {
        if let Some(touch) = touches.get_pressed(id) {
            let delta = touch.delta();
            player.yaw -= delta.x * 0.006;
            player.pitch = (player.pitch - delta.y * 0.006).clamp(-1.15, 1.15);
        }
    }
}

fn cursor_grab_system(
    mut q_windows: Query<&mut Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let mut window = q_windows.single_mut();
    if mouse.just_pressed(MouseButton::Right) {
        window.cursor_options.grab_mode = CursorGrabMode::Locked;
        window.cursor_options.visible = false;
    }
    if keys.just_pressed(KeyCode::Escape) {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
    }
}

fn camera_look_system(
    mut state: ResMut<GameState>,
    mob: Res<MobileInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motion_evr: EventReader<MouseMotion>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    mut q_player: Query<(&mut Player, &mut Transform, &mut Visibility), Without<PlayerCamera>>,
    q_car: Query<&Transform, (With<Car>, Without<Player>, Without<PlayerCamera>)>,
    mut q_cam: Query<&mut Transform, (With<PlayerCamera>, Without<Player>, Without<Car>)>,
) {
    if keys.just_pressed(KeyCode::KeyV) || mob.cam_pressed {
        state.first_person = !state.first_person;
    }

    let (mut player, mut p_tf, mut p_vis) = q_player.single_mut();
    let mut cam_tf = q_cam.single_mut();

    if let Ok(win) = q_windows.get_single() {
        if win.cursor_options.grab_mode == CursorGrabMode::Locked {
            for ev in motion_evr.read() {
                player.yaw -= ev.delta.x * 0.003;
                player.pitch = (player.pitch - ev.delta.y * 0.003).clamp(-1.15, 1.15);
            }
        }
    }

    p_tf.rotation = Quat::from_rotation_y(player.yaw);

    if state.in_car {
        if let Ok(car_tf) = q_car.get_single() {
            p_tf.translation = car_tf.translation + Vec3::Y * 0.5;
        }
        *p_vis = Visibility::Hidden;
    } else {
        *p_vis = if state.first_person {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    let look_rot = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);

    if state.first_person && !state.in_car {
        cam_tf.translation = p_tf.translation + Vec3::Y * 0.65;
        cam_tf.rotation = look_rot;
    } else {
        let dist = if state.in_car { 9.5 } else { 6.2 };
        let offset = look_rot * Vec3::new(0.0, 2.2, dist);
        cam_tf.translation = p_tf.translation + offset;
        cam_tf.look_at(p_tf.translation + Vec3::Y * 1.0, Vec3::Y);
    }
}

fn player_and_car_movement(
    time: Res<Time>,
    mut state: ResMut<GameState>,
    mob: Res<MobileInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut q_player: Query<(&Player, &mut Transform), Without<Car>>,
    mut q_car: Query<(&mut Car, &mut Transform), Without<Player>>,
) {
    if state.hp <= 0.0 {
        return;
    }

    let dt = time.delta_secs();
    let (player, mut p_tf) = q_player.single_mut();
    let (mut car, mut c_tf) = q_car.single_mut();

    if keys.just_pressed(KeyCode::KeyG) || mob.car_pressed {
        if state.in_car {
            state.in_car = false;
            p_tf.translation = c_tf.translation + c_tf.left() * 2.5;
            p_tf.translation.y = 0.9;
        } else if p_tf.translation.distance(c_tf.translation) < 5.0 {
            state.in_car = true;
        }
    }

    let mut forward_input = mob.move_axis.y;
    let mut strafe_input = mob.move_axis.x;

    if keys.pressed(KeyCode::KeyW) {
        forward_input += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        forward_input -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        strafe_input -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        strafe_input += 1.0;
    }

    forward_input = forward_input.clamp(-1.0, 1.0);
    strafe_input = strafe_input.clamp(-1.0, 1.0);

    if state.in_car {
        car.speed += forward_input * 24.0 * dt;
        car.speed *= 0.96;
        car.speed = car.speed.clamp(-14.0, 30.0);

        if car.speed.abs() > 0.4 {
            let turn = -strafe_input * 2.3 * dt * car.speed.signum();
            c_tf.rotate_y(turn);
        }
        let forward = c_tf.forward();
        c_tf.translation += forward * car.speed * dt;
    } else {
        let sprint = if keys.pressed(KeyCode::ShiftLeft) || mob.move_axis.length() > 0.85 {
            1.45
        } else {
            1.0
        };
        let rot = Quat::from_rotation_y(player.yaw);
        let forward = rot * -Vec3::Z;
        let right = rot * Vec3::X;
        let move_dir = (forward * forward_input + right * strafe_input).clamp_length_max(1.0);
        p_tf.translation += move_dir * 7.5 * sprint * dt;
    }
}

fn combat_system(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<GameState>,
    mob: Res<MobileInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    q_player: Query<(&Player, &Transform)>,
    mut q_zombies: Query<(&mut Zombie, &mut Transform), Without<Player>>,
) {
    state.attack_cooldown = (state.attack_cooldown - time.delta_secs()).max(0.0);
    if state.hp <= 0.0 || state.in_car || state.attack_cooldown > 0.0 {
        return;
    }

    let (player, p_tf) = q_player.single();
    let look_rot = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
    let shoot_dir = look_rot * -Vec3::Z;

    if mouse.pressed(MouseButton::Left) || mob.fire_held {
        state.attack_cooldown = 0.22;
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.13))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.85, 0.2),
                emissive: LinearRgba::rgb(4.5, 3.2, 0.5),
                ..default()
            })),
            Transform::from_translation(p_tf.translation + Vec3::Y * 0.4 + shoot_dir * 0.8),
            Bullet {
                velocity: shoot_dir * 58.0,
                lifetime: 1.5,
            },
        ));
    }

    if keys.just_pressed(KeyCode::KeyE) || mob.melee_pressed {
        state.attack_cooldown = 0.45;
        let forward = p_tf.forward().as_vec3();
        for (mut z, mut z_tf) in &mut q_zombies {
            let to_z = z_tf.translation - p_tf.translation;
            if to_z.length() < 3.4 && forward.dot(to_z.normalize_or_zero()) > 0.15 {
                z.hp -= 65.0;
                z_tf.translation += forward * 2.8;
            }
        }
    }
}

fn bullet_and_zombie_system(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<GameState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    q_player: Query<&Transform, (With<Player>, Without<Zombie>, Without<Bullet>)>,
    q_car: Query<(&Car, &Transform), (Without<Player>, Without<Zombie>, Without<Bullet>)>,
    mut q_bullets: Query<(Entity, &mut Bullet, &mut Transform), Without<Zombie>>,
    mut q_zombies: Query<(Entity, &mut Zombie, &mut Transform), Without<Bullet>>,
) {
    if state.hp <= 0.0 {
        return;
    }

    let dt = time.delta_secs();
    let p_tf = q_player.single();

    state.spawn_timer -= dt;
    if state.spawn_timer <= 0.0 && q_zombies.iter().count() < 30 {
        state.spawn_timer = 2.0;
        let mut rng = rand::thread_rng();
        let angle = rng.gen_range(0.0..std::f32::consts::TAU);
        let pos = p_tf.translation + Vec3::new(angle.cos() * 32.0, 0.85, angle.sin() * 32.0);
        commands.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.38, 0.95))),
            MeshMaterial3d(materials.add(Color::srgb(0.25, 0.55, 0.28))),
            Transform::from_translation(pos),
            Zombie {
                hp: 100.0,
                speed: rng.gen_range(2.6..4.2),
            },
        ));
    }

    for (b_ent, mut bullet, mut b_tf) in &mut q_bullets {
        bullet.lifetime -= dt;
        b_tf.translation += bullet.velocity * dt;
        if bullet.lifetime <= 0.0 {
            commands.entity(b_ent).despawn();
            continue;
        }
        for (_, mut zombie, z_tf) in &mut q_zombies {
            if b_tf.translation.distance(z_tf.translation) < 1.15 {
                zombie.hp -= 50.0;
                commands.entity(b_ent).despawn();
                break;
            }
        }
    }

    let (car, car_tf) = q_car.single();
    for (z_ent, mut zombie, mut z_tf) in &mut q_zombies {
        let to_player = p_tf.translation - z_tf.translation;
        let dist = to_player.length();

        if dist > 0.95 {
            let dir = Vec3::new(to_player.x, 0.0, to_player.z).normalize_or_zero();
            z_tf.translation += dir * zombie.speed * dt;
            z_tf.look_at(
                Vec3::new(p_tf.translation.x, z_tf.translation.y, p_tf.translation.z),
                Vec3::Y,
            );
        } else if !state.in_car {
            state.hp = (state.hp - 18.0 * dt).max(0.0);
        }

        if state.in_car && car.speed.abs() > 4.0 && z_tf.translation.distance(car_tf.translation) < 2.6 {
            zombie.hp -= 150.0;
        }

        if zombie.hp <= 0.0 {
            state.score += 1;
            commands.entity(z_ent).despawn();
        }
    }
}

fn day_night_and_flashlight(
    time: Res<Time>,
    mut state: ResMut<GameState>,
    mob: Res<MobileInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut clear_color: ResMut<ClearColor>,
    mut q_sun: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut q_flash: Query<&mut Visibility, With<Flashlight>>,
) {
    if keys.just_pressed(KeyCode::KeyF) || mob.flash_pressed {
        state.flashlight_on = !state.flashlight_on;
    }

    let mut flash_vis = q_flash.single_mut();
    *flash_vis = if state.flashlight_on {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    state.day_time = (state.day_time + time.delta_secs() / 90.0) % 1.0;
    let angle = state.day_time * std::f32::consts::TAU;
    let sun_height = angle.sin();

    let (mut sun, mut sun_tf) = q_sun.single_mut();
    sun_tf.translation = Vec3::new(angle.cos() * 40.0, sun_height * 40.0, 20.0);
    sun_tf.look_at(Vec3::ZERO, Vec3::Y);

    let day_factor = ((sun_height + 0.2) / 1.2).clamp(0.02, 1.0);
    sun.illuminance = 100.0 + day_factor * 12000.0;
    clear_color.0 = Color::srgb(
        0.03 + day_factor * 0.28,
        0.04 + day_factor * 0.35,
        0.06 + day_factor * 0.45,
    );
}

fn restart_system(
    mut commands: Commands,
    mut state: ResMut<GameState>,
    mob: Res<MobileInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut q_player: Query<(&mut Player, &mut Transform), Without<Car>>,
    mut q_car: Query<(&mut Car, &mut Transform), Without<Player>>,
    q_zombies: Query<Entity, With<Zombie>>,
) {
    if keys.just_pressed(KeyCode::KeyR) || mob.restart_pressed {
        *state = GameState::default();
        let (mut p, mut p_tf) = q_player.single_mut();
        p.yaw = 0.0;
        p.pitch = -0.15;
        p_tf.translation = Vec3::new(0.0, 0.9, 0.0);

        let (mut c, mut c_tf) = q_car.single_mut();
        c.speed = 0.0;
        c_tf.translation = Vec3::new(6.0, 0.55, 4.0);
        c_tf.rotation = Quat::IDENTITY;

        for z_ent in &q_zombies {
            commands.entity(z_ent).despawn();
        }
    }
}

fn hud_update_system(state: Res<GameState>, mut q_text: Query<&mut Text, With<HudText>>) {
    let mut text = q_text.single_mut();
    let cam = if state.first_person { "1-е лицо" } else { "3-е лицо" };
    let mode = if state.hp <= 0.0 {
        "ВЫ ПОГИБЛИ (нажмите ЗАНОВО)"
    } else if state.in_car {
        "В МАШИНЕ"
    } else {
        "ПЕШКОМ"
    };

    text.0 = format!(
        "HP: {:.0} | Убито: {} | {} | Вид: {}",
        state.hp, state.score, mode, cam
    );
}
