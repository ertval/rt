# Implementation Plan: Plane + Cube + Cylinder + Shadows

Design and steps for Plane, Cube, Cylinder objects, shadow ray occlusion, scene switching, and documentation.

---

## Audit Findings & Resolutions

### 1. Cube Normal Vector Calculation Bug
* **Finding:** Slab method `n[i] = if (mins[i] - origins[i]) > (maxs[i] - origins[i]) { -1.0 } else { 1.0 }` always returns `1.0` because `mins[i] < maxs[i]` always true.
* **Resolution:** Face-detection method by hit-point distance comparison:
  ```rust
  let local = point - self.center;
  let dx = (local.x.abs() - self.half_size).abs();
  let dy = (local.y.abs() - self.half_size).abs();
  let dz = (local.z.abs() - self.half_size).abs();

  let normal = if dx <= dy && dx <= dz {
      Vec3::new(local.x.signum(), 0.0, 0.0)
  } else if dy <= dz {
      Vec3::new(0.0, local.y.signum(), 0.0)
  } else {
      Vec3::new(0.0, 0.0, local.z.signum())
  };
  ```
  Note: uses `<=` for deterministic tie-breaking at exact corners.

### 2. Cube Exit Hit Point Check
* **Finding:** Slab method selects `t = if t_near > 1e-9 { t_near } else { t_far }` without final epsilon check.
* **Resolution:** Add `if t < EPSILON { return None; }` after selection.

### 3. Sphere Self-Intersection / Acne Prevention
* **Finding:** `Sphere::intersect` uses `t < 0.0` — allows self-intersection from numerical drift.
* **Resolution:** Change to `t < EPSILON` (shared constant).

### 4. Cylinder Implementation Missing
* **Finding:** Requirements demand capped cylinder; report left placeholder.
* **Resolution:** Implement fully capped Y-axis cylinder (body + end caps).

### 5. `Color::brightness()` Truncation
* **Finding:** `(self.r as f64 * brightness) as u8` truncates instead of rounding.
* **Resolution:** Use `.round()`: `(self.r as f64 * brightness).round() as u8`.

---

## Proposed Changes

### Shared Constant

#### [MODIFY] [models.rs]
- Define `pub const EPSILON: f64 = 1e-9;` for use across all objects and renderer.

---

### Core Models

#### [MODIFY] [models.rs]
- Append struct definitions for `Plane`, `Cube`, `Cylinder`:
```rust
pub struct Plane {
    pub point_on_plane: Vec3,
    pub normal: Vec3,
    pub color: Color,
}

pub struct Cube {
    pub center: Vec3,
    pub half_size: f64,
    pub color: Color,
}

pub struct Cylinder {
    pub center: Vec3,
    pub radius: f64,
    pub height: f64,
    pub color: Color,
}
```

---

### Object Implementations

#### [MODIFY] [objects/mod.rs]
- Append (preserve existing `pub mod sphere;`):
```rust
pub mod plane;
pub mod cube;
pub mod cylinder;
```

#### [MODIFY] [objects/sphere.rs]
- Change `t < 0.0` checks to `t < EPSILON` for acne prevention.

---

#### [MODIFY] [objects/plane.rs] (currently empty stub)
- Implement constructor and `Object` trait.
- Intersection: `t = (point_on_plane - origin)·normal / (direction·normal)`
- Reject if parallel (`|denom| < EPSILON`) or behind (`t < EPSILON`).
- Normalize `self.normal` on construction.
- Flip normal if ray hits from behind (denom > 0).

---

#### [MODIFY] [objects/cube.rs] (currently empty stub)
- Implement constructor and `Object` trait using slab method.
- Slab test: for each axis, compute `t_near` and `t_far` using reciprocal of direction.
- Validate `if t_near > t_far { return None; }`.
- Calculate normal using hit-point relative distance comparison (face-detection).

---

#### [MODIFY] [objects/cylinder.rs] (currently empty stub)
- Implement constructor and `Object` trait for Y-axis aligned capped cylinder.
- Compute all candidate t values:
  1. **Body intersection**: solve quadratic `(ox + t*dx)^2 + (oz + t*dz)^2 = r^2`. Filter by `y` within `[center.y - height/2, center.y + height/2]`.
  2. **Top cap**: `t = (center.y + height/2 - origin.y) / direction.y`. Check radial distance `<= radius^2`.
  3. **Bottom cap**: `t = (center.y - height/2 - origin.y) / direction.y`. Check radial distance `<= radius^2`.
- Collect all valid candidates (`t > EPSILON`), return minimum.
- Cap normals: `(0, 1, 0)` for top, `(0, -1, 0)` for bottom. Body normal: project hit point onto Y-plane and normalize.

---

### Rendering & Lighting

#### [MODIFY] [renderer.rs]
- Add ambient term (e.g., `ambient = 0.1`).
- Shadowed pixels use `ambient` only; unshadowed use `ambient + diffuse`.
- Trace shadow ray from `hit.point + hit.normal * EPSILON` toward light source.
- Check if any object intersects shadow ray at distance `< light_distance`.
- If occluded, brightness contribution = `0.0` (only ambient remains).
- Safety check: `if scene.lights.is_empty() { return Color::black(); }`.

