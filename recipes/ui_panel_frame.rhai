//! Shared cube-themed frame for every flat UI panel.
//!
//! The 160 px source is consumed as a nine-patch with 40 px insets. Each
//! preserved corner carries one pixel-art cube, while only straight rails cross
//! the stretchable middle strips. The square body has no rounded corners and
//! its centre stays flat so text never sits over decoration.

fn cube(left, top) {
    let outline = 0x030914;
    let top_fill = 0x46b7d9;
    let left_fill = 0x1f6684;
    let right_fill = 0x153e58;

    // Two-pixel outline around the complete isometric silhouette. The outer
    // ring is drawn first, then the inner ring, and finally the faces cover the
    // interior.
    this.dot(left + 14, top - 2, outline);
    this.line(left + 13, top - 1, left + 15, top - 1, outline, 255);
    this.line(left + 12, top, left + 16, top, outline, 255);
    this.line(left + 10, top + 1, left + 18, top + 1, outline, 255);
    this.line(left + 8, top + 2, left + 20, top + 2, outline, 255);
    this.line(left + 6, top + 3, left + 22, top + 3, outline, 255);
    this.line(left + 4, top + 4, left + 24, top + 4, outline, 255);
    this.line(left + 2, top + 5, left + 26, top + 5, outline, 255);
    this.line(left, top + 6, left + 28, top + 6, outline, 255);
    this.rect(left - 2, top + 7, 33, 16, outline, 255);
    this.line(left, top + 23, left + 28, top + 23, outline, 255);
    this.line(left + 2, top + 24, left + 26, top + 24, outline, 255);
    this.line(left + 4, top + 25, left + 24, top + 25, outline, 255);
    this.line(left + 6, top + 26, left + 22, top + 26, outline, 255);
    this.line(left + 8, top + 27, left + 20, top + 27, outline, 255);
    this.line(left + 10, top + 28, left + 18, top + 28, outline, 255);
    this.line(left + 12, top + 29, left + 16, top + 29, outline, 255);
    this.line(left + 13, top + 30, left + 15, top + 30, outline, 255);
    this.dot(left + 14, top + 31, outline);

    // Inner ring of the same outline, covered by the faces before it reaches
    // the cube's interior.
    this.dot(left + 14, top - 1, outline);
    this.line(left + 13, top, left + 15, top, outline, 255);
    this.line(left + 11, top + 1, left + 17, top + 1, outline, 255);
    this.line(left + 9, top + 2, left + 19, top + 2, outline, 255);
    this.line(left + 7, top + 3, left + 21, top + 3, outline, 255);
    this.line(left + 5, top + 4, left + 23, top + 4, outline, 255);
    this.line(left + 3, top + 5, left + 25, top + 5, outline, 255);
    this.line(left + 1, top + 6, left + 27, top + 6, outline, 255);
    this.rect(left - 1, top + 7, 31, 16, outline, 255);
    this.line(left + 1, top + 23, left + 27, top + 23, outline, 255);
    this.line(left + 3, top + 24, left + 25, top + 24, outline, 255);
    this.line(left + 5, top + 25, left + 23, top + 25, outline, 255);
    this.line(left + 7, top + 26, left + 21, top + 26, outline, 255);
    this.line(left + 9, top + 27, left + 19, top + 27, outline, 255);
    this.line(left + 11, top + 28, left + 17, top + 28, outline, 255);
    this.line(left + 13, top + 29, left + 15, top + 29, outline, 255);
    this.dot(left + 14, top + 30, outline);

    // Diamond-shaped top face.
    this.line(left + 14, top, left + 14, top, top_fill, 255);
    this.line(left + 12, top + 1, left + 16, top + 1, top_fill, 255);
    this.line(left + 10, top + 2, left + 18, top + 2, top_fill, 255);
    this.line(left + 8, top + 3, left + 20, top + 3, top_fill, 255);
    this.line(left + 6, top + 4, left + 22, top + 4, top_fill, 255);
    this.line(left + 4, top + 5, left + 24, top + 5, top_fill, 255);
    this.line(left + 2, top + 6, left + 26, top + 6, top_fill, 255);
    this.line(left, top + 7, left + 28, top + 7, top_fill, 255);
    this.line(left + 2, top + 8, left + 26, top + 8, top_fill, 255);
    this.line(left + 4, top + 9, left + 24, top + 9, top_fill, 255);
    this.line(left + 6, top + 10, left + 22, top + 10, top_fill, 255);
    this.line(left + 8, top + 11, left + 20, top + 11, top_fill, 255);
    this.line(left + 10, top + 12, left + 18, top + 12, top_fill, 255);
    this.line(left + 12, top + 13, left + 16, top + 13, top_fill, 255);
    this.line(left + 14, top + 14, left + 14, top + 14, top_fill, 255);

    // Left and right faces. Their top and bottom rows taper into the same
    // isometric silhouette. The final seven rows narrow by two pixels per row
    // so both faces meet at the centre point instead of looking clipped.
    this.line(left, top + 7, left, top + 7, left_fill, 255);
    this.line(left, top + 8, left + 1, top + 8, left_fill, 255);
    this.line(left, top + 9, left + 3, top + 9, left_fill, 255);
    this.line(left, top + 10, left + 5, top + 10, left_fill, 255);
    this.line(left, top + 11, left + 7, top + 11, left_fill, 255);
    this.line(left, top + 12, left + 9, top + 12, left_fill, 255);
    this.line(left, top + 13, left + 11, top + 13, left_fill, 255);
    this.line(left, top + 14, left + 14, top + 14, left_fill, 255);
    this.rect(left, top + 15, 15, 8, left_fill, 255);
    this.line(left + 2, top + 23, left + 14, top + 23, left_fill, 255);
    this.line(left + 4, top + 24, left + 14, top + 24, left_fill, 255);
    this.line(left + 6, top + 25, left + 14, top + 25, left_fill, 255);
    this.line(left + 8, top + 26, left + 14, top + 26, left_fill, 255);
    this.line(left + 10, top + 27, left + 14, top + 27, left_fill, 255);
    this.line(left + 12, top + 28, left + 14, top + 28, left_fill, 255);
    this.dot(left + 14, top + 29, left_fill);

    this.line(left + 28, top + 7, left + 28, top + 7, right_fill, 255);
    this.line(left + 27, top + 8, left + 28, top + 8, right_fill, 255);
    this.line(left + 25, top + 9, left + 28, top + 9, right_fill, 255);
    this.line(left + 23, top + 10, left + 28, top + 10, right_fill, 255);
    this.line(left + 21, top + 11, left + 28, top + 11, right_fill, 255);
    this.line(left + 19, top + 12, left + 28, top + 12, right_fill, 255);
    this.line(left + 17, top + 13, left + 28, top + 13, right_fill, 255);
    this.line(left + 14, top + 14, left + 28, top + 14, right_fill, 255);
    this.rect(left + 14, top + 15, 15, 8, right_fill, 255);
    this.line(left + 14, top + 23, left + 26, top + 23, right_fill, 255);
    this.line(left + 14, top + 24, left + 24, top + 24, right_fill, 255);
    this.line(left + 14, top + 25, left + 22, top + 25, right_fill, 255);
    this.line(left + 14, top + 26, left + 20, top + 26, right_fill, 255);
    this.line(left + 14, top + 27, left + 18, top + 27, right_fill, 255);
    this.line(left + 14, top + 28, left + 16, top + 28, right_fill, 255);
    this.dot(left + 14, top + 29, right_fill);

}

