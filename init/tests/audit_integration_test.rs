mod common;

use std::fs;
use std::path::Path;

#[test]
fn test_f1_custom_scene_renders_non_black() {
    // Scene 3 contains all 4 objects, acting as our custom scene containing all objects
    let stdout = common::run_scene(3, 20, 20);
    let ppm = common::parse_ppm(&stdout);
    
    let non_black_pixels = ppm.pixels.iter().filter(|&&rgb| rgb != (0, 0, 0)).count();
    assert!(
        non_black_pixels > 0,
        "No non-black pixels in custom scene render"
    );
}

#[test]
fn test_f2_reduce_resolution() {
    let stdout1 = common::run_scene(2, 10, 10);
    let ppm1 = common::parse_ppm(&stdout1);
    assert_eq!(ppm1.width, 10);
    assert_eq!(ppm1.height, 10);
    
    let stdout2 = common::run_scene(2, 50, 100);
    let ppm2 = common::parse_ppm(&stdout2);
    assert_eq!(ppm2.width, 50);
    assert_eq!(ppm2.height, 100);
}

#[test]
fn test_f3_f8_camera_movement_perspective() {
    // Render scene 3 and 4 (same objects, different camera coordinates)
    let stdout3 = common::run_scene(3, 20, 20);
    let ppm3 = common::parse_ppm(&stdout3);
    
    let stdout4 = common::run_scene(4, 20, 20);
    let ppm4 = common::parse_ppm(&stdout4);
    
    // Outputs should differ due to different camera position/target
    assert_ne!(
        stdout3, stdout4,
        "Rendered outputs should differ between scene 3 and scene 4"
    );
    
    // Count non-black pixels in both
    let non_black_3 = ppm3.pixels.iter().filter(|&&rgb| rgb != (0, 0, 0)).count();
    let non_black_4 = ppm4.pixels.iter().filter(|&&rgb| rgb != (0, 0, 0)).count();
    
    assert!(non_black_3 > 0, "Scene 3 should render non-black pixels");
    assert!(non_black_4 > 0, "Scene 4 should render non-black pixels");
    
    // The number of non-black pixels should be similar (within a reasonable factor)
    let ratio = (non_black_3 as f64 / non_black_4 as f64) - 1.0;
    assert!(
        ratio.abs() < 0.6,
        "Non-black pixel counts differ significantly: {} vs {}",
        non_black_3,
        non_black_4
    );
}

#[test]
fn test_f4_student_provided_ppm_files_exist_and_valid() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    for i in 1..=4 {
        let path_str = format!("{}/scene{}.ppm", manifest_dir, i);
        let path = Path::new(&path_str);
        assert!(path.exists(), "scene{}.ppm does not exist at {:?}", i, path);
        
        let content = fs::read_to_string(path).expect("Failed to read PPM file");
        let ppm = common::parse_ppm(&content);
        
        // Assert they have valid format and dimensions of 800x600 as per requirements
        assert_eq!(
            ppm.width, 800,
            "scene{}.ppm width is {}, but requirement says 800",
            i, ppm.width
        );
        assert_eq!(
            ppm.height, 600,
            "scene{}.ppm height is {}, but requirement says 600",
            i, ppm.height
        );
    }
}

#[test]
fn test_f5_sphere_scene_has_red_pixel() {
    let stdout = common::run_scene(1, 20, 20);
    let ppm = common::parse_ppm(&stdout);
    
    let red_pixels = ppm.pixels.iter().filter(|&&rgb| {
        rgb.0 > 0 && rgb.1 == 0 && rgb.2 == 0
    }).count();
    
    assert!(
        red_pixels > 0,
        "Scene 1 should contain at least one red pixel representing the sphere"
    );
}

#[test]
fn test_f6_brightness_comparison() {
    // Scene 1: brightness 1.0, Scene 2: brightness 0.6 → scene1 should be brighter
    let stdout1 = common::run_scene(1, 20, 20);
    let ppm1 = common::parse_ppm(&stdout1);
    
    let stdout2 = common::run_scene(2, 20, 20);
    let ppm2 = common::parse_ppm(&stdout2);
    
    let max_channel_val = |ppm: &common::PpmImage| -> u8 {
        ppm.pixels.iter().map(|&(r, g, b)| r.max(g).max(b)).max().unwrap_or(0)
    };
    
    let max1 = max_channel_val(&ppm1);
    let max2 = max_channel_val(&ppm2);
    
    // Scene 1 must be brighter than scene 2 (readme: cube+plane with lower brightness)
    assert!(
        max1 > max2,
        "Scene 1 max channel ({}) should be greater than Scene 2 max channel ({}) due to higher brightness",
        max1, max2
    );
}

