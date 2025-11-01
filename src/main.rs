use std::f32::consts::PI;

use bevy::{app::{App, Startup, Update}, asset::{ AssetServer, Assets}, camera::Camera3d, ecs::{component::Component, query::With, system::{Commands, Query, Res, ResMut}}, math::{primitives::Sphere, Quat, Vec3}, mesh::{Mesh, Mesh3d, Meshable}, pbr::{MeshMaterial3d, StandardMaterial}, transform::components::Transform, DefaultPlugins};
use rand::Rng;
#[derive(Component)]
struct Particle {
    mass:f32,
    velocity:Vec3
}
impl Particle {
    fn new<T>(mass:T)-> Self
    where
        T:Into<f32>
    {
        let velocity_vec3=Vec3::new(0f32, 0f32, 0f32);
        Self { mass: mass.into(),velocity:velocity_vec3}
    }
}
fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_systems(Startup, setup)
    .add_systems(Update, update_physik)
    .run();

}
fn setup(mut commands:Commands,mut meshes: ResMut<Assets<Mesh>>,mut materials: ResMut<Assets<StandardMaterial>>,asset_server: Res<AssetServer>) {
    let mut rng=rand::rng();
    let texture_noise=asset_server.load("images/noise.png");
    let material_noise=materials.add(
        StandardMaterial{
            base_color_texture:Some(texture_noise),
            
            ..Default::default()
        }
    );
    let sphere_mesh=meshes.add(
        Sphere::default().mesh().ico(5).unwrap()
    );
    let spawn_range_limiter=7.0;
    for _ in 0..1000 {
        let size =rng.random_range(0.001..0.5);
        commands.spawn((
        Mesh3d(sphere_mesh.clone()),
        MeshMaterial3d(material_noise.clone()),
        Transform::from_xyz(rng.random_range(-spawn_range_limiter..spawn_range_limiter), rng.random_range(-spawn_range_limiter..spawn_range_limiter), rng.random_range(-spawn_range_limiter..spawn_range_limiter)).with_rotation(Quat::from_rotation_x(-PI/4.)).with_scale(Vec3::new(size,size,size)),
        Particle::new(size/1000.0)
        ));
    }

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 7., 14.0).looking_at(Vec3::new(0f32, 1f32, 0f32), Vec3::Y),
    ));

}

fn update_physik(mut query: Query<(&mut Particle, &mut Transform), With<Particle>>) {
    let mut entities: Vec<_> = query.iter_mut().collect();
    let len = entities.len();

    for i in 0..len {
        let (left, right) = entities.split_at_mut(i + 1);
        let (particle_a, transform_a) = &mut left[i];
        let particle_a_mass=particle_a.mass.clone();
        for j in i + 1..len {
            let (particle_b, transform_b) = &mut right[j - (i + 1)];
            let particle_b_mass=particle_b.mass.clone();
            let dist = transform_a.translation - transform_b.translation;
            let square_dist = dist.length_squared().max(0.5);
            let distance=dist.abs().length();
            let force_dir = dist.normalize();
            let scaling_value=0.1;
            let force = ((particle_a_mass * particle_b_mass) / square_dist)*scaling_value;
            particle_a.velocity += -force_dir * (force / particle_a_mass) ;
            particle_b.velocity -= -force_dir * (force / particle_b_mass) ;
            let radius_a = transform_a.scale.x * 0.5;
            let radius_b = transform_b.scale.x * 0.5;
            let collision_dist = radius_a + radius_b;
            let tolerence_layer_size=0.01;
            //println!("distance:{}, collision_distance:{}, dist:{}",distance,collision_dist,dist);
            if distance <= collision_dist+tolerence_layer_size {
                let relative_velocity = particle_a.velocity - particle_b.velocity;
                let vel_along_normal = relative_velocity.dot(force_dir);

                if vel_along_normal < 0.0 {
                    let friction=0.025;
                    particle_a.velocity=-particle_a.velocity * (1.0-friction);
                    particle_b.velocity=-particle_b.velocity * (1.0-friction);

                }
            }
        }
    }
    for i in 0..entities.len() {
        let entity=&mut entities[i];
        entity.1.translation+=entity.0.velocity;
        //print!("{},{}\n",entity.1.translation,entity.0.velocity);
    }
    //println!();
}
