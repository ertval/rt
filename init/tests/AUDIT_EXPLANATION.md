# Audit Explanation Guide

This guide is designed for the auditee to quickly and confidently answer all questions during the audit. It connects each audit question directly to its technical implementation in the Rust codebase.

---

## 1. Scene Construction & Image Verification

### Q1: Does the image correspond to the scene you created?
* **Answer for Auditor:** Yes. Every object added to the scene in code directly maps to the rendered 3D geometry in the output image.
* **Technical Implementation:**
  * **Scene Definition:** The [Scene](file:///home/ertval/code/zone-modules/rt/init/src/scene.rs) struct maintains a list of objects implementing the `Hittable` trait (`Sphere`, `Cube`, `Cylinder`, `Plane`) and a list of `Light` sources.
  * **Ray Tracing Logic:** The [Renderer](file:///home/ertval/code/zone-modules/rt/init/src/renderer.rs) generates rays from the camera through a virtual viewport. For each pixel, `scene.hit(ray)` iterates over all scene objects to find the closest intersection point (`HitRecord`), ensuring exact geometric correspondence.

---

## 2. Resolution Management

### Q2: Is it possible for you to reduce the resolution of the output image?
* **Answer for Auditor:** Yes, the resolution can be easily changed dynamically via command-line arguments without modifying the core scene code.
* **Technical Implementation:**
  * **CLI Parsing:** `main.rs` accepts CLI arguments `cargo run -- <scene_number> <width> <height>`.
  * **Dynamic Viewport:** The [Camera](file:///home/ertval/code/zone-modules/rt/init/src/camera.rs) automatically recalculates the aspect ratio (`width as f64 / height as f64`) and scales the virtual viewport horizontally/vertically. Regardless of whether you request `10x10` (for fast previews) or `800x600` (for final output), the image proportions scale correctly.

---

## 3. Camera Movement & Perspective

### Q3: Move the camera and render the same scene. Does the image correspond to the same scene, but from a different perspective?
* **Answer for Auditor:** Yes. By changing the camera's origin position (`lookfrom`) and target (`lookat`), the scene renders from an entirely new vantage point while the objects remain stationary.
* **Technical Implementation:**
  * **Vector Mathematics:** In [Camera::new](file:///home/ertval/code/zone-modules/rt/init/src/camera.rs), the camera constructs an orthonormal basis ($u, v, w$ vectors) using `lookfrom`, `lookat`, and an `vup` (upward) vector. 
  * **Ray Generation:** Rays are spawned starting at `lookfrom` and directed towards the calculated viewport plane. Moving `lookfrom` alters the origin and orientation of all primary rays, naturally producing correct perspective shifts.

---

## 4. Required `.ppm` Deliverables

### Q4: Did the student provide 4 `.ppm` pictures?
* **Answer for Auditor:** Yes, `scene1.ppm`, `scene2.ppm`, `scene3.ppm`, and `scene4.ppm` are included in the root of the `init` directory, all rendered at `800x600`.

### Q5: Does one of these images consist of a scene with a sphere?
* **Answer for Auditor:** Yes, `scene1.ppm` contains only a sphere.
* **Technical Implementation:**
  * Uses `Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, Color::new(255, 0, 0))`.
  * Ray-sphere intersection uses the quadratic equation $(d \cdot d)t^2 + 2(d \cdot (o - c))t + (o - c) \cdot (o - c) - r^2 = 0$ to find hit distances.

### Q6: Does one of these images consist of a scene with a flat plane and a cube with lower brightness than in the sphere image?
* **Answer for Auditor:** Yes, `scene2.ppm` renders a flat plane and a cube with reduced light brightness (`0.6` vs `1.0` in Scene 1).
* **Technical Implementation:**
  * **Brightness Adjustment:** The scene initializes `Light::new(position, 0.6)`. In `renderer.rs`, diffuse lighting calculation multiplies the light's brightness factor against the object's base color, uniformly dimming the scene.
  * **Cube & Plane Geometry:** Uses Axis-Aligned Bounding Box (AABB) slab intersection for `Cube` and dot-product plane equations for `Plane`.

### Q7: Does one of these images consist of a scene with one of each of all the objects (one cube, one sphere, one cylinder and one flat plane)?
* **Answer for Auditor:** Yes, `scene3.ppm` features all four required shapes in a single composition.
* **Technical Implementation:**
  * Demonstrates polymorphism in Rust: `Sphere`, `Cube`, `Cylinder`, and `Plane` all implement the `Hittable` trait and are stored in a `Vec<Box<dyn Hittable>>` in `Scene`.

### Q8: Does one of these images consist of a scene like the previous one, but with the camera in another position?
* **Answer for Auditor:** Yes, `scene4.ppm` contains the identical objects as `scene3.ppm`, but the camera has been moved to view them from a higher, side-angled perspective.
* **Technical Implementation:**
  * `scene.rs` constructs the exact same object vector but initializes `Camera::new` with different `lookfrom` coordinates.

---

## 5. Lighting & Shadows

### Q9: Considering all of the previous pictures, can you see shadows from the objects?
* **Answer for Auditor:** Yes, clear shadows are visible underneath and behind objects (especially noticeable on the gray flat plane in `scene3.ppm` and `scene4.ppm`).
* **Technical Implementation:**
  * **Shadow Rays:** In [Renderer::trace_ray](file:///home/ertval/code/zone-modules/rt/init/src/renderer.rs), once a primary ray hits an object at `hit_point`, the renderer casts a secondary "shadow ray" from `hit_point + normal * shadow_acne_bias` toward the `Light` source.
  * **Occlusion Check:** If `scene.hit(shadow_ray)` returns true before reaching the light, the point is occluded. The renderer skips the diffuse light addition and applies only the low ambient lighting factor (e.g., `0.1`), producing crisp, geometrically accurate shadow silhouettes.

---

## 6. Documentation

### Q10: Did the student provide clear documentation for the ray tracer on how to use it (create elements, change brightness and move the camera)?
* **Answer for Auditor:** Yes, the project root [README.md](file:///home/ertval/code/zone-modules/rt/init/README.md) provides complete usage instructions, including clear Rust code snippets for creating `Sphere`, `Cube`, `Cylinder`, `Plane`, configuring `Light` brightness, and setting up `Camera` position/angles.

---

## 7. Bonus Questions

### Q11: Bonus Features (Textures, Reflection/Refraction, Particles, Fluids)
* **Answer for Auditor:** As per the specification, these are optional bonus features. The core architecture (specifically the `HitRecord` and material traits) is structured so that reflection/refraction and texture mapping can be added by extending the material shading model.
