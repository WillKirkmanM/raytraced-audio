use glam::{vec2, Vec2};

// Represents a wall in our 2D scene (a line segment)
#[derive(Debug, Clone, Copy)]
struct Wall {
    start: Vec2,
    end: Vec2,
    absorption: f32, // How much energy is absorbed (0.0 to 1.0)
}

// Represents a sound ray
#[derive(Debug)]
struct Ray {
    origin: Vec2,
    direction: Vec2,
    energy: f32,
}

// Represents an intersection point between a ray and a wall
#[derive(Debug)]
struct Intersection {
    point: Vec2,
    distance: f32,
    wall_normal: Vec2,
    wall_absorption: f32,
}

// Function to find the closest intersection of a ray with any wall in the scene
fn find_closest_intersection(ray: &Ray, scene: &[Wall]) -> Option<Intersection> {
    let mut closest_intersection: Option<Intersection> = None;

    for wall in scene {
        // Using the line-segment intersection formula from Wikipedia
        // https://en.wikipedia.org/wiki/Line%E2%80%93line_intersection
        let p1 = wall.start;
        let p2 = wall.end;
        let p3 = ray.origin;
        let p4 = ray.origin + ray.direction;

        let den = (p1.x - p2.x) * (p3.y - p4.y) - (p1.y - p2.y) * (p3.x - p4.x);
        if den.abs() < 1e-6 {
            continue; // Lines are parallel
        }

        let t_num = (p1.x - p3.x) * (p3.y - p4.y) - (p1.y - p3.y) * (p3.x - p4.x);
        let u_num = -((p1.x - p2.x) * (p1.y - p3.y) - (p1.y - p2.y) * (p1.x - p3.x));
        
        let t = t_num / den;
        let u = u_num / den;

        if t > 0.0 && t < 1.0 && u > 0.0 {
            let point = p1 + t * (p2 - p1);
            let distance = (point - ray.origin).length();

            if closest_intersection.is_none() || distance < closest_intersection.as_ref().unwrap().distance {
                let wall_vec = wall.end - wall.start;
                // The normal is a perpendicular vector. For a 2D line (x, y), a perpendicular is (-y, x)
                let wall_normal = vec2(-wall_vec.y, wall_vec.x).normalize();

                closest_intersection = Some(Intersection {
                    point,
                    distance,
                    wall_normal,
                    wall_absorption: wall.absorption,
                });
            }
        }
    }
    closest_intersection
}

fn main() {
    // 1. Define the Scene (a simple box)
    let scene = vec![
        Wall { start: vec2(0.0, 0.0), end: vec2(800.0, 0.0), absorption: 0.1 },      // Bottom
        Wall { start: vec2(800.0, 0.0), end: vec2(800.0, 600.0), absorption: 0.1 },  // Right
        Wall { start: vec2(800.0, 600.0), end: vec2(0.0, 600.0), absorption: 0.1 },  // Top
        Wall { start: vec2(0.0, 600.0), end: vec2(0.0, 0.0), absorption: 0.1 },      // Left
        // An obstacle inside
        Wall { start: vec2(200.0, 200.0), end: vec2(400.0, 200.0), absorption: 0.3 },
    ];

    // 2. Create the initial Ray from a sound source
    let mut ray = Ray {
        origin: vec2(100.0, 300.0), // Sound source position
        direction: vec2(1.0, 0.2).normalize(), // Initial direction
        energy: 1.0,
    };
    
    let max_bounces = 10;
    let mut ray_path: Vec<Vec2> = vec![ray.origin]; // Store the path points for drawing

    println!("Tracing ray path...");
    println!("Start: ({:.1}, {:.1})", ray.origin.x, ray.origin.y);

    // 3. Trace the Ray's path for a number of bounces
    for i in 0..max_bounces {
        if let Some(intersection) = find_closest_intersection(&ray, &scene) {
            // Add intersection point to our path
            ray_path.push(intersection.point);
            println!(
                "Bounce {}: Hit at ({:.1}, {:.1}), Energy: {:.2}",
                i + 1,
                intersection.point.x,
                intersection.point.y,
                ray.energy
            );

            // Calculate the reflection vector: R = V - 2 * dot(V, N) * N
            // Where V is the incident vector (ray.direction) and N is the normal
            let v = ray.direction;
            let n = intersection.wall_normal;
            let reflected_direction = (v - 2.0 * v.dot(n) * n).normalize();

            // Update the ray for the next bounce
            ray.origin = intersection.point + reflected_direction * 1e-4; // Move slightly off the wall
            ray.direction = reflected_direction;
            ray.energy *= 1.0 - intersection.wall_absorption; // Reduce energy

            // Stop if energy is too low
            if ray.energy < 0.01 {
                println!("Ray energy depleted.");
                break;
            }
        } else {
            // Ray flies off into "infinity"
            ray_path.push(ray.origin + ray.direction * 1000.0);
            println!("Ray escaped the scene.");
            break;
        }
    }

    println!("\nFinal Ray Path for Visualization:");
    for (i, p) in ray_path.iter().enumerate() {
        println!("  Point {}: ({:.1}, {:.1})", i, p.x, p.y);
    }
}