fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is : {x}");

    // Shadowing

    let y = 5;
    let y = y + 1;

    {
        let y = y * 2;
        println!("The value of y in the inner scope is: {y}");
    }

    println!("The value of y is: {y}");

    let a = 10;

    let b = {
        let a = "inner scope";
        let temp = 5;
        println!("{a}, {temp}");
        temp * 2
    };
    println!("outer a: {a}, b: {b}");
}
