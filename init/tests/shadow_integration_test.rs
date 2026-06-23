mod common;

#[test]
fn test_shadow_in_ppm() {
    let stdout = common::run_scene(2, 50, 50);
    let ppm = common::parse_ppm(&stdout);

    // Verify PPM header (already asserted inside parse_ppm, but check details)
    assert_eq!(ppm.width, 50);
    assert_eq!(ppm.height, 50);
    assert_eq!(ppm.max_color, 255);

    // We expect 50 * 50 = 2500 pixels
    assert_eq!(ppm.pixels.len(), 2500);

    // Let's parse each pixel line and check for shadowed/lit plane pixels.
    // Scene 2 has a plane at y = -1.0 with color (160, 160, 160)
    // Ambient color is plane color * 0.1: (16, 16, 16)
    // There is also a blue cube (0, 100, 255)
    let mut shadowed_plane_pixels = 0;
    let mut lit_plane_pixels = 0;

    for rgb in ppm.pixels {
        // If the color matches the shadowed plane color (16, 16, 16)
        if rgb == (16, 16, 16) {
            shadowed_plane_pixels += 1;
        } else if rgb.0 > 16 && rgb.1 > 16 && rgb.0 == rgb.1 && rgb.2 == rgb.0 {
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