#[test]
fn test_f7_all_objects_visible_in_scene3() {
    // Scene 3: sphere(255,0,0), cube(50,100,255), cylinder(0,200,0), plane(128,128,128)
    // brightness 0.8, ambient 0.1
    // Sphere pixels: r>0, g==0, b==0 (pure red under any brightness)
    // Cylinder pixels: g>0, r==0, b==0 (pure green under any brightness)
    // Cube pixels: b>g and g>r (blue-dominant, matches (50,100,255) under any brightness)
    // Plane pixels: r==g and g==b and r>0 (neutral gray, matches (128,128,128))
    let stdout = common::run_scene(3, 30, 30);
    let ppm = common::parse_ppm(&stdout);

    let mut red_sphere_pixels = 0;
    let mut green_cylinder_pixels = 0;
    let mut blue_cube_pixels = 0;
    let mut gray_plane_pixels = 0;

    for rgb in &ppm.pixels {
        if rgb.0 > 0 && rgb.1 == 0 && rgb.2 == 0 {
            red_sphere_pixels += 1;
        } else if rgb.1 > 0 && rgb.0 == 0 && rgb.2 == 0 {
            green_cylinder_pixels += 1;
        } else if rgb.0 > 0 && rgb.1 > 0 && rgb.2 > 0 && rgb.0 == rgb.1 && rgb.1 == rgb.2 {
            gray_plane_pixels += 1;
        } else if rgb.2 > rgb.1 && rgb.1 > rgb.0 {
            blue_cube_pixels += 1;
        }
    }

    assert!(red_sphere_pixels > 0, "No pure-red sphere pixels found (sphere color 255,0,0)");
    assert!(blue_cube_pixels > 0, "No blue-dominant cube pixels found (cube color 50,100,255)");
    assert!(green_cylinder_pixels > 0, "No pure-green cylinder pixels found (cylinder color 0,200,0)");
    assert!(gray_plane_pixels > 0, "No neutral-gray plane pixels found (plane color 128,128,128)");
}

#[test]
fn test_f10_readme_exists_and_covers_requirements() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let path = Path::new(manifest_dir).parent().unwrap().join("README.md");
    assert!(path.exists(), "README.md does not exist at {:?}", path);
    
    let contents = fs::read_to_string(path).expect("Failed to read README.md");
    
    assert!(contents.contains("Sphere") || contents.contains("sphere"), "README missing 'sphere'");
    assert!(contents.contains("Cube") || contents.contains("cube"), "README missing 'cube'");
    assert!(contents.contains("Cylinder") || contents.contains("cylinder"), "README missing 'cylinder'");
    assert!(contents.contains("Plane") || contents.contains("plane"), "README missing 'plane'");
    assert!(contents.contains("brightness") || contents.contains("Brightness"), "README missing 'brightness'");
    assert!(contents.contains("camera") || contents.contains("Camera"), "README missing 'camera'");
}


#[test]
fn test_scene1_sphere_only() {
    // Audit requirement: "Does one of these images consist of a scene with a sphere?"
    // Scene 1 = sphere only. Must have red pixels and NOT have blue-dominant or pure-green pixels.
    let stdout = common::run_scene(1, 30, 30);
    let ppm = common::parse_ppm(&stdout);

    let has_red = ppm.pixels.iter().any(|&rgb| rgb.0 > 0 && rgb.1 == 0 && rgb.2 == 0);
    let has_blue_dominant = ppm.pixels.iter().any(|&rgb| rgb.2 > rgb.1 && rgb.1 > rgb.0);
    let has_green = ppm.pixels.iter().any(|&rgb| rgb.1 > 0 && rgb.0 == 0 && rgb.2 == 0);
    let has_gray = ppm.pixels.iter().any(|&rgb| rgb.0 > 0 && rgb.0 == rgb.1 && rgb.1 == rgb.2);

    assert!(has_red, "Scene 1 must contain red sphere pixels");
    // Scene 1 has only a sphere — no cube, cylinder, or plane should produce their characteristic colors
    assert!(!has_blue_dominant, "Scene 1 should not have blue-dominant cube pixels");
    assert!(!has_green, "Scene 1 should not have pure-green cylinder pixels");
    assert!(!has_gray, "Scene 1 should not have neutral-gray plane pixels");
}

