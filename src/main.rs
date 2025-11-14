use ark_bn254::Fr;           // BN254 scalar field

fn main() {
    println!("--- Two-Column Trace Example ---");

    let mut x: Fr = Fr::from(1u64); // initial state for x
    let mut y: Fr = Fr::from(0u64); // initial state for y

    for t in 0..5 {
        println!("Step {}: x = {:?}, y = {:?}", t, x, y);

        // Compute next states
        let next_x = Fr::from(2u64) * x + y;
        let next_y = x + Fr::from(3u64) * y;

        x = next_x;
        y = next_y;
    }
}
