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

### Pending

* [ ] Cross product (optional)
* [ ] Unit tests for Vec3

---

## Ray

### Pending

* [ ] Ray structure
* [ ] Ray::new()
* [ ] Ray::at(t)

---

## Camera

### Pending

* [ ] Camera structure
* [ ] Camera position
* [ ] Camera direction
* [ ] Viewport calculation
* [ ] Generate rays per pixel

---

## Objects

### Sphere

* [ ] Sphere structure
* [ ] Ray-sphere intersection

### Plane

* [ ] Plane structure
* [ ] Ray-plane intersection

### Cube

* [ ] Cube structure
* [ ] Ray-cube intersection

### Cylinder

* [ ] Cylinder structure
* [ ] Ray-cylinder intersection

---

## Scene Management

### Pending

* [ ] Scene structure
* [ ] Store multiple objects
* [ ] Store lights

---

## Lighting

### Pending

* [ ] Point light
* [ ] Brightness control
* [ ] Surface normals
* [ ] Lambert shading

---

## Shadows

### Pending

* [ ] Shadow rays
* [ ] Occlusion detection

---

## Rendering

### Pending

* [ ] PPM header generation
* [ ] Pixel color output
* [ ] Render loop
* [ ] Resolution configuration

---

## Required Scenes

### Pending

* [ ] Sphere scene
* [ ] Plane + Cube scene
* [ ] All objects scene
* [ ] Alternate camera scene

---

## Documentation

### Pending

* [ ] Object creation examples
* [ ] Camera configuration examples
* [ ] Brightness configuration examples
* [ ] User guide


## Concepts Learned

- Vec3 represents points and directions in 3D space.
- Dot product measures alignment between vectors.
- Normalized vectors have length 1.
- Rays consist of an origin and a direction.