let frame = art(160, 160);
let fill = 0x0d111b;
let alpha = 247;

// Square panel body with no rounded corners. The whole centre remains one
// flat slate fill.
frame.rect(0, 0, 160, 160, fill, alpha);
frame.rect(0, 0, 160, 2, 0x4a89a7, 255);
frame.rect(0, 158, 160, 2, 0x4a89a7, 255);
frame.rect(0, 0, 2, 160, 0x4a89a7, 255);
frame.rect(158, 0, 2, 160, 0x4a89a7, 255);

// Every two-pixel rail is drawn across the full frame first. The cubes are
// painted last, so a rail visibly enters one side of a cube and reappears on
// the other.
frame.rect(3, 6, 154, 2, 0x3c86a4, 255);
frame.rect(3, 152, 154, 2, 0x3c86a4, 255);
frame.rect(6, 3, 2, 154, 0x3c86a4, 255);
frame.rect(152, 3, 2, 154, 0x3c86a4, 255);

frame.rect(3, 12, 154, 2, 0x246783, 255);
frame.rect(3, 146, 154, 2, 0x246783, 255);
frame.rect(12, 3, 2, 154, 0x246783, 255);
frame.rect(146, 3, 2, 154, 0x246783, 255);

// One cube lives wholly inside each preserved 40 px corner. Its opaque pixels
// cover the rails underneath, which is the intended "rail behind cube" look.
frame.cube(5, 5);
frame.cube(126, 5);
frame.cube(5, 126);
frame.cube(126, 126);

frame.save("textures/ui_panel_frame.png");
