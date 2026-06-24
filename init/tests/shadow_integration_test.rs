mod common;

#[test]
fn test_shadow_in_ppm() {
    let stdout = common::run_scene(2, 50, 50);
    let ppm = common::parse_ppm(&stdout);

    assert_eq!(ppm.width, 50);
    assert_eq!(ppm.height, 50);
    assert_eq!(ppm.max_color, 255);
    assert_eq!(ppm.pixels.len(), 2500);

    // Scene 2: plane at y=-1, color (160,160,160), brightness 0.6, ambient 0.1
    // Shadowed plane pixels: only ambient → color * 0.1 = (16,16,16)
    // Lit plane pixels: ambient + diffuse → gray but brighter than (16,16,16)
    // There may also be cube pixels (0,100,255) which are blue, not gray
    let mut shadowed_plane_pixels = 0;
    let mut lit_plane_pixels = 0;

    for rgb in &ppm.pixels {
        // Gray pixels are the plane — r==g==b
        if rgb.0 > 0 && rgb.0 == rgb.1 && rgb.1 == rgb.2 {
            if rgb.0 <= 16 {
                shadowed_plane_pixels += 1;
            } else {
                lit_plane_pixels += 1;
            }
        }
    }

    assert!(
        shadowed_plane_pixels > 0,
        "No shadowed plane pixels found — shadows not rendering"
    );
    assert!(
        lit_plane_pixels > 0,
        "No lit plane pixels found — lighting not working"
    );
    // Shadows should cover a meaningful portion of the plane
    let total_plane = shadowed_plane_pixels + lit_plane_pixels;
    assert!(
        total_plane > 10,
        "Too few plane pixels total ({}), scene may not be rendering correctly",
        total_plane
    );
}