#[test]
fn test_scene2_plane_and_cube_only() {
    // Audit requirement: "scene with a flat plane and a cube with lower brightness than in the sphere image"
    let stdout = common::run_scene(2, 30, 30);
    let ppm = common::parse_ppm(&stdout);

    let has_blue_dominant = ppm.pixels.iter().any(|&rgb| rgb.2 > rgb.1 && rgb.1 > rgb.0);
    let has_gray = ppm.pixels.iter().any(|&rgb| rgb.0 > 0 && rgb.0 == rgb.1 && rgb.1 == rgb.2);
    let has_red_sphere = ppm.pixels.iter().any(|&rgb| rgb.0 > 0 && rgb.1 == 0 && rgb.2 == 0);
    let has_green_cylinder = ppm.pixels.iter().any(|&rgb| rgb.1 > 0 && rgb.0 == 0 && rgb.2 == 0);

    assert!(has_blue_dominant, "Scene 2 must contain blue-dominant cube pixels");
    assert!(has_gray, "Scene 2 must contain neutral-gray plane pixels");
    assert!(!has_red_sphere, "Scene 2 should not have pure-red sphere pixels");
    assert!(!has_green_cylinder, "Scene 2 should not have pure-green cylinder pixels");
}

#[test]
fn test_scene4_same_objects_different_camera() {
    // Audit: "scene like the previous one, but with the camera in another position"
    // Verify scene4 renders all same object types as scene3
    let stdout4 = common::run_scene(4, 30, 30);
    let ppm4 = common::parse_ppm(&stdout4);

    let has_red = ppm4.pixels.iter().any(|&rgb| rgb.0 > 0 && rgb.1 == 0 && rgb.2 == 0);
    let has_green = ppm4.pixels.iter().any(|&rgb| rgb.1 > 0 && rgb.0 == 0 && rgb.2 == 0);
    let has_blue_dominant = ppm4.pixels.iter().any(|&rgb| rgb.2 > rgb.1 && rgb.1 > rgb.0);
    let has_gray = ppm4.pixels.iter().any(|&rgb| rgb.0 > 0 && rgb.0 == rgb.1 && rgb.1 == rgb.2);

    assert!(has_red, "Scene 4 must contain red sphere pixels");
    assert!(has_green, "Scene 4 must contain green cylinder pixels");
    assert!(has_blue_dominant, "Scene 4 must contain blue-dominant cube pixels");
    assert!(has_gray, "Scene 4 must contain gray plane pixels");
}

#[test]
fn test_shadows_visible_in_ppm_files() {
    // Audit: "Considering all of the previous pictures, can you see shadows from the objects?"
    // Check that scene3.ppm has both shadowed (ambient-only) and lit gray plane pixels
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let path_str = format!("{}/scene3.ppm", manifest_dir);
    let content = fs::read_to_string(&path_str).expect("Failed to read scene3.ppm");
    let ppm = common::parse_ppm(&content);

    // Plane color (128,128,128) * 0.1 ambient = (12.8,12.8,12.8) -> rounds to (13,13,13) shadowed
    let mut shadowed_plane = 0;
    let mut lit_plane = 0;
    for rgb in &ppm.pixels {
        if rgb.0 > 0 && rgb.0 == rgb.1 && rgb.1 == rgb.2 {
            if rgb.0 <= 13 {
                shadowed_plane += 1;
            } else {
                lit_plane += 1;
            }
        }
    }
    assert!(
        shadowed_plane > 0,
        "scene3.ppm has no shadowed plane pixels — shadows not present in rendered output"
    );
    assert!(
        lit_plane > 0,
        "scene3.ppm has no lit plane pixels — direct lighting not working"
    );
}

#[test]
fn test_readme_covers_code_examples() {
    // Readme requirement: "Code examples and explanations on how to:
    //   - Create an instance of each object
    //   - Change the brightness
    //   - Change the camera position and angle"
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let path = Path::new(manifest_dir).parent().unwrap().join("README.md");
    let contents = fs::read_to_string(path).expect("Failed to read README.md");

    // Check for code examples (triple-backtick blocks with rust)
    assert!(
        contents.contains("```rust"),
        "README should contain Rust code examples"
    );
    assert!(
        contents.contains("Sphere::new") || contents.contains("sphere"),
        "README should explain how to create a sphere"
    );
    assert!(
        contents.contains("Cube::new") || contents.contains("cube"),
        "README should explain how to create a cube"
    );
    assert!(
        contents.contains("Cylinder::new") || contents.contains("cylinder"),
        "README should explain how to create a cylinder"
    );
    assert!(
        contents.contains("Plane::new") || contents.contains("plane"),
        "README should explain how to create a plane"
    );
    assert!(
        contents.contains("Light::new"),
        "README should show how to configure brightness via Light"
    );
    assert!(
        contents.contains("Camera::new"),
        "README should show how to position camera"
    );
}
