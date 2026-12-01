mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod ray;
mod sphere;
mod vec3;

use camera::Camera;
use hittable_list::HittableList;
use sphere::Sphere;
use std::io;
use vec3::Point3;

fn main() -> io::Result<()> {
    // World
    let mut world = HittableList::default();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    // Camera
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400;
    let mut cam = Camera::new(aspect_ratio, image_width);
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;
    cam.render(&world)
}
