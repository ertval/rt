# Ray Tracer

A lightweight ray tracer implemented in Rust. It supports rendering 3D scenes with Spheres, Planes, Cubes, and Cylinders, including diffuse lighting, shadows, and custom camera positioning.

## How to Run

By default, the renderer outputs PPM format image data to stdout. You can redirect this output to a file to view the rendered image.

### Run a Scene with Default Resolution (800x600)
```bash
cargo run <scene_number> > output.ppm
```

### Run a Scene with Custom Resolution
```bash
cargo run <scene_number> <width> <height> > output.ppm
```

For example, to render scene 3 at 1024x768:
```bash
cargo run -- 3 1024 768 > scene3.ppm
```

### Available Scenes
* **Scene 1**: A single red sphere.
* **Scene 2**: A gray plane with a blue cube.
* **Scene 3**: All 4 shapes (Sphere, Cube, Cylinder, Plane) from a front-facing camera view.
* **Scene 4**: All 4 shapes from an offset camera angle.

---

## Code Examples

### 1. Creating 3D Objects
You can create objects and add them to a `Scene` as follows:

```rust
// Create a red sphere
let sphere = Sphere::new(
    Vec3::new(0.0, 0.0, -5.0),
    1.0,
    Color::new(255, 0, 0),
);

// Create a gray plane
let plane = Plane::new(
    Vec3::new(0.0, -1.0, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
    Color::new(128, 128, 128),
);

// Create a blue cube
let cube = Cube::new(
    Vec3::new(0.0, 0.0, -5.0),
    0.8,
    Color::new(0, 100, 255),
);

// Create a green capped cylinder aligned with the Y-axis
let cylinder = Cylinder::new(
    Vec3::new(0.0, 0.0, -5.0),
    0.5,
    2.0,
    Color::new(0, 200, 0),
);
```

### 2. Changing Light Brightness and Position
Lights can be constructed and added to the scene using `Light::new`:

```rust
// A light source at position (-10, 10, 5) with a brightness of 0.6
let light = Light::new(
    Vec3::new(-10.0, 10.0, 5.0),
    0.6,
);
```

### 3. Configuring Camera Position and Angle
The camera's viewport is calculated based on its position, look direction, and FOV:

```rust
// Camera placed at (2, 1, 0) looking at (0, 0, -5) with 90 degrees FOV
let cam_pos = Vec3::new(2.0, 1.0, 0.0);
let cam_target = Vec3::new(0.0, 0.0, -5.0);
let cam_dir = (cam_target - cam_pos).normalize();

let camera = Camera::new(
    cam_pos,
    cam_dir,
    Vec3::new(0.0, 1.0, 0.0), // Up vector
    90.0,                     // Vertical FOV
    800.0 / 600.0,            // Aspect ratio
    800,                      // Image width
    600,                      // Image height
);
```
