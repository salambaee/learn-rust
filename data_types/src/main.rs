fn main() {
    
    // data types
    let x = 2.0; // it's float 64
    let y: f32 = 3.0; // it's float 32
    println!("{x}, {y}");

    // math operator
    let sum = 5 + 10; // addition
    println!("{sum}");
    let difference = 95.5 - 4.3; // substraction
    println!("{difference}");
    let product = 4 * 30; // multiplication
    println!("{product}");

    // division
    let quotient = 56.7 / 32.2;
    println!("{quotient}");
    let truncated = -5 / 3;
    println!("{truncated}");

    //remainder
    let remainder = 43 % 5;
    println!("{remainder}");

    // boolean types
    let t = true;
    println!("{t}");
    let f: bool = false; // with explicit type annotation
    println!("{f}");

    let c = 'z';
    println!("{c}");
    let z: char = 'ℤ'; // with explicit type annotation
    println!("{z}");
    let heart_eyed_cat = '😻';
    println!("{heart_eyed_cat}");
}
