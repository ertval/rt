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
fn test_f4_render_all_scenes_cli() {
    for scene_num in 1..=4 {
        let stdout = common::run_scene(scene_num, 10, 10);
        let ppm = common::parse_ppm(&stdout);
        assert_eq!(ppm.width, 10);
        assert_eq!(ppm.height, 10);
        assert_eq!(ppm.max_color, 255);
        assert_eq!(ppm.pixels.len(), 100);
    }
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
    // Render scene 1 (brightness 1.0) and scene 2 (brightness 0.6)
    let stdout1 = common::run_scene(1, 20, 20);
    let ppm1 = common::parse_ppm(&stdout1);
    
    let stdout2 = common::run_scene(2, 20, 20);
    let ppm2 = common::parse_ppm(&stdout2);
    
    let calculate_avg_brightness = |ppm: common::PpmImage| -> f64 {
        let non_black: Vec<_> = ppm.pixels.into_iter().filter(|&rgb| rgb != (0, 0, 0)).collect();
        if non_black.is_empty() {
            return 0.0;
        }
        let sum: f64 = non_black.iter().map(|&rgb| {
            (rgb.0 as f64 + rgb.1 as f64 + rgb.2 as f64) / 3.0
        }).sum();
        sum / non_black.len() as f64
    };
    
    let br1 = calculate_avg_brightness(ppm1);
    let br2 = calculate_avg_brightness(ppm2);
    
    // Average brightness should differ significantly
    assert!(
        (br1 - br2).abs() > 1.0,
        "Average brightnesses should differ significantly: Scene 1: {}, Scene 2: {}",
        br1, br2
    );
}

#[test]
fn test_f7_all_objects_visible_in_scene3() {
    let stdout = common::run_scene(3, 30, 30);
    let ppm = common::parse_ppm(&stdout);
    
    let mut red_sphere_pixels = 0;
    let mut blue_cube_pixels = 0;
    let mut green_cylinder_pixels = 0;
    let mut gray_plane_pixels = 0;

    for rgb in ppm.pixels {
        if rgb.0 > 0 && rgb.1 == 0 && rgb.2 == 0 {
            red_sphere_pixels += 1;
        } else if rgb.1 > 0 && rgb.0 == 0 && rgb.2 == 0 {
            green_cylinder_pixels += 1;
        } else if rgb.0 > 0 && rgb.0 == rgb.1 && rgb.1 == rgb.2 {
            gray_plane_pixels += 1;
        } else if rgb.2 > rgb.1 && rgb.1 > rgb.0 && rgb.0 > 0 {
            blue_cube_pixels += 1;
        }
    }

    assert!(red_sphere_pixels > 0, "No red sphere pixels found");
    assert!(blue_cube_pixels > 0, "No blue cube pixels found");
    assert!(green_cylinder_pixels > 0, "No green cylinder pixels found");
    assert!(gray_plane_pixels > 0, "No gray plane pixels found");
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
