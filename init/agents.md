# AGENTS.md

## Project Overview

This project implements a basic ray tracer in Rust capable of rendering 3D scenes into PPM images.

The ray tracer will support:

* Sphere
* Plane
* Cube
* Cylinder
* Camera movement
* Lighting
* Shadows

Output images are generated in PPM format.

---

# Progress Tracker

## Vector Mathematics (Vec3)

### Completed

* [x] Vec3 structure
* [x] Vec3::new()
* [x] Vec3::zero()
* [x] Vector addition (Add trait)
* [x] Vector subtraction (Sub trait)
* [x] Scalar multiplication (Mul<f64> trait)
* [x] Vector length calculation
* [x] Vector normalization
* [x] Dot product
* [x] Cross product (optional)
* [x] Unit tests for Vec3

---

## Ray

### Completed

* [x] Ray structure
* [x] Ray::new()
* [x] Ray::at(t)

---

## Camera

### Completed

* [x] Camera structure
* [x] Camera position
* [x] Camera direction
* [x] Viewport calculation
* [x] Generate rays per pixel

---

## Objects

### Sphere

* [x] Sphere structure
* [x] Ray-sphere intersection

### Plane

* [x] Plane structure
* [x] Ray-plane intersection

### Cube

* [x] Cube structure
* [x] Ray-cube intersection

### Cylinder

* [x] Cylinder structure
* [x] Ray-cylinder intersection

---

## Scene Management

### Completed

* [x] Scene structure
* [x] Store multiple objects (`Vec<Box<dyn Object>>`)
* [x] Store lights (`Vec<Light>`)
* [x] Closest hit selection across all objects

---

## Lighting

### Completed

* [x] Point light (`Light` struct with `position` and `brightness`)
* [x] Brightness control
* [x] Surface normals (computed in sphere intersection)
* [x] Lambert shading (`dot(normal, light_dir) * brightness`)

---

## Shadows

### Completed

* [x] Shadow rays
* [x] Occlusion detection

---

## Rendering

### Completed

* [x] PPM header generation
* [x] Pixel color output
* [x] Render loop (`Renderer::render()`)
* [x] Resolution configuration (via `Camera` `image_width` / `image_height`)
* [x] `Renderer` struct wiring `Camera` + `Scene`
* [x] `trace_ray` — diffuse shading via first light in scene

---

## Required Scenes

### Completed

* [x] Sphere scene (red sphere at `(0,0,-5)`, light at `(-10,10,5)`)
* [x] Plane + Cube scene
* [x] All objects scene
* [x] Alternate camera scene

---

## Documentation

### Completed

* [x] Object creation examples
* [x] Camera configuration examples
* [x] Brightness configuration examples
* [x] User guide

---

## Concepts Learned

- Vec3 represents points and directions in 3D space.
- Dot product measures alignment between vectors.
- Normalized vectors have length 1.
- Rays consist of an origin and a direction.
- The `Object` trait uses `Box<dyn Object>` to store different shape types together.
- `Light` is a plain struct (not a trait) — no dynamic dispatch needed with one light type.
- Lambert shading: `brightness = clamp(dot(normal, light_dir) * light.brightness, 0, 1)`.
- Rust `impl` blocks in separate files must be declared with `mod filename;` to be compiled.
