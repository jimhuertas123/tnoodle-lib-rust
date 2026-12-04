//! Slice turns of an `NxN` cube image, `image[face][row][col]` with faces in
//! Java's `Face` order. Port of `CubePuzzle.slice` and its `swap` calls;
//! [`super::cube_puzzle`] precomputes every move from these.

// ---------------------------------------------------------------------------
// Face indices (matches Java: R=0, U=1, F=2, L=3, D=4, B=5)
// ---------------------------------------------------------------------------

const L: u8 = 3;
const D: u8 = 4;
const B: u8 = 5;
pub(crate) const NUM_FACES: usize = 6;

fn opposite_face(f: u8) -> u8 {
    (f + 3) % 6
}

// ---------------------------------------------------------------------------
// Move application
// ---------------------------------------------------------------------------

/// Rotate a 2-D grid 90 degrees clockwise `count` times (count in 1..3).
fn rotate_face_cw<T: Copy>(grid: &mut Vec<Vec<T>>, count: usize) {
    let n = grid.len();
    for _ in 0..count {
        let old = grid.clone();
        for r in 0..n {
            for c in 0..n {
                grid[c][n - 1 - r] = old[r][c];
            }
        }
    }
}

/// Apply one slice turn to the cube image.
///
/// `face`  : the face being turned (R=0..B=5)
/// `slice` : 0 = outermost layer of that face, 1 = next layer inward, ...
/// `dir`   : 1 = CW (90), 2 = 180, 3 = CCW (270)
pub(crate) fn apply_slice<T: Copy>(
    image: &mut [Vec<Vec<T>>],
    size: usize,
    face: u8,
    slice: usize,
    dir: usize,
) {
    // Save originals before canonicalization (Java uses originals for face rotation)
    let orig_face = face;
    let orig_slice = slice;
    let orig_dir = dir;

    // Canonicalize: we only implement L, D, B directly.
    let (sface, sslice, sdir) = if face != L && face != D && face != B {
        let opp = opposite_face(face);
        let new_slice = size - 1 - slice;
        let new_dir = 4 - dir;
        (opp, new_slice, new_dir)
    } else {
        (face, slice, dir)
    };

    // Apply band cycling: sdir repetitions of one CW turn
    for _ in 0..sdir {
        single_slice_cw(image, size, sface, sslice);
    }

    // Face grid rotation uses ORIGINAL face/slice/dir.
    // Java's face swap does CCW per step; our rotate_face_cw does CW per step.
    // Conversion: java_ccw_count N → our_cw_count = 4 - N
    // Java slice==0: sdir = 4-dir CCW steps → we need dir CW steps
    // Java slice==size-1: sdir = dir CCW steps → we need 4-dir CW steps
    if orig_slice == 0 || orig_slice == size - 1 {
        if orig_slice == 0 {
            rotate_face_cw(&mut image[orig_face as usize], orig_dir);
        } else {
            let opp = opposite_face(orig_face);
            rotate_face_cw(&mut image[opp as usize], 4 - orig_dir);
        }
    }
}

/// One CW turn of a single slice band — exact port of Java's `swap` calls.
///
/// Java `swap(f1,x1,y1, f2,x2,y2, f3,x3,y3, f4,x4,y4, dir=1)` does:
///   `temp=f1; f1=f2; f2=f3; f3=f4; f4=temp`
///
/// We only implement L, D, B (R/U/F are canonicalized to these).
fn single_slice_cw<T: Copy>(image: &mut [Vec<Vec<T>>], size: usize, face: u8, slice: usize) {
    let n = size;
    let s = slice;

    match face {
        // Java L: swap(U[j,s], B[n-1-j, n-1-s], D[j,s], F[j,s], dir)
        L_FACE => {
            for j in 0..n {
                let tmp = image[1][j][s]; // U
                image[1][j][s] = image[5][n - 1 - j][n - 1 - s]; // U = B
                image[5][n - 1 - j][n - 1 - s] = image[4][j][s]; // B = D
                image[4][j][s] = image[2][j][s]; // D = F
                image[2][j][s] = tmp; // F = old U
            }
        }
        // Java D: swap(L[n-1-s, j], B[n-1-s, j], R[n-1-s, j], F[n-1-s, j], dir)
        D_FACE => {
            let r = n - 1 - s;
            for j in 0..n {
                let tmp = image[3][r][j]; // L
                image[3][r][j] = image[5][r][j]; // L = B
                image[5][r][j] = image[0][r][j]; // B = R
                image[0][r][j] = image[2][r][j]; // R = F
                image[2][r][j] = tmp; // F = old L
            }
        }
        // Java B: swap(U[s,j], R[j, n-1-s], D[n-1-s, n-1-j], L[n-1-j, s], dir)
        B_FACE => {
            for j in 0..n {
                let tmp = image[1][s][j]; // U
                image[1][s][j] = image[0][j][n - 1 - s]; // U = R
                image[0][j][n - 1 - s] = image[4][n - 1 - s][n - 1 - j]; // R = D
                image[4][n - 1 - s][n - 1 - j] = image[3][n - 1 - j][s]; // D = L
                image[3][n - 1 - j][s] = tmp; // L = old U
            }
        }
        _ => {}
    }
}

const L_FACE: u8 = L;
const D_FACE: u8 = D;
const B_FACE: u8 = B;
