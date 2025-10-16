use core::num;
use std::f32::consts::PI;

use bevy::{app::{App, Startup, Update}, asset::{ AssetServer, Assets, RenderAssetUsages}, camera::Camera3d, color::palettes::css::BLACK, ecs::{component::Component, query::With, system::{Commands, Query, Res, ResMut}}, image::Image, math::{primitives::Sphere, Quat, Vec3}, mesh::{self, Mesh, Mesh3d, Meshable}, pbr::{wireframe::{Wireframe, WireframePlugin}, MeshMaterial3d, StandardMaterial}, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, time::Time, transform::components::Transform, DefaultPlugins};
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
    for _ in 0..1000 {
        let size =rng.random_range(0.01..1.0);
        commands.spawn((
        Mesh3d(sphere_mesh.clone()),
        MeshMaterial3d(material_noise.clone()),
        Transform::from_xyz(rng.random_range(-5.0..5.0), rng.random_range(-5.0..5.0), rng.random_range(-5.0..5.0)).with_rotation(Quat::from_rotation_x(-PI/4.)).with_scale(Vec3::new(size,size,size)),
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
            let dir = transform_a.translation - transform_b.translation;
            let square_dist = dir.length_squared().max(0.5);
            let force_dir = dir.normalize();
            let force = particle_a_mass * particle_b_mass / square_dist;
            particle_a.velocity += -force_dir * (force / particle_a_mass) ;
            particle_b.velocity -= -force_dir * (force / particle_b_mass) ;
        }
    }
    for i in 0..entities.len() {
        let entity=&mut entities[i];
        entity.1.translation+=entity.0.velocity;
        println!("{},{}",entity.1.translation,entity.0.velocity);
    }
}
