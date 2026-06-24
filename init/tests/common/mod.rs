use std::process::Command;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct PpmImage {
    pub width: u32,
    pub height: u32,
    pub max_color: u32,
    pub pixels: Vec<(u8, u8, u8)>,
}

pub fn run_scene(scene_num: u32, width: u32, height: u32) -> String {
    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "init",
            "--",
            &scene_num.to_string(),
            &width.to_string(),
            &height.to_string(),
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo run");

    assert!(
        output.status.success(),
        "cargo run failed with stderr: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("Stdout is not valid UTF-8")
}

pub fn parse_ppm(ppm: &str) -> PpmImage {
    let mut lines = ppm.lines().filter(|line| !line.trim().is_empty());
    let p3 = lines.next().expect("No P3 header").trim();
    assert_eq!(p3, "P3", "Expected P3 format header");
    
    let dims_line = lines.next().expect("No dimensions line");
    let dims: Vec<u32> = dims_line
        .split_whitespace()
        .map(|s| s.parse().expect("Failed to parse dimension"))
        .collect();
    assert_eq!(dims.len(), 2, "Expected width and height in header");
    let width = dims[0];
    let height = dims[1];

    let max_val_line = lines.next().expect("No max color line");
    let max_color: u32 = max_val_line.trim().parse().expect("Failed to parse max color");

    let mut pixels = Vec::with_capacity((width * height) as usize);
    for line in lines {
        let rgb: Vec<u8> = line
            .split_whitespace()
            .map(|s| s.parse().expect("Failed to parse pixel component"))
            .collect();
        if rgb.is_empty() {
            continue;
        }
        assert_eq!(rgb.len(), 3, "Expected 3 RGB values per pixel line");
        pixels.push((rgb[0], rgb[1], rgb[2]));
    }

    assert_eq!(
        pixels.len(),
        (width * height) as usize,
        "Pixel count does not match width * height"
    );
    
    PpmImage {
        width,
        height,
        max_color,
        pixels,
    }
}
