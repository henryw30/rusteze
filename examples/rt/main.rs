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
use material::{Dielectric, Lambertian, Metal};
use sphere::Sphere;
use std::io;
use std::rc::Rc;
use vec3::Point3;

fn main() -> io::Result<()> {
    let r = (std::f64::consts::PI / 4.0).cos();
    let material_left = Rc::new(Lambertian::new(Color::new(0.0, 0.0, 1.0)));
    let material_right = Rc::new(Lambertian::new(Color::new(1.0, 0.0, 0.0)));

    // World
    let mut world = HittableList::default();
    world.add(Sphere::new(Point3::new(-r, 0.0, -1.0), r, material_left));
    world.add(Sphere::new(Point3::new(r, 0.0, -1.0), r, material_right));

    // Camera
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400;
    let mut cam = Camera::new(aspect_ratio, image_width);
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;
    cam.vfov = 90.0;
    cam.render(&world)
}
