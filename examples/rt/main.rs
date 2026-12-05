mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod ray;
mod sphere;
mod vec3;

use camera::Camera;
use color::Color;
use hittable_list::HittableList;
use material::{Dielectric, Lambertian, Material, Metal};
use sphere::Sphere;
use std::io;
use std::rc::Rc;
use vec3::{Point3, Vec3};

fn main() -> io::Result<()> {
    let mut world = HittableList::default();
    let material_ground = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Sphere::new(
        Point3::new(0.0, -1000.0, -1.0),
        1000.0,
        material_ground,
    ));

    // Many small random spheres on a grid.
    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = rand::random::<f64>();
            let center = Point3::new(
                f64::from(a) + 0.9 * rand::random::<f64>(),
                0.2,
                f64::from(b) + 0.9 * rand::random::<f64>(),
            );

            // Skip spheres that would overlap the big metal one.
            if (center - Point3::new(4.0, 0.2, 0.0)).length() <= 0.9 {
                continue;
            }

            // The annotation lets each branch coerce to `Rc<dyn Material>`.
            let sphere_material: Rc<dyn Material> = if choose_mat < 0.8 {
                // Diffuse
                let albedo = Color::random() * Color::random();
                Rc::new(Lambertian::new(albedo))
            } else if choose_mat < 0.95 {
                // Metal
                let albedo = Color::random_range(0.5, 1.0);
                let fuzz = rand::random_range(0.0..0.5);
                Rc::new(Metal::new(albedo, fuzz))
            } else {
                // Glass
                Rc::new(Dielectric::new(1.5))
            };

            world.add(Sphere::new(center, 0.2, sphere_material));
        }
    }

    // Three large spheres.
    let material1 = Rc::new(Dielectric::new(1.5));
    world.add(Sphere::new(Point3::new(0.0, 1.0, 0.0), 1.0, material1));

    let material2 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Sphere::new(Point3::new(-4.0, 1.0, 0.0), 1.0, material2));

    let material3 = Rc::new(Metal::new(Color::new(0.7, 0.6, 0.5), 0.0));
    world.add(Sphere::new(Point3::new(4.0, 1.0, 0.0), 1.0, material3));

    // Camera
    let mut cam = Camera::new(16.0 / 9.0, 400);
    cam.samples_per_pixel = 50;
    cam.max_depth = 50;
    cam.vfov = 20.0;
    cam.lookfrom = Point3::new(13.0, 2.0, 3.0);
    cam.lookat = Point3::new(0.0, 0.0, 0.0);
    cam.vup = Vec3::new(0.0, 1.0, 0.0);
    cam.defocus_angle = 0.6;
    cam.focus_dist = 10.0;
    cam.render(&world)
}
