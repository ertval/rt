use std::process::Command;

#[test]
fn test_shadow_in_ppm() {
    // Run cargo run -- 2 50 50 to render Scene 2 with 50x50 resolution
    let output = Command::new("cargo")
        .args(&["run", "--bin", "init", "--", "2", "50", "50"])
        .current_dir("/home/ertval/code/zone-modules/rt/init")
        .output()
        .expect("Failed to execute cargo run");

    assert!(output.status.success(), "cargo run failed: {:?}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).expect("Stdout is not valid UTF-8");
    let lines: Vec<&str> = stdout.lines().collect();

    // Verify PPM header
    assert!(lines.len() >= 3, "PPM output is too short");
    assert_eq!(lines[0], "P3");
    assert_eq!(lines[1], "50 50");
    assert_eq!(lines[2], "255");

    // We expect 50 * 50 = 2500 pixel lines
    assert_eq!(lines.len(), 3 + 2500);

    // Let's parse each pixel line and check for shadowed/lit plane pixels.
    // Scene 2 has a plane at y = -1.0 with color (160, 160, 160)
    // Ambient color is plane color * 0.1: (16, 16, 16)
    // There is also a blue cube (0, 100, 255)
    let mut shadowed_plane_pixels = 0;
    let mut lit_plane_pixels = 0;

    for line in &lines[3..] {
        let rgb: Vec<u8> = line
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        assert_eq!(rgb.len(), 3);

        // If the color matches the shadowed plane color (16, 16, 16)
        if rgb == vec![16, 16, 16] {
            shadowed_plane_pixels += 1;
        } else if rgb[0] > 16 && rgb[1] > 16 && rgb[0] == rgb[1] && rgb[2] == rgb[0] {
            // Lit plane pixels (still gray, but brighter than 16)
            lit_plane_pixels += 1;
        }
    }

    assert!(
        shadowed_plane_pixels > 0,
        "No shadowed plane pixels found in output PPM"
    );
    assert!(
        lit_plane_pixels > 0,
        "No lit plane pixels found in output PPM"
    );
}
