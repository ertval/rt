# ✨ Ray Tracer — A Rust CGI Renderer

> *Where math meets light, one pixel at a time.*

A minimalist **CPU ray tracer** written in pure Rust (edition 2024) with **zero external dependencies**. It renders 3D scenes composed of spheres, cubes, planes, and cylinders — complete with diffuse lighting, hard shadows, and a freely positionable camera.

The output is a [PPM (P3)](https://en.wikipedia.org/wiki/Netpbm) image written to stdout, which can be redirected to a file for viewing.

> [!NOTE]
> Ray tracing works by shooting rays from a virtual camera through each pixel of the image plane. These rays bounce off objects in the scene, and the renderer calculates how much light reaches each surface point. Unlike rasterization, which projects 3D geometry onto a 2D plane, ray tracing simulates the physical behavior of light to create more realistic images.

---

## 📦 Features

| Feature | Status |
|---|---|
| 🟠 **Sphere** intersection (quadratic solve) | ✅ |
| 🟦 **Cube** (axis-aligned, slab method) | ✅ |
| 🟩 **Capped Cylinder** (body + top/bottom caps) | ✅ |
| 🟫 **Infinite Plane** | ✅ |
| 💡 **Point light** with configurable brightness | ✅ |
| 🔆 **Lambertian diffuse** shading | ✅ |
| 🌑 **Hard shadows** via shadow rays | ✅ |
| 📷 **Camera** — position, look-at target, FOV, resolution | ✅ |
| 🖼️ **PPM output** (P3 ASCII format) | ✅ |
| 🧩 **4 pre-built scenes** for demos & audit | ✅ |

### 🚧 Not Yet Implemented

- Textures on object surfaces
- Reflection & refraction (glass-like materials)
- Particles & fluids

---

## 🚀 Quick Start

```bash
# Render scene 3 (all objects) at 800×600
cargo run -- 3 > scene3.ppm

# Render scene 1 at a smaller resolution for faster testing
cargo run -- 1 400 300 > scene1.ppm

# Render scene 4 at 1024×768
cargo run -- 4 1024 768 > scene4.ppm
```

> [!TIP]
> Use a small resolution (e.g., `400 300`) during development. CPU ray tracing is **slow** — 1200×1000 can take 40+ minutes!

---

### 🎬 Pre-built Scenes

| Scene | Objects | Light | Camera |
|---|---|---|---|
| **1** — Sphere | 🔴 Red sphere at `(0,0,-5)` | Brightness `1.0` | Origin, looking −Z |
| **2** — Cube & Plane | 🟦 Blue cube + 🟫 Gray plane | Brightness `0.6` | Origin, looking −Z |
| **3** — All Objects | 🔴 Sphere + 🟦 Cube + 🟩 Cylinder + 🟫 Plane | Brightness `0.8` | Origin, looking −Z |
| **4** — All Objects + Moved Camera | Same as scene 3 | Brightness `0.8` | `(2,1,0)` looking at `(0,0,-5)` |

---

### 📟 CLI Usage

```
cargo run <scene_number> [width] [height]
```

| Argument | Type | Default | Description |
|---|---|---|---|
| `scene_number` | `u32` | **required** | Scene to render: `1`, `2`, `3`, or `4` |
| `width` | `u32` | `800` | Output image width in pixels |
| `height` | `u32` | `600` | Output image height in pixels |

---

## 🛠️ Building Your Own Scene

You can define custom scenes directly in Rust code by instantiating objects, adding them to a `Scene`, positioning a `Camera`, and rendering.

### 🟠 Creating a Sphere

```rust
let sphere = Sphere::new(
    Vec3::new(0.0, 0.0, -5.0),   // center
    1.0,                          // radius
    Color::new(255, 0, 0),        // red
);
```

### 🟦 Creating a Cube

```rust
let cube = Cube::new(
    Vec3::new(2.0, 0.0, -5.0),   // center
    0.8,                          // half-size (edge length = 1.6)
    Color::new(50, 100, 255),     // blue
);
```

### 🟩 Creating a Capped Cylinder

```rust
let cylinder = Cylinder::new(
    Vec3::new(0.0, -0.5, -7.0),  // center
    0.5,                          // radius
    2.0,                          // height (along Y axis)
    Color::new(0, 200, 0),        // green
);
```

### 🟫 Creating a Plane

```rust
let plane = Plane::new(
    Vec3::new(0.0, -1.5, 0.0),   // point on the plane
    Vec3::new(0.0, 1.0, 0.0),    // upward normal
    Color::new(128, 128, 128),    // gray
);
```

---

## 💡 Configuring Light & Brightness

Each scene has a single point light source. You control its position and brightness:

```rust
// Bright sunlight
let light = Light::new(
    Vec3::new(-10.0, 10.0, 5.0),  // position in 3D space
    1.0,                           // brightness factor (0.0 – 1.0)
);

// Dim mood lighting
let light = Light::new(
    Vec3::new(0.0, 2.0, -3.0),
    0.3,
);
```

Brightness is a multiplier applied to the diffuse Lambertian term. The final shading formula is:

```rust
ambient = 0.1  // 10% ambient light
diffuse = dot(surface_normal, light_direction) × light.brightness
final_brightness = clamp(ambient + diffuse, 0.0, 1.0)
```

If a shadow ray is occluded between the hit point and the light, only `ambient` contributes.

---

## 📷 Positioning the Camera

The `Camera` constructor accepts a position, look direction, up vector, and FOV:

```rust
// Camera at (2, 1, 0) looking toward (0, 0, -5)
let cam_pos = Vec3::new(2.0, 1.0, 0.0);
let cam_target = Vec3::new(0.0, 0.0, -5.0);
let cam_dir = (cam_target - cam_pos).normalize();

let camera = Camera::new(
    cam_pos,                          // camera position in world space
    cam_dir,                          // look direction (will be normalized)
    Vec3::new(0.0, 1.0, 0.0),         // world up vector
    90.0,                             // vertical field of view (degrees)
    800.0 / 600.0,                    // aspect ratio
    800,                              // image width (pixels)
    600,                              // image height (pixels)
);
```

> **Pro tip:** To change the camera angle, compute `direction = (target - position).normalize()`. Scene 4 demonstrates exactly this pattern.

---

## 🧪 Running Tests

```bash
cargo test
```

The project includes ~40 unit tests covering:

- **Vector math** — addition, subtraction, length, normalization, dot/cross products
- **Ray operations** — construction, point-at-t
- **Camera** — viewport calculation, ray generation, center & corner rays
- **Color** — construction, brightness scaling
- **All 4 objects** — intersection, miss, inside, edge cases
- **Scene** — object/light management, closest-hit queries
- **Renderer** — trace ray, PPM output, shadow occlusion

---

## 🏗️ Architecture

```
src/
├── main.rs        ← CLI entry point & pre-built scenes
├── models.rs      ← Core type definitions & Object trait
├── vec3.rs        ← 3D vector math & operators
├── ray.rs         ← Ray type (origin + direction)
├── camera.rs      ← Camera: viewport, basis, ray generation
├── color.rs       ← Color type & brightness modulation
├── light.rs       ← Point light source
├── scene.rs       ← Scene: object/light collection & closest-hit
├── renderer.rs    ← Rendering engine: trace, shade, PPM output
└── objects/
    ├── mod.rs
    ├── sphere.rs   ← Sphere intersection (quadratic)
    ├── plane.rs    ← Plane intersection (ray-plane)
    ├── cube.rs     ← AABB intersection (slab method)
    └── cylinder.rs ← Capped cylinder (body + caps)
```

The rendering pipeline:

```
Pixel (x,y)  →  Camera.get_ray()  →  Scene.closest_hit()  →  Shading (diffuse + shadow)  →  PPM output
```

---

## 📄 Output Format

The renderer outputs **PPM P3** (Portable PixMap, ASCII) to stdout:

```
P3
800 600
255
0 0 0
255 0 255
...
```

| Line | Content |
|---|---|
| 1 | Magic number `P3` |
| 2 | `width height` |
| 3 | Max color value (`255`) |
| 4+ | `R G B` per pixel, row-major, top-left origin |

To convert PPM to PNG or JPEG, use ImageMagick:

```bash
convert output.ppm output.png
```

---

## 🔧 Requirements

- **Rust toolchain** — edition 2024, no external crates needed
- **A PPM viewer** — or ImageMagick to convert to PNG/JPEG

```bash
rustc --version  # should be 1.85+
```

---

## 📚 Learn More

- [Ray Tracing (Wikipedia)](https://en.wikipedia.org/wiki/Ray_tracing_(graphics))
- [PPM Image Format](https://www.cs.swarthmore.edu/~soni/cs35/f13/Labs/extras/01/ppm_info.html)
- [Scratchapixel — Ray Tracing Basics](https://www.scratchapixel.com/lessons/3d-basic-rendering/introduction-to-ray-tracing)
- [Markdown Guide](https://www.markdownguide.org/getting-started/)

---

<div align="center">
Made with ❤️ and lots of floating-point operations
</div>