---

### Scene Configuration & Entrypoint

#### [MODIFY] [main.rs]
- Update import to include new types:
  ```rust
  use crate::models::{Camera, Vec3, Color, Sphere, Plane, Cube, Cylinder, Scene, Renderer, Light};
  ```
- Parse CLI args: `cargo run <scene_number> [width] [height]`

**Scene 1:** Single Red Sphere (`center (0,0,-5)`, `radius 1.0`, `color red (255,0,0)`). Light at `(-10,10,5)`, `brightness 1.0`. Camera at origin, direction `(0,0,-1)`.

**Scene 2:** Gray Plane + Blue Cube, `brightness 0.6`.
- Plane: `point_on_plane (0, -1, 0)`, `normal (0,1,0)`, `color (160,160,160)`
- Cube: `center (0, -0.2, -5)`, `half_size 0.8`, `color (0,100,255)`
- Light: `position (-10,10,5)`, `brightness 0.6`
- Camera at origin, direction `(0,0,-1)`

**Scene 3:** All 4 objects from front camera `(0,0,0)`.
- Sphere: `center (-2, 0, -5)`, `radius 1.0`, `color (255,0,0)`
- Cube: `center (2, 0, -5)`, `half_size 0.8`, `color (50,100,255)`
- Cylinder: `center (0, -0.5, -7)`, `radius 0.5`, `height 2.0`, `color (0,200,0)`
- Plane: `point_on_plane (0, -1.5, 0)`, `normal (0,1,0)`, `color (128,128,128)`
- Light: `position (-10,10,5)`, `brightness 0.8`
- Camera at `(0,0,0)`, direction `(0,0,-1)`

**Scene 4:** Same objects as Scene 3, camera moved.
- Same objects as Scene 3
- Camera at `(2, 1, 0)`, looking toward `(0, 0, -5)`
- Direction computed as `(Vec3::new(0,0,-5) - Vec3::new(2,1,0)).normalize()`

---

### Existing Dead Code Cleanup

#### [MODIFY] [light.rs]
- Remove orphaned `Light::ray_hit()` method (renderer does lighting inline in `trace_ray`).

---

### Documentation

#### [NEW] [README.md] at `init/README.md`
Write user documentation including:
- How to run the ray tracer and select scenes: `cargo run <scene_number> > output.ppm`
- How to customize resolution: `cargo run <scene_number> <width> <height> > output.ppm`
- **Rust code examples** for creating each object type:
  ```rust
  let sphere = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, Color::new(255, 0, 0));
  let plane = Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Color::new(128, 128, 128));
  let cube = Cube::new(Vec3::new(0.0, 0.0, -5.0), 0.8, Color::new(0, 100, 255));
  let cylinder = Cylinder::new(Vec3::new(0.0, 0.0, -5.0), 0.5, 2.0, Color::new(0, 200, 0));
  ```
- **Rust code example** for changing brightness:
  ```rust
  let light = Light::new(Vec3::new(-10.0, 10.0, 5.0), 0.6); // lower brightness
  ```
- **Rust code example** for changing camera position and angle:
  ```rust
  // Position + direction (angle)
  let cam = Camera::new(
      Vec3::new(2.0, 1.0, 0.0),                          // position
      (Vec3::new(0.0, 0.0, -5.0) - Vec3::new(2.0, 1.0, 0.0)).normalize(), // direction
      Vec3::new(0.0, 1.0, 0.0),                          // up
      90.0, 800.0/600.0, 800, 600
  );
  ```

---

### Progress Tracker

#### [MODIFY] [agents.md]
- Mark Plane, Cube, Cylinder, Shadows, Required Scenes 2-4, Documentation as `[x]`.

---

## Verification Plan

### Unit Tests (explicitly required for each new object + shadows)

1. **Sphere** (update): modify existing `test_sphere_intersect_hit` to verify `t < EPSILON` behavior.
2. **Plane**: constructor, direct hit, miss (parallel), behind ray, normal flip.
3. **Cube**: front-face hit, edge/corner hit, miss, ray inside, behind ray, normal correctness.
4. **Cylinder**: body hit, top cap hit, bottom cap hit, miss, behind ray.
5. **Shadow**: occlusion detected (shadow ray blocked), no occlusion when clear.

Run: `cargo test`

### Manual Verification

```bash
cargo run 1 400 300 > scene1.ppm  # fast test resolution
cargo run 2 > scene2.ppm
cargo run 3 > scene3.ppm
cargo run 4 > scene4.ppm
```

Visually confirm structures, visible shadows (ambient term ensures shadowed regions are darker, not pure black), correct camera perspective in Scene 4.

---

## Non-Goals (Future Work)

Bonus features from readme.md (textures, reflection/refraction, particles, fluids) are not implemented in this plan. Flag infrastructure for future bonuses deferred.
