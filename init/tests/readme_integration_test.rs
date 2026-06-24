mod common;

use std::fs;

#[test]
fn test_render_all_scenes_cli() {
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
fn test_ppm_output_format_p3() {
    let stdout = common::run_scene(1, 5, 5);
    let ppm = common::parse_ppm(&stdout);
    assert_eq!(ppm.max_color, 255, "Max color value must be 255 per readme spec");
    assert_eq!(ppm.pixels.len(), 25, "Pixel count must equal width*height");
}

#[test]
fn test_ppm_files_non_trivial_content() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    for i in 1..=4 {
        let path_str = format!("{}/scene{}.ppm", manifest_dir, i);
        let content = fs::read_to_string(&path_str).expect("Failed to read PPM file");
        let ppm = common::parse_ppm(&content);
        let non_black = ppm.pixels.iter().filter(|&&rgb| rgb != (0, 0, 0)).count();
        assert!(
            non_black > 0,
            "scene{}.ppm has no non-black pixels — scene renders nothing",
            i
        );
    }
}

#[test]
fn test_cli_usage_output() {
    // Readme: program must be usable. Verify CLI rejection on missing args.
    use std::process::Command;
    let output = Command::new("cargo")
        .args(&["run", "--bin", "init", "--"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo run");

    assert!(!output.status.success(), "Should fail with no scene number");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Usage") || stderr.contains("usage") || stderr.contains("scene"),
        "CLI should print usage info on missing args, got: {}",
        stderr
    );
}

#[test]
fn test_cli_invalid_scene_rejected() {
    use std::process::Command;
    let output = Command::new("cargo")
        .args(&["run", "--bin", "init", "--", "99", "5", "5"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo run");

    assert!(!output.status.success(), "Should fail with invalid scene number");
}